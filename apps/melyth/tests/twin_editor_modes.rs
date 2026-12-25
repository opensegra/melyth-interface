use melyth_app::component_shot::offscreen_surface;
use melyth_app::host_application::shown_workspaces;
use melyth_app::host_chrome::chrome_of;
use melyth_app::interface_session::InterfaceSession;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn opened_twin_session() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    for (id, layout, uses_inspector) in shown_workspaces() {
        session.adopt_workspace(&id, layout, uses_inspector);
    }

    session.show_workspace("layout", None);
    session.set_chrome(chrome_of(&WorkspaceLayoutStore::default(), "layout", false));

    if !session.started_twin_case() {
        return None;
    }

    session.refreshed_areas();

    Some(session)
}

fn shown_spaces(session: &mut InterfaceSession) -> Vec<String> {
    let digest = session.twin_digest();

    digest["windows"][0]
        .as_array()
        .map(|types| types.iter().filter_map(|shown| shown.as_str().map(str::to_owned)).collect())
        .unwrap_or_default()
}

#[test]
fn every_editor_mode_the_reference_records_can_be_chosen_for_a_twin_case() {
    let Some(mut session) = opened_twin_session() else { return };

    let cases = [
        ("IMAGE_EDITOR", "VIEW"),
        ("IMAGE_EDITOR", "PAINT"),
        ("IMAGE_EDITOR", "MASK"),
        ("SEQUENCE_EDITOR", "SEQUENCER"),
        ("SEQUENCE_EDITOR", "PREVIEW"),
        ("SEQUENCE_EDITOR", "SEQUENCER_PREVIEW"),
    ];

    for (space, mode) in cases {
        let shown = session.shown_editor_for_twin(space, Some(mode), None);

        assert!(shown.is_ok(), "{space} {mode}: {:?}", shown.err().map(|refusal| refusal.to_string()));
        assert!(shown_spaces(&mut session).iter().any(|shown| shown == space), "{space} {mode} is shown");
        assert!(session.started_twin_case(), "the next case starts again");
        session.refreshed_areas();
    }
}

#[test]
fn a_mode_the_editor_does_not_have_is_refused_by_name() {
    let Some(mut session) = opened_twin_session() else { return };

    let refused = session.shown_editor_for_twin("IMAGE_EDITOR", Some("SCULPT"), None);

    assert_eq!(
        refused.err().map(|refusal| refusal.to_string()).as_deref(),
        Some("Melyth's IMAGE_EDITOR has no SCULPT mode to choose")
    );
}
