use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::AREA_ONLY_SELECTED;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, DiamondKey, FrameRange, HeaderFacts, StripBox,
};
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::fields::panel_field::known_field_key;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::header_menu::HeaderMenu;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::part_region::{typed_part, typed_part_mut};
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface::tree::interface_node::{InterfaceNodeKind, NodeRevisions};
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};
use melyth_interface::tree::read_keys::{ACTIVE_OBJECT, MODE_READS, PROJECT_MODE, reads_reaching};
use melyth_interface::tree::region_tree::RegionPiece;
use melyth_interface::tree::sectioned_part_tree::SectionedPartTree;

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 420.0, scroll_y_points: 0.0 };
const GRAPH_VIEW: RegionView = RegionView { width_points: 800.0, height_points: 500.0, scroll_y_points: 0.0 };
const NLA_VIEW: RegionView = RegionView { width_points: 900.0, height_points: 400.0, scroll_y_points: 0.0 };
const GRAPH_AREA: i64 = 1;

fn dope_sheet_snapshot(only_selected: bool) -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels: vec![
            ChannelLine {
                depth: 0,
                keys: vec![DiamondKey { frame: 10.0, selected: false, ..DiamondKey::default() }],
                ..ChannelLine::new("summary", "Summary", ChannelLineKind::Summary)
            },
            ChannelLine {
                depth: 1,
                keys: vec![DiamondKey { frame: 10.0, selected: false, ..DiamondKey::default() }],
                ..ChannelLine::new("owner", "Cube", ChannelLineKind::Owner)
            },
        ],
        header: HeaderFacts {
            only_selected,
            menus: vec![HeaderMenu { title: "View".to_owned(), menu_id: "DOPESHEET_MT_view".to_owned() }],
            ..HeaderFacts::default()
        },
        ..AnimationEditorsSnapshot::default()
    }
}

fn nla_snapshot() -> AnimationEditorsSnapshot {
    let strips = vec![
        StripBox { name: "Walk".to_owned(), start: 10.0, end: 30.0, ..StripBox::default() },
        StripBox { name: "Run".to_owned(), start: 40.0, end: 60.0, selected: true, ..StripBox::default() },
    ];
    AnimationEditorsSnapshot {
        channels: vec![
            ChannelLine::new("owner", "Cube", ChannelLineKind::Owner),
            ChannelLine { strips, depth: 1, ..ChannelLine::new("track.0", "NlaTrack", ChannelLineKind::NlaTrack) },
        ],
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn every_widget_revision(part: &SectionedPartTree) -> HashMap<InterfaceNodeId, NodeRevisions> {
    let mut revisions = HashMap::new();

    for (index, node) in part.tree().nodes.iter().enumerate() {
        if node.kind == InterfaceNodeKind::Widget {
            let id = InterfaceNodeId { index: index as u32, generation: node.generation };

            revisions.insert(id, node.revisions);
        }
    }

    revisions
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

fn widgets_under(tree: &InterfaceTree<RegionPiece>, parent: InterfaceNodeId) -> BTreeSet<u32> {
    let mut ids = BTreeSet::new();
    let Ok(node) = tree.node(parent) else { return ids };

    let mut child = node.first_child;

    while child != NO_NODE_INDEX {
        ids.insert(child);
        child = tree.nodes[child as usize].next_sibling;
    }

    ids
}

#[test]
fn dope_sheet_supplies_ordered_retained_sections_with_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);

    let mut part = part_region_for(&ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet }, &VIEW, 1);
    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("dope sheet has no retained part tree")?;
    let canvas = tree.canvas.ok_or("dope sheet retained canvas is missing")?;
    let canvas_node = tree.tree.node(canvas).map_err(|_| "dope sheet retained canvas is stale")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(canvas_node.kind, InterfaceNodeKind::ViewportLayer);
    assert_eq!(regions, [RegionType::Window, RegionType::Channels, RegionType::Header]);
    assert!(tree.background.is_some());

    let header = tree.drawn.last().ok_or("header section missing")?;
    let mut widget = tree.tree.node(header.node).map_err(|_| "header tree node missing")?.first_child;
    let mut retained_ids = Vec::new();

    while widget != NO_NODE_INDEX {
        let node = &tree.tree.nodes[widget as usize];

        for mark in tree.tree.instances_of(widget) {
            if let WidgetMark::Hit(target) = mark {
                retained_ids.push(target.control_id.as_str());
                assert!(
                    tree.tree
                        .readers_of_key
                        .values()
                        .any(|readers| readers.iter().any(|reader| reader.node.index == widget))
                );
            }
        }

        widget = node.next_sibling;
    }

    assert!(!retained_ids.is_empty());

    for target in &targets {
        assert!(retained_ids.contains(&target.control_id.as_str()), "missing header/body target {}", target.control_id);
    }

    assert!(part.toggle_sidebar());
    draws.clear();
    part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);

    let tree = part.part_tree().ok_or("dope sheet has no retained part tree")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(tree.canvas, Some(canvas));
    assert_eq!(regions, [RegionType::Window, RegionType::Channels, RegionType::Header, RegionType::Ui]);

    Ok(())
}

#[test]
fn dope_sheet_key_change_repaints_only_its_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::Animation { kind: AnimationEditorKind::DopeSheet }, &VIEW, 1);

    {
        let editor = typed_part_mut::<AnimationEditorsRegion>(part.as_mut()).ok_or("dope sheet region missing")?;
        editor.adopt(dope_sheet_snapshot(false));
    }

    let mut draws = Vec::new();

    part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);

    let changed_key = known_field_key(AREA_ONLY_SELECTED).ok_or("missing key for AREA_ONLY_SELECTED")?;
    let (before, builds_before, readers) = {
        let editor = typed_part::<AnimationEditorsRegion>(part.as_ref()).ok_or("dope sheet region missing")?;
        let tree = editor.part_tree();
        let readers: BTreeSet<u32> =
            tree.widgets_reading(FieldKey::whole(changed_key)).iter().map(|widget| widget.index).collect();

        (every_widget_revision(tree), tree.section_builds(), readers)
    };

    assert!(!readers.is_empty(), "AREA_ONLY_SELECTED toggle must have at least one reader");

    {
        let editor = typed_part_mut::<AnimationEditorsRegion>(part.as_mut()).ok_or("dope sheet region missing")?;
        editor.adopt(dope_sheet_snapshot(true));
    }

    draws.clear();
    part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);

    let editor = typed_part::<AnimationEditorsRegion>(part.as_ref()).ok_or("dope sheet region missing")?;
    let tree = editor.part_tree();
    let after = every_widget_revision(tree);

    assert_eq!(tree.section_builds(), builds_before);
    assert_eq!(before.len(), after.len());
    assert!(readers.len() < after.len(), "AREA_ONLY_SELECTED must not reach every widget");

    Ok(())
}

#[test]
fn graph_editor_supplies_ordered_retained_sections_with_readers() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let content = PointRect::new(0.0, 0.0, GRAPH_VIEW.width_points, GRAPH_VIEW.height_points);
    let editor = ScreenEditor::Animation { kind: AnimationEditorKind::Graph };
    let mut part = part_region_for(&editor, &GRAPH_VIEW, 1);
    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &GRAPH_VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("the graph editor has no retained part tree")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Window, RegionType::Channels, RegionType::Header]);
    assert!(tree.background.is_some());
    assert!(tree.canvas.is_none());

    let mut retained_ids = Vec::new();

    for section in &tree.drawn {
        let mut widget = tree.tree.node(section.node).map_err(|_| "section tree node missing")?.first_child;

        while widget != NO_NODE_INDEX {
            let node = &tree.tree.nodes[widget as usize];

            for mark in tree.tree.instances_of(widget) {
                if let WidgetMark::Hit(target) = mark {
                    retained_ids.push(target.control_id.as_str());
                    assert!(
                        tree.tree
                            .readers_of_key
                            .values()
                            .any(|readers| readers.iter().any(|reader| reader.node.index == widget))
                    );
                }
            }

            widget = node.next_sibling;
        }
    }

    assert!(!retained_ids.is_empty());

    let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

    retained_ids.sort_unstable();
    target_ids.sort_unstable();

    assert_eq!(retained_ids, target_ids);

    assert!(part.toggle_sidebar());
    draws.clear();
    part.append_translated_items(&mut draws, &GRAPH_VIEW, content, &mut atlas);

    let tree = part.part_tree().ok_or("the graph editor has no retained part tree")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Window, RegionType::Channels, RegionType::Header, RegionType::Ui]);

    Ok(())
}

#[test]
fn a_key_change_in_graph_editor_repaints_only_its_readers() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let mut screen = InterfaceScreen::new(GRAPH_VIEW.width_points, GRAPH_VIEW.height_points, 2.0);
    let graph = ScreenEditor::Animation { kind: AnimationEditorKind::Graph };

    screen.show("layout", Some(ScreenAreaTree::Area { id: GRAPH_AREA, editor: graph }));
    screen.painted_groups(&mut atlas);
    screen.note_painted();

    let area = screen.shown_area(GRAPH_AREA).ok_or("the graph editor area is shown")?;

    assert!(area.widget_tree().is_grafted(), "the graph editor's own tree is grafted");

    let window = screen.window_tree();
    let total_widgets = area.widget_tree().widgets().len();

    for changed in [PROJECT_MODE, MODE_READS[0]] {
        let reached: BTreeSet<(u32, u32)> = window
            .widgets_reading(FieldKey::whole(changed))
            .into_iter()
            .map(|node| (node.index, node.generation))
            .collect();

        assert!(!reached.is_empty(), "{changed:?} reaches no widget");
        assert!(reached.len() < total_widgets, "{changed:?} reaches every widget");
        assert_eq!(reached, readers_by_their_reads(&screen, changed), "{changed:?} reaches non-readers");
    }

    Ok(())
}

#[test]
fn nla_editor_supplies_ordered_retained_sections_and_repaints_only_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, NLA_VIEW.width_points, NLA_VIEW.height_points);
    let mut part =
        part_region_for(&ScreenEditor::Animation { kind: AnimationEditorKind::NonlinearAnimation }, &NLA_VIEW, 1);

    {
        let region = typed_part_mut::<AnimationEditorsRegion>(part.as_mut()).ok_or("nla editor part missing")?;
        region.adopt(nla_snapshot());
    }

    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &NLA_VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("the nla editor has no retained part tree")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Window, RegionType::Channels, RegionType::Header]);
    assert!(tree.background.is_some());
    assert!(tree.canvas.is_none());

    let mut retained_ids = Vec::new();
    let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

    for section in &tree.drawn {
        let node = tree.tree.node(section.node).map_err(|_| "section node missing")?;
        let mut widget = node.first_child;

        while widget != NO_NODE_INDEX {
            for mark in tree.tree.instances_of(widget) {
                if let WidgetMark::Hit(target) = mark {
                    retained_ids.push(target.control_id.as_str());
                    assert!(
                        tree.tree
                            .readers_of_key
                            .values()
                            .any(|readers| readers.iter().any(|reader| reader.node.index == widget))
                    );
                }
            }

            widget = tree.tree.nodes[widget as usize].next_sibling;
        }
    }

    retained_ids.sort_unstable();
    target_ids.sort_unstable();
    assert!(!retained_ids.is_empty());
    assert_eq!(retained_ids, target_ids);

    assert!(part.toggle_sidebar());
    draws.clear();
    part.append_translated_items(&mut draws, &NLA_VIEW, content, &mut atlas);

    let tree = part.part_tree().ok_or("the nla editor has no retained part tree after sidebar")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Window, RegionType::Channels, RegionType::Header, RegionType::Ui]);

    let window_widgets = widgets_under(tree.tree, tree.drawn[0].node);
    let channel_widgets = widgets_under(tree.tree, tree.drawn[1].node);
    let header_widgets = widgets_under(tree.tree, tree.drawn[2].node);
    let region = typed_part_mut::<AnimationEditorsRegion>(part.as_mut()).ok_or("nla editor part missing")?;

    let active_object_readers: BTreeSet<u32> =
        region.part_tree().widgets_reading(FieldKey::whole(ACTIVE_OBJECT)).into_iter().map(|node| node.index).collect();

    assert!(!active_object_readers.is_empty());
    assert!(active_object_readers.iter().any(|id| window_widgets.contains(id) || channel_widgets.contains(id)));

    let mode_readers: BTreeSet<u32> =
        region.part_tree().widgets_reading(FieldKey::whole(MODE_READS[0])).into_iter().map(|node| node.index).collect();

    assert!(!mode_readers.is_empty());
    assert!(mode_readers.iter().any(|id| header_widgets.contains(id)));
    assert!(mode_readers.iter().all(|id| !window_widgets.contains(id) && !channel_widgets.contains(id)));

    Ok(())
}
