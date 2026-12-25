use std::collections::BTreeSet;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::tree::interface_node::{InterfaceNodeKind, NodeRevisions};
use melyth_interface::tree::node_id::InterfaceNodeId;
use melyth_interface::tree::read_keys::{INTERFACE_STATE, PROJECT_MODE, reads_reaching};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const WINDOW_WIDTH_POINTS: f32 = 1400.0;
const WINDOW_HEIGHT_POINTS: f32 = 900.0;
const PIXELS_PER_POINT: f32 = 2.0;
const PROPERTIES_AREA: i64 = 1;
const SECOND_AREA: i64 = 2;
const SPLIT: i64 = 3;
const UNCHANGED_FRAME_ROW: &str = "interface.draw-items-repainted-on-an-unchanged-frame";
const BEYOND_HOVER_ROW: &str = "interface.paint-groups-repainted-beyond-the-hovered-control";

fn properties_beside(second: ScreenEditor) -> ScreenAreaTree {
    let properties = ScreenEditor::Properties { tab: "object".to_owned() };

    ScreenAreaTree::Split {
        id: SPLIT,
        direction: SplitDirection::SideBySide,
        fraction: 0.5,
        first: Box::new(ScreenAreaTree::Area { id: PROPERTIES_AREA, editor: properties }),
        second: Box::new(ScreenAreaTree::Area { id: SECOND_AREA, editor: second }),
    }
}

fn painted(layout: ScreenAreaTree) -> (InterfaceScreen, GlyphAtlas) {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .unwrap_or_else(|error| panic!("the interface font reads: {error}"));
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("layout", Some(layout));
    screen.painted_groups(&mut atlas);
    screen.note_painted();

    (screen, atlas)
}

fn nodes_of(screen: &InterfaceScreen, area_id: i64) -> Vec<(InterfaceNodeId, Option<NodeRevisions>)> {
    let tree = screen.window_tree().tree();
    let area = screen.shown_area(area_id).unwrap_or_else(|| panic!("area {area_id} is shown"));

    area.widget_tree()
        .widgets()
        .iter()
        .map(|widget| (widget.node(), tree.node(widget.node()).ok().map(|node| node.revisions)))
        .collect()
}

fn readers_by_their_reads(screen: &InterfaceScreen, changed: DataKey) -> BTreeSet<(u32, u32)> {
    let reaching = reads_reaching(changed);

    screen
        .every_shown_area()
        .flat_map(|area| area.widget_tree().widgets())
        .filter(|widget| widget.reads.iter().any(|read| reaching.contains(read)))
        .map(|widget| (widget.node().index, widget.node().generation))
        .collect()
}

#[test]
fn two_areas_hang_under_one_window_node_of_one_tree() {
    let outliner = ScreenEditor::Outliner { display: "viewLayer".to_owned() };
    let (screen, _) = painted(properties_beside(outliner));
    let window = screen.window_tree();
    let tree = window.tree();
    let window_nodes = tree.nodes.iter().filter(|node| node.kind == InterfaceNodeKind::Window).count();

    assert_eq!(window_nodes, 1, "the window holds one tree with one Window node");

    for area_id in [PROPERTIES_AREA, SECOND_AREA] {
        let area = screen.shown_area(area_id).unwrap_or_else(|| panic!("area {area_id} is shown"));
        let node = window.area_node(area_id).unwrap_or_else(|| panic!("area {area_id} is on the window tree"));
        let workspace = tree.nodes[node.index as usize].parent;

        assert_eq!(area.widget_tree().area_node(), Some(node));
        assert_eq!(workspace, window.workspace_node().index);
        assert_eq!(tree.nodes[workspace as usize].parent, window.window_node().index);
        assert!(!area.widget_tree().widgets().is_empty(), "area {area_id} holds no widget");

        for widget in area.widget_tree().widgets() {
            assert_eq!(window.area_of(widget.node()), Some(area_id), "{} hangs elsewhere", widget.place.control_id);
        }
    }

    let properties = screen.shown_area(PROPERTIES_AREA).expect("the properties area is shown");
    let second = screen.shown_area(SECOND_AREA).expect("the second area is shown");

    assert!(properties.widget_tree().is_grafted(), "the properties part's own tree is grafted");
    assert!(second.widget_tree().is_grafted(), "the outliner part's own tree is grafted");
}

#[test]
fn a_retained_paint_leaves_the_window_current() {
    let outliner = ScreenEditor::Outliner { display: "viewLayer".to_owned() };
    let (screen, _) = painted(properties_beside(outliner));

    assert!(!screen.needs_paint(), "the window asks to be painted again after a retained paint changed nothing");
}

#[test]
fn the_viewport_part_is_grafted_with_its_own_tree() {
    let (screen, _) = painted(properties_beside(ScreenEditor::Viewport));
    let viewport = screen.shown_area(SECOND_AREA).expect("the viewport area is shown");

    assert!(viewport.widget_tree().is_grafted(), "the viewport part's section-cut tree is grafted");
}

#[test]
fn rebuilding_one_area_leaves_the_other_areas_nodes_and_revisions() {
    let (mut screen, mut atlas) = painted(properties_beside(ScreenEditor::Viewport));
    let properties_before = nodes_of(&screen, PROPERTIES_AREA);
    let second_before = screen.window_tree().area_node(SECOND_AREA);
    let outliner = ScreenEditor::Outliner { display: "viewLayer".to_owned() };

    assert!(screen.show_editor_in_area(SECOND_AREA, &outliner));

    screen.painted_groups(&mut atlas);
    screen.note_painted();

    assert!(second_before.is_some());
    assert_ne!(screen.window_tree().area_node(SECOND_AREA), second_before, "the changed area was not rebuilt");
    assert_eq!(nodes_of(&screen, PROPERTIES_AREA), properties_before, "the untouched area's nodes moved");
}

#[test]
fn a_changed_key_reaches_only_the_window_tree_widgets_that_read_it_across_areas() {
    let (mut screen, _) = painted(properties_beside(ScreenEditor::Viewport));
    let window = screen.window_tree();
    let every_widget: usize = screen.every_shown_area().map(|area| area.widget_tree().widgets().len()).sum();

    for changed in [PROJECT_MODE, INTERFACE_STATE] {
        let reached: BTreeSet<(u32, u32)> = window
            .widgets_reading(FieldKey::whole(changed))
            .into_iter()
            .map(|node| (node.index, node.generation))
            .collect();

        assert!(!reached.is_empty(), "{changed:?} reaches no widget");
        assert!(reached.len() < every_widget, "{changed:?} reaches every widget of the window");
        assert_eq!(
            reached,
            readers_by_their_reads(&screen, changed),
            "{changed:?} reaches a widget that does not read it"
        );
    }

    for area_id in [PROPERTIES_AREA, SECOND_AREA] {
        if let Some(read) = screen.shown_area_mut(area_id) {
            read.read_revision = Some(0);
        }
    }

    screen.note_readers_changed();

    let areas = screen.areas_reading(&[INTERFACE_STATE]);

    assert_eq!(
        areas,
        BTreeSet::from([PROPERTIES_AREA, SECOND_AREA]),
        "the key reaches both areas: widget readers on the window tree, region readers on the area index"
    );
}

#[test]
fn a_region_that_reads_keys_without_a_keyed_control_is_reached() {
    let notice = ScreenEditor::Notice { title: "Notice".to_owned(), lines: vec!["A line".to_owned()] };
    let (mut screen, _) = painted(ScreenAreaTree::Area { id: SECOND_AREA, editor: notice });

    if let Some(read) = screen.shown_area_mut(SECOND_AREA) {
        read.read_revision = Some(0);
    }

    screen.note_readers_changed();

    let area = screen.shown_area(SECOND_AREA).expect("the notice area is shown");

    assert!(area.targets().is_empty(), "the notice draws no control");
    assert!(area.widget_tree().region_reads().contains(&INTERFACE_STATE));
    assert!(!screen.window_tree().areas_reading(&[INTERFACE_STATE]).contains(&SECOND_AREA));
    assert!(screen.areas_reading(&[INTERFACE_STATE]).contains(&SECOND_AREA), "region reads are not indexed");
}

#[test]
fn hovering_one_control_repaints_only_its_widget_and_an_unchanged_frame_paints_nothing() {
    let (mut screen, mut atlas) = painted(properties_beside(ScreenEditor::Preferences));
    let unchanged = screen.painted_groups(&mut atlas);
    let unchanged_items: usize = unchanged.changed.iter().map(|group| group.items.len()).sum();

    screen.note_painted();
    println!("SLICE measured {UNCHANGED_FRAME_ROW} {unchanged_items}");

    assert_eq!(unchanged_items, 0, "a frame with no change handed {unchanged_items} draw items to the renderer");
    assert!(unchanged.changed.is_empty(), "a frame with no change repainted {} groups", unchanged.changed.len());

    let hovered = [PROPERTIES_AREA, SECOND_AREA]
        .into_iter()
        .filter_map(|area_id| screen.shown_area(area_id))
        .flat_map(|area| area.widget_tree().widgets().iter())
        .filter(|widget| {
            let control = &widget.place.control_id;

            !control.is_empty() && !control.ends_with(".decoration") && widget.bounds.width > 0.0
        })
        .min_by(|first, second| {
            let area_of = |bounds: PointRect| bounds.width * bounds.height;

            area_of(first.bounds).total_cmp(&area_of(second.bounds))
        })
        .map(|widget| (widget.place.control_id.clone(), widget.bounds))
        .unwrap_or_else(|| panic!("the screen shows a control to hover"));
    let (control, hovered) = hovered;
    let point = RegionPoint { x: hovered.x + hovered.width * 0.5, y: hovered.y + hovered.height * 0.5 };

    screen.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });

    let after_hover = screen.painted_groups(&mut atlas);
    let repainted: Vec<_> = after_hover.changed.iter().map(|group| group.bounds).collect();
    let beyond_hovered = repainted.iter().filter(|bounds| **bounds != hovered).count();

    screen.note_painted();
    println!("SLICE measured {BEYOND_HOVER_ROW} {beyond_hovered}");

    assert_eq!(repainted, vec![hovered], "hovering {control} at {hovered:?} repainted these groups: {repainted:?}");
}
