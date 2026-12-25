use melyth_app::host_application::shown_workspaces;
use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::workspace::Workspace;

#[test]
fn every_listed_workspace_converts_to_a_screen_tree() {
    let listed: Vec<&str> = Workspace::blender()
        .iter()
        .filter(|workspace| workspace.default_layout.is_some())
        .map(|workspace| workspace.id.as_str())
        .collect();
    let shown = shown_workspaces();
    let opened: Vec<&str> = shown.iter().map(|(id, _, _)| id.as_str()).collect();

    assert_eq!(opened, listed);
    assert!(!listed.is_empty());
}

#[test]
fn every_screen_tree_names_at_least_one_area() {
    for (id, tree, _) in shown_workspaces() {
        assert!(!tree.area_frames(PointRect::new(0.0, 0.0, 1280.0, 800.0), 2.0).is_empty(), "{id} laid out no areas");
    }
}
