#![cfg(test)]

use std::collections::HashSet;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::{InterfaceNodeId, TreePartId};
use melyth_interface::tree::node_rect::TreeNodeRect;
use melyth_interface::tree::paint_instance::PaintInstance;
use melyth_interface::tree::widget_content::WidgetContent;

const MOVED_OBJECT: u64 = 7;
const OTHER_OBJECT: u64 = 8;

#[derive(Clone, Copy)]
struct ReadingRow;

impl WidgetContent for ReadingRow {
    type Item = PaintInstance;
    type PaintContext<'frame> = ();

    fn measure_height(&self, _width: f32, _context: &mut ()) -> f32 {
        20.0
    }

    fn paint_items(&self, rect: TreeNodeRect, _context: &mut (), items: &mut Vec<PaintInstance>) {
        items.push(PaintInstance { rect: [rect.x, rect.y, 7.0, 12.0], ..PaintInstance::default() });
    }
}

struct Rows {
    tree: InterfaceTree<ReadingRow>,
    reads_moved_transform: InterfaceNodeId,
    reads_moved_transform_in_another_area: InterfaceNodeId,
    reads_other_transform: InterfaceNodeId,
    reads_moved_mode: InterfaceNodeId,
    reads_moved_delta_transform: InterfaceNodeId,
}

fn rows_of_two_areas() -> Rows {
    let part = TreePartId::TEST;
    let mut tree = InterfaceTree::with_capacity(32);
    let window = tree.add_window(part);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, part).expect("workspace");
    let first_area = tree.add_container(workspace, InterfaceNodeKind::Area, part).expect("first area");
    let second_area = tree.add_container(workspace, InterfaceNodeKind::Area, part).expect("second area");
    let first_region = tree.add_container(first_area, InterfaceNodeKind::Region, part).expect("first region");
    let second_region = tree.add_container(second_area, InterfaceNodeKind::Region, part).expect("second region");
    let first_panel = tree.add_container(first_region, InterfaceNodeKind::Panel, part).expect("first panel");
    let second_panel = tree.add_container(second_region, InterfaceNodeKind::Panel, part).expect("second panel");
    let moved_transform = DataKey::of(MOVED_OBJECT, DataField::Transform);
    let other_transform = DataKey::of(OTHER_OBJECT, DataField::Transform);
    let moved_mode = DataKey::of(MOVED_OBJECT, DataField::Mode);
    let moved_delta = DataKey::of(MOVED_OBJECT, DataField::DeltaTransform);

    let reads_moved_transform = tree.add_widget(first_panel, part, ReadingRow, &[moved_transform]).expect("a row");
    let reads_other_transform = tree.add_widget(first_panel, part, ReadingRow, &[other_transform]).expect("a row");
    let reads_moved_mode = tree.add_widget(first_panel, part, ReadingRow, &[moved_mode]).expect("a row");
    let reads_moved_delta_transform = tree.add_widget(first_panel, part, ReadingRow, &[moved_delta]).expect("a row");
    let reads_moved_transform_in_another_area =
        tree.add_widget(second_panel, part, ReadingRow, &[moved_transform]).expect("a row");

    for region in [first_region, second_region] {
        tree.set_region_rect(region, TreeNodeRect { x: 0.0, y: 0.0, width: 400.0, height: 1000.0 }, &mut ())
            .expect("the region's rect");
    }

    tree.clear_frame_changes();

    Rows {
        tree,
        reads_moved_transform,
        reads_moved_transform_in_another_area,
        reads_other_transform,
        reads_moved_mode,
        reads_moved_delta_transform,
    }
}

#[test]
fn moving_one_object_refreshes_only_the_widgets_that_read_its_transform() {
    let mut rows = rows_of_two_areas();
    let moved_transform = DataKey::of(MOVED_OBJECT, DataField::Transform);
    let mut refreshed: HashSet<InterfaceNodeId> = HashSet::new();

    let radius = rows.tree.apply_change_set(
        &[moved_transform],
        |_, widget, _| {
            refreshed.insert(widget);
        },
        &mut (),
    );

    let expected = HashSet::from([rows.reads_moved_transform, rows.reads_moved_transform_in_another_area]);

    assert_eq!(refreshed, expected);
    assert_eq!(radius.widgets_refreshed, 2);
    assert!(!refreshed.contains(&rows.reads_other_transform), "another object's transform was refreshed");
    assert!(!refreshed.contains(&rows.reads_moved_mode), "a field the object did not move was refreshed");
    assert!(!refreshed.contains(&rows.reads_moved_delta_transform), "the delta transform was refreshed");
}

#[test]
fn a_change_no_widget_reads_refreshes_no_widget() {
    let mut rows = rows_of_two_areas();
    let unread = DataKey::of(MOVED_OBJECT, DataField::Selection);

    let radius = rows.tree.apply_change_set(&[unread], |_, _, _| panic!("a widget that reads nothing changed"), &mut ());

    assert_eq!(radius.widgets_refreshed, 0);
}
