use std::path::PathBuf;
use std::time::{Duration, Instant};

use melyth_action_values::operator_connection::OperatorId;
use melyth_app::component_shot::offscreen_surface;
use melyth_app::interface_session::InterfaceSession;
use melyth_interface::hit_path::pressed_operation::PressedOperation;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 1.0;
const AN_HOUR: Duration = Duration::from_secs(60 * 60);

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

struct RecoveryFolder(PathBuf);

impl RecoveryFolder {
    fn named(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("melyth-session-recovery-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);

        Self(folder)
    }
}

impl Drop for RecoveryFolder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn opened_session(folder: &RecoveryFolder) -> Result<Option<InterfaceSession>, Box<dyn std::error::Error>> {
    let Ok((surface, _layer)) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT) else {
        return Ok(None);
    };
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT)?;

    session.keep_recovery_files_in(&folder.0);
    session.open_with_chosen_interface(&[])?;
    session.show_workspace("layout", None);
    session.refreshed_areas();

    Ok(Some(session))
}

fn ran(session: &mut InterfaceSession, operator: OperatorId) -> bool {
    session.run_operator(&PressedOperation::of_operator(operator))
}

#[test]
fn quitting_keeps_the_session_and_recover_last_session_opens_it() -> TestOutcome {
    let folder = RecoveryFolder::named("quit");
    let Some(mut closed) = opened_session(&folder)? else { return Ok(()) };

    assert!(!ran(&mut closed, OperatorId::WM_RECOVER_LAST_SESSION), "no session is kept yet");
    assert!(ran(&mut closed, OperatorId::MESH_PRIMITIVE_CUBE_ADD));

    let added = closed.active_part_name();

    assert!(closed.keep_session_on_quit());
    assert!(folder.0.join("quit.melyth").exists());
    assert!(!closed.keep_session_on_quit(), "a session is kept once");

    let Some(mut opened) = opened_session(&folder)? else { return Ok(()) };

    assert_ne!(opened.active_part_name(), added, "a new launch opens the startup project");
    assert!(ran(&mut opened, OperatorId::WM_RECOVER_LAST_SESSION));
    assert_eq!(opened.active_part_name(), added);

    Ok(())
}

#[test]
fn unsaved_work_is_auto_saved_when_the_timer_is_due_and_not_before() -> TestOutcome {
    let folder = RecoveryFolder::named("timer");
    let Some(mut session) = opened_session(&folder)? else { return Ok(()) };
    let started = Instant::now();

    assert!(!session.auto_saved_when_due(started + AN_HOUR), "a project with no unsaved work writes nothing");
    assert!(ran(&mut session, OperatorId::MESH_PRIMITIVE_CUBE_ADD));
    assert!(!session.auto_saved_when_due(started + AN_HOUR), "the timer starts again after each check");
    assert!(session.auto_saved_when_due(started + AN_HOUR * 2));

    let written = std::fs::read_dir(&folder.0)?
        .filter_map(|listed| listed.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with("_autosave.melyth"))
        .count();

    assert_eq!(written, 1);
    assert!(ran(&mut session, OperatorId::WM_RECOVER_AUTO_SAVE));
    assert_eq!(session.wanted_file_select_title().as_deref(), Some("Recover Auto Save"));

    Ok(())
}
