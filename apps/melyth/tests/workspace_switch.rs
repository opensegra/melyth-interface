use melyth_app::component_shot::offscreen_surface;
use melyth_app::host_application::shown_workspaces;
use melyth_app::host_chrome::chrome_of;
use melyth_app::interface_session::InterfaceSession;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;

const WIDTH_POINTS: f32 = 1280.0;
const HEIGHT_POINTS: f32 = 772.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn session_with_every_workspace() -> Option<InterfaceSession> {
    let (surface, _layer) = offscreen_surface(WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;
    let mut session = InterfaceSession::started(surface, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT).ok()?;

    for (id, layout, uses_inspector) in shown_workspaces() {
        session.adopt_workspace(&id, layout, uses_inspector);
    }

    Some(session)
}

fn shown(session: &mut InterfaceSession, workspace: &str) {
    let store = WorkspaceLayoutStore::default();

    session.show_workspace(workspace, None);
    session.set_chrome(chrome_of(&store, workspace, false));
    session.refreshed_areas();
    session.composed_items();
    session.note_painted();
}

#[test]
fn every_workspace_shows_the_properties_tab_its_layout_stores() {
    let Some(mut session) = session_with_every_workspace() else {
        return;
    };

    let store = WorkspaceLayoutStore::default();
    let mut wrong: Vec<String> = Vec::new();

    for (workspace, _, _) in shown_workspaces() {
        shown(&mut session, &workspace);

        let wanted = store.properties_tab_of(&workspace).id();
        let tabs = session.shown_properties_tabs();

        if tabs.iter().any(|tab| tab != wanted) {
            wrong.push(format!("{workspace} wanted {wanted}, shows {tabs:?}"));
        }
    }

    assert!(wrong.is_empty(), "{} workspaces show the wrong tab: {wrong:#?}", wrong.len());
}

#[test]
fn switching_the_workspace_switches_the_properties_tab() {
    let Some(mut session) = session_with_every_workspace() else {
        return;
    };

    shown(&mut session, "layout");

    let layout_tabs = session.shown_properties_tabs();

    assert_eq!(layout_tabs, vec!["object".to_owned()], "the layout workspace starts on the object tab");

    shown(&mut session, "shading");

    assert_eq!(session.shown_properties_tabs(), vec!["world".to_owned()], "shading starts on the world tab");

    shown(&mut session, "layout");

    assert_eq!(session.shown_properties_tabs(), layout_tabs, "coming back shows the layout tab again");
}

#[test]
fn every_workspace_draws_its_own_controls() {
    let Some(mut session) = session_with_every_workspace() else {
        return;
    };

    let mut drawn: Vec<(String, usize)> = Vec::new();
    let mut empty: Vec<String> = Vec::new();

    for (workspace, _, _) in shown_workspaces() {
        shown(&mut session, &workspace);

        let places = session.control_places();

        if places.is_empty() {
            empty.push(workspace.clone());
        }

        drawn.push((workspace, places.len()));
    }

    println!("{drawn:#?}");
    assert!(empty.is_empty(), "{} workspaces drew no control: {empty:?}", empty.len());
    assert!(drawn.iter().map(|(_, count)| *count).collect::<std::collections::BTreeSet<usize>>().len() > 1);
}
