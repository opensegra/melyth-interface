use std::path::PathBuf;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::data::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::popup::confirm_prompt_form::ConfirmAnswer;
use melyth_interface::popup::save_prompt_form::SavePromptAnswer;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

struct WorkFolder(PathBuf);

impl WorkFolder {
    fn named(name: &str) -> std::io::Result<Self> {
        let folder = std::env::temp_dir().join(format!("melyth-save-prompt-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);

        std::fs::create_dir_all(&folder)?;

        Ok(Self(folder))
    }
}

impl Drop for WorkFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn opened_session(folder: &WorkFolder) -> Result<Option<InterfaceSession>, Box<dyn std::error::Error>> {
    let Ok((surface, _layer)) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        return Ok(None);
    };
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)?;

    session.keep_recovery_files_in(&folder.0.join("Recovery"));
    session.open_with_chosen_interface(&[])?;
    session.show_workspace("layout", None);
    session.refreshed_areas();

    Ok(Some(session))
}

fn ran(session: &mut InterfaceSession, operator: OperatorId, choice: &str) -> bool {
    session.run_operator(&PressedOperation::of_choice(operator, OperatorChoice::parse_choice(choice)))
}

fn object_count(session: &mut InterfaceSession) -> usize {
    session.melyth().engine.published_snapshot().project().parts().len()
}

fn holds_unsaved_work(session: &mut InterfaceSession) -> bool {
    session.melyth().engine.history_facts().holds_unsaved_work
}

fn pressed(session: &mut InterfaceSession, answer: SavePromptAnswer) -> bool {
    pressed_control(session, answer.control_id())
}

fn pressed_control(session: &mut InterfaceSession, control_id: &str) -> bool {
    let place = session.popup_targets().into_iter().find(|target| target.control_id == control_id);
    let Some(point) = place.map(|target| target.rect.centre()) else { return false };
    let (button, modifiers) = (LogicalPointerButton::Primary, KeyModifiers::default());

    session.respond(&RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 });
    session.respond(&RegionEvent::PointerReleased { point, button, modifiers });

    true
}

#[test]
fn new_waits_for_an_answer_only_when_there_is_work_to_lose() -> TestOutcome {
    let folder = WorkFolder::named("new")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };

    assert!(ran(&mut session, OperatorId::WM_READ_HOMEFILE, ""));
    assert!(!session.popups_open(), "nothing was changed, so nothing is asked");

    let factory = object_count(&mut session);

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));
    assert!(ran(&mut session, OperatorId::WM_READ_HOMEFILE, ""));
    assert_eq!(object_count(&mut session), factory + 1, "the project stays until the prompt is answered");
    assert!(pressed(&mut session, SavePromptAnswer::Cancel));
    assert!(!session.popups_open());
    assert_eq!(object_count(&mut session), factory + 1);

    assert!(ran(&mut session, OperatorId::WM_READ_HOMEFILE, ""));
    assert!(pressed(&mut session, SavePromptAnswer::Discard));
    assert_eq!(object_count(&mut session), factory);

    Ok(())
}

#[test]
fn save_writes_the_project_and_then_quits() -> TestOutcome {
    let folder = WorkFolder::named("quit")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };
    let path = folder.0.join("scene.melyth");

    session.melyth().engine.apply_action(Action::File(FileAction::Save { path }))?;

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));

    session.asked_to_quit();

    assert!(!session.quits());
    assert!(pressed(&mut session, SavePromptAnswer::Save));
    assert!(session.quits());
    assert!(!holds_unsaved_work(&mut session));

    Ok(())
}

#[test]
fn a_project_with_no_file_asks_where_instead_of_quitting() -> TestOutcome {
    let folder = WorkFolder::named("untitled")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));

    session.asked_to_quit();

    assert!(pressed(&mut session, SavePromptAnswer::Save));
    assert!(!session.quits());
    assert_eq!(session.wanted_file_select_title().as_deref(), Some("Save As"));

    Ok(())
}

#[test]
fn revert_reads_the_file_again_only_once_it_is_confirmed() -> TestOutcome {
    let folder = WorkFolder::named("revert")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };
    let path = folder.0.join("scene.melyth");

    session.melyth().engine.apply_action(Action::File(FileAction::Save { path }))?;

    let saved = object_count(&mut session);

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));
    assert!(ran(&mut session, OperatorId::WM_REVERT_MAINFILE, ""));
    assert_eq!(object_count(&mut session), saved + 1);
    assert!(pressed_control(&mut session, ConfirmAnswer::Cancel.control_id()));
    assert_eq!(object_count(&mut session), saved + 1);

    assert!(ran(&mut session, OperatorId::WM_REVERT_MAINFILE, ""));
    assert!(pressed_control(&mut session, ConfirmAnswer::Run.control_id()));
    assert_eq!(object_count(&mut session), saved);

    Ok(())
}
