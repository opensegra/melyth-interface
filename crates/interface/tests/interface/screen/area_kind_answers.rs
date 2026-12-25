use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::docked_shelf::DockedShelf;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::ScreenEditor;

const VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };

fn every_editor() -> Vec<ScreenEditor> {
    vec![
        ScreenEditor::Viewport,
        ScreenEditor::Properties { tab: "object".to_owned() },
        ScreenEditor::Outliner { display: "VIEW_LAYER".to_owned() },
        ScreenEditor::Timeline,
        ScreenEditor::TopBar,
        ScreenEditor::WorkspaceSidebar,
        ScreenEditor::StatusBar,
        ScreenEditor::Notice { title: "Notice".to_owned(), lines: vec!["line".to_owned()] },
        ScreenEditor::Image { uv: false },
        ScreenEditor::Image { uv: true },
        ScreenEditor::Nodes { kind: NodeEditorKind::Shader },
        ScreenEditor::Nodes { kind: NodeEditorKind::Compositor },
        ScreenEditor::Animation { kind: AnimationEditorKind::Graph },
        ScreenEditor::Media { editor: MediaEditorKind::Sequencer },
        ScreenEditor::Preferences,
        ScreenEditor::Text,
        ScreenEditor::Console,
        ScreenEditor::Info,
        ScreenEditor::Spreadsheet,
        ScreenEditor::FileBrowser { assets: false },
        ScreenEditor::FileBrowser { assets: true },
        ScreenEditor::Reference { mode: "compare".to_owned() },
    ]
}

#[test]
fn only_the_viewport_part_draws_the_scene_view() {
    for editor in every_editor() {
        let part = part_region_for(&editor, &VIEW, 1);

        assert_eq!(part.draws_scene_view(), editor == ScreenEditor::Viewport, "{editor:?}");
    }
}

#[test]
fn each_part_names_the_shelf_it_docks_and_an_image_editor_docks_none_until_it_paints() {
    for editor in every_editor() {
        let wanted = match editor {
            ScreenEditor::Viewport => Some(DockedShelf::Scene),
            ScreenEditor::Nodes { kind: NodeEditorKind::Compositor } => Some(DockedShelf::Compositor),
            _ => None,
        };

        assert_eq!(part_region_for(&editor, &VIEW, 1).docked_shelf(), wanted, "{editor:?}");
    }
}

#[test]
fn only_viewport_tools_follow_the_mode() {
    let families: Vec<AreaFamily> = every_editor().iter().map(ScreenEditor::family).collect();

    assert!(families.iter().all(|family| family.uses_mode_tools() == (*family == AreaFamily::Viewport)));
}

#[test]
fn an_editor_choice_ignores_the_state_an_area_keeps_and_compares_the_rest() {
    let properties = |tab: &str| ScreenEditor::Properties { tab: tab.to_owned() };

    assert!(properties("object").is_same_choice_as(&properties("render")), "the tab is the area's own");
    assert!(ScreenEditor::Image { uv: false }.is_same_choice_as(&ScreenEditor::Image { uv: false }));
    assert!(!ScreenEditor::Image { uv: false }.is_same_choice_as(&ScreenEditor::Image { uv: true }));
    assert!(!ScreenEditor::Viewport.is_same_choice_as(&ScreenEditor::Timeline));
}

#[test]
fn an_editor_hands_its_own_state_to_the_part_that_adopts_it() {
    let notice = ScreenEditor::Notice { title: "Saved".to_owned(), lines: vec!["one".to_owned()] };

    assert_eq!(ScreenEditor::Properties { tab: "render".to_owned() }.properties_tab(), Some("render"));
    assert_eq!(ScreenEditor::Outliner { display: "SCENES".to_owned() }.outliner_display(), Some("SCENES"));
    assert_eq!(notice.notice(), Some(("Saved", &["one".to_owned()][..])));
    assert_eq!(ScreenEditor::Viewport.properties_tab(), None);
}
