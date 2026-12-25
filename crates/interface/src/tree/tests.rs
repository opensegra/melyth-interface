use crate::tree::interface_node::{InterfaceNode, InterfaceNodeKind};
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::interface_tree::NO_READ_KEYS;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::paint_instance::{PAINT_INSTANCE_BYTES, PaintInstance};
use crate::tree::widget_content::WidgetContent;
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::field_member::{FieldMember, MemberStep};

const ROW_HEIGHT: f32 = 20.0;
const PART: TreePartId = TreePartId::TEST;

#[derive(Clone, Copy, Debug, PartialEq)]
struct LabelContent {
    glyph_count: u16,
    line_count: u16,
    shade: u8,
}

impl WidgetContent for LabelContent {
    type Item = PaintInstance;
    type PaintContext<'frame> = ();

    fn measure_height(&self, _width: f32, _context: &mut ()) -> f32 {
        ROW_HEIGHT * f32::from(self.line_count)
    }

    fn paint_items(&self, rect: TreeNodeRect, _context: &mut (), items: &mut Vec<PaintInstance>) {
        for position in 0..2 + usize::from(self.glyph_count) {
            items.push(PaintInstance {
                rect: [rect.x + position as f32 * 7.0, rect.y, 7.0, rect.height],
                colour: [self.shade, 40, 40, 255],
                ..PaintInstance::default()
            });
        }
    }
}

fn label(glyph_count: u16) -> LabelContent {
    LabelContent { glyph_count, line_count: 1, shade: 0 }
}

fn key(field: u32) -> DataKey {
    DataKey { owner_id: 7, field }
}

struct TwoPanels {
    tree: InterfaceTree<LabelContent>,
    region: InterfaceNodeId,
    upper: Vec<InterfaceNodeId>,
    lower: Vec<InterfaceNodeId>,
}

fn two_panels() -> TwoPanels {
    let mut tree = InterfaceTree::default();
    let window = tree.add_window(PART);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, PART).expect("workspace");
    let area = tree.add_container(workspace, InterfaceNodeKind::Area, PART).expect("area");
    let region = tree.add_container(area, InterfaceNodeKind::Region, PART).expect("region");
    let upper_panel = tree.add_container(region, InterfaceNodeKind::Panel, PART).expect("upper panel");
    let lower_panel = tree.add_container(region, InterfaceNodeKind::Panel, PART).expect("lower panel");
    let upper = (0..3)
        .map(|field| tree.add_widget(upper_panel, PART, label(5), &[key(field)]).expect("upper widget"))
        .collect();
    let lower = (3..6)
        .map(|field| tree.add_widget(lower_panel, PART, label(5), &[key(field)]).expect("lower widget"))
        .collect();

    tree.set_region_rect(region, TreeNodeRect { x: 0.0, y: 0.0, width: 300.0, height: 600.0 }, &mut ())
        .expect("region rect");
    tree.clear_frame_changes();

    TwoPanels { tree, region, upper, lower }
}

fn paint_revision(tree: &InterfaceTree<LabelContent>, id: InterfaceNodeId) -> u32 {
    tree.node(id).expect("live node").revisions.paint
}

#[test]
fn a_value_change_repaints_only_its_reader_in_place() {
    let mut panels = two_panels();
    let reader = panels.upper[1];
    let start_before = panels.tree.node(reader).expect("reader").instance_start;
    let others_before: Vec<u32> =
        panels.upper.iter().chain(&panels.lower).map(|id| paint_revision(&panels.tree, *id)).collect();

    let radius = panels.tree.apply_change_set(&[key(1)], |_, _, content| content.shade = 200, &mut ());

    assert_eq!(radius.widgets_refreshed, 1);
    assert_eq!(radius.widgets_repainted, 1);
    assert_eq!(radius.nodes_laid_out, 0);
    assert_eq!(radius.instances_rewritten, 7);
    assert_eq!(radius.upload_bytes, 7 * PAINT_INSTANCE_BYTES as u64);
    assert_eq!(panels.tree.node(reader).expect("reader").instance_start, start_before);
    assert_eq!(panels.tree.instances_of(reader.index)[0].colour[0], 200);
    for (position, id) in panels.upper.iter().chain(&panels.lower).enumerate() {
        let expected = others_before[position] + u32::from(*id == reader);
        assert_eq!(paint_revision(&panels.tree, *id), expected);
    }

    let buffer = panels.tree.region_buffer(panels.region).expect("region buffer");

    assert_eq!(buffer.damage_rects().len(), 1);
    assert_eq!(buffer.upload_ranges().len(), 1);
}

#[test]
fn a_taller_widget_lays_out_its_panel_and_moves_only_what_is_below() {
    let mut panels = two_panels();
    let grown = panels.upper[1];
    let above = panels.upper[0];
    let above_revision = paint_revision(&panels.tree, above);
    let lower_y_before = panels.tree.node(panels.lower[0]).expect("lower").rect.y;

    let radius = panels.tree.apply_change_set(&[key(1)], |_, _, content| content.line_count = 2, &mut ());

    assert_eq!(paint_revision(&panels.tree, above), above_revision);
    assert_eq!(panels.tree.node(grown).expect("grown").rect.height, 2.0 * ROW_HEIGHT);
    assert_eq!(panels.tree.node(panels.lower[0]).expect("lower").rect.y, lower_y_before + ROW_HEIGHT);
    assert_eq!(radius.widgets_repainted, 5);
    assert!(radius.nodes_laid_out < 10, "laid out {}", radius.nodes_laid_out);
}

#[test]
fn an_unchanged_size_below_a_change_is_not_laid_out_again() {
    let mut panels = two_panels();
    let lower_revision = paint_revision(&panels.tree, panels.lower[2]);

    panels.tree.apply_change_set(&[key(1)], |_, _, content| content.glyph_count = 9, &mut ());

    assert_eq!(paint_revision(&panels.tree, panels.lower[2]), lower_revision);
}

#[test]
fn a_new_instance_count_takes_a_new_range_and_frees_the_old_one() {
    let mut panels = two_panels();
    let reader = panels.upper[0];
    let start_before = panels.tree.node(reader).expect("reader").instance_start;
    let length_before = panels.tree.region_buffer(panels.region).expect("buffer").instances.len();

    panels.tree.apply_change_set(&[key(0)], |_, _, content| content.glyph_count = 9, &mut ());

    let moved_start = panels.tree.node(reader).expect("reader").instance_start;

    panels.tree.apply_change_set(&[key(0)], |_, _, content| content.glyph_count = 5, &mut ());

    assert_ne!(moved_start, start_before);
    assert_eq!(panels.tree.node(reader).expect("reader").instance_start, start_before);
    assert_eq!(panels.tree.region_buffer(panels.region).expect("buffer").instances.len(), length_before + 11);
}

#[test]
fn a_removed_node_s_id_is_refused_and_its_readers_are_dropped() {
    let mut panels = two_panels();
    let removed = panels.lower[0];

    panels.tree.remove_subtree(removed).expect("remove");

    let reused = panels
        .tree
        .add_widget(InterfaceNodeId { index: 5, generation: 0 }, PART, label(1), NO_READ_KEYS)
        .map(|id| id.index);
    let radius = panels.tree.apply_change_set(&[key(3)], |_, _, content| content.shade = 9, &mut ());

    assert_eq!(panels.tree.node(removed).err(), Some(InterfaceTreeError::StaleNode(removed)));
    assert!(reused.is_ok());
    assert_eq!(radius.widgets_refreshed, 0);
}

#[test]
fn a_widget_cannot_hang_from_an_area() {
    let mut tree: InterfaceTree<LabelContent> = InterfaceTree::default();
    let window = tree.add_window(PART);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, PART).expect("workspace");
    let area = tree.add_container(workspace, InterfaceNodeKind::Area, PART).expect("area");

    let refused = tree.add_widget(area, PART, label(1), NO_READ_KEYS);

    assert_eq!(
        refused.err(),
        Some(InterfaceTreeError::ChildNotAllowed { parent: InterfaceNodeKind::Area, child: InterfaceNodeKind::Widget })
    );
}

#[test]
fn scrolling_rewrites_no_instance() {
    let mut panels = two_panels();

    let radius = panels.tree.scroll_region(panels.region, -40.0).expect("scroll");

    assert_eq!(radius.instances_rewritten, 0);
    assert_eq!(radius.damage_rects, 1);
    assert_eq!(panels.tree.region_buffer(panels.region).expect("buffer").scroll_offset_y, -40.0);
}

#[test]
fn nodes_and_instances_stay_small() {
    assert_eq!(std::mem::size_of::<PaintInstance>(), 40);
    assert!(std::mem::size_of::<InterfaceNode>() <= 64, "{}", std::mem::size_of::<InterfaceNode>());
}

#[test]
fn a_write_to_one_member_refreshes_only_the_readers_of_that_member_and_of_the_whole_field() {
    let mut panels = two_panels();
    let panel_id = panels.tree.add_container(panels.region, InterfaceNodeKind::Panel, PART).expect("modifier panel");
    let modifiers = key(9);
    let member = |stable_id: u64| FieldMember::WHOLE.with_step(MemberStep::Element(stable_id));
    let bevel = FieldKey { key: modifiers, member: member(11) };
    let subdivision = FieldKey { key: modifiers, member: member(12) };
    let reads_bevel = panels.tree.add_widget(panel_id, PART, label(5), &[bevel]).expect("bevel reader");
    let reads_subdivision = panels.tree.add_widget(panel_id, PART, label(5), &[subdivision]).expect("other reader");
    let reads_every_modifier = panels.tree.add_widget(panel_id, PART, label(5), &[modifiers]).expect("whole reader");
    let mut refreshed = Vec::new();

    panels.tree.apply_change_set(&[bevel], |_, reader, _| refreshed.push(reader), &mut ());

    assert!(refreshed.contains(&reads_bevel) && refreshed.contains(&reads_every_modifier));
    assert!(!refreshed.contains(&reads_subdivision));
}
