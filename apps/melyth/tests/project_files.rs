use std::path::PathBuf;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::data::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::popup::save_prompt_form::SavePromptAnswer;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 1.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

struct WorkFolder(PathBuf);

impl WorkFolder {
    fn named(name: &str) -> std::io::Result<Self> {
        let folder = std::env::temp_dir().join(format!("melyth-project-files-{name}-{}", std::process::id()));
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
    let place = session.popup_targets().into_iter().find(|target| target.control_id == answer.control_id());
    let Some(point) = place.map(|target| target.rect.centre()) else { return false };
    let (button, modifiers) = (LogicalPointerButton::Primary, KeyModifiers::default());

    session.respond(&RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 });
    session.respond(&RegionEvent::PointerReleased { point, button, modifiers });

    true
}

#[test]
fn save_asks_where_once_and_then_writes_the_same_file() -> TestOutcome {
    let folder = WorkFolder::named("save")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };

    assert!(ran(&mut session, OperatorId::WM_SAVE_MAINFILE, ""));
    assert_eq!(session.wanted_file_select_title().as_deref(), Some("Save As"));

    session.melyth().file_select_wanted = None;

    let path = folder.0.join("scene.melyth");

    session.melyth().engine.apply_action(Action::File(FileAction::Save { path: path.clone() }))?;

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));
    assert!(holds_unsaved_work(&mut session));
    assert!(ran(&mut session, OperatorId::WM_SAVE_MAINFILE, ""));
    assert!(!holds_unsaved_work(&mut session));
    assert_eq!(session.wanted_file_select_title(), None);

    assert!(ran(&mut session, OperatorId::WM_SAVE_MAINFILE, "incremental"));
    assert!(folder.0.join("scene1.melyth").exists());
    assert_eq!(session.melyth().engine.document_path(), Some(folder.0.join("scene1.melyth").as_path()));

    Ok(())
}

#[test]
fn save_copy_asks_for_a_copy_and_not_for_a_new_place() -> TestOutcome {
    let folder = WorkFolder::named("copy")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };

    assert!(ran(&mut session, OperatorId::WM_SAVE_AS_MAINFILE, "copy"));
    assert_eq!(session.wanted_file_select_title().as_deref(), Some("Save Copy"));

    Ok(())
}

#[test]
fn new_starts_from_the_saved_startup_file() -> TestOutcome {
    let folder = WorkFolder::named("new")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };
    let factory = object_count(&mut session);

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));
    assert!(ran(&mut session, OperatorId::WM_READ_HOMEFILE, "no_app_template"));
    assert!(pressed(&mut session, SavePromptAnswer::Discard));
    assert_eq!(object_count(&mut session), factory);

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));
    assert!(ran(&mut session, OperatorId::WM_SAVE_HOMEFILE, ""));
    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));
    assert!(ran(&mut session, OperatorId::WM_READ_HOMEFILE, "no_app_template"));
    assert!(pressed(&mut session, SavePromptAnswer::Discard));
    assert_eq!(object_count(&mut session), factory + 1);

    Ok(())
}

#[test]
fn factory_preferences_keep_the_open_project() -> TestOutcome {
    let folder = WorkFolder::named("factory-preferences")?;
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };

    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD, ""));

    let objects = object_count(&mut session);

    assert!(ran(&mut session, OperatorId::WM_READ_FACTORY_USERPREF, ""));
    assert_eq!(object_count(&mut session), objects);
    assert!(holds_unsaved_work(&mut session));

    Ok(())
}
