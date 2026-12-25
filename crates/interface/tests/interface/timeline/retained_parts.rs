use melyth_application::engine_connection::connect_application_engine;
use std::collections::BTreeSet;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_application::action_composition::apply_action;
use melyth_actions::actions_animation::AnimationAction;
use melyth_document_tools::history::execute::Source;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};
use melyth_interface::timeline::melyth_timeline_snapshot::timeline_snapshot_patch;
use melyth_interface::timeline::timeline_region::TimelineRegion;
use melyth_interface::timeline::timeline_snapshot::{MarkedKey, TimelineSnapshot};
use melyth_interface::tree::node_id::NO_NODE_INDEX;
use melyth_interface::tree::read_keys::{JOBS, SCENE_FRAME, SCENE_TIMING};
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

const VIEW: RegionView = RegionView { width_points: 600.0, height_points: 200.0, scroll_y_points: 0.0 };
const TIMELINE_AREA: i64 = 1;
const INFO_AREA: i64 = 2;
const SPLIT: i64 = 3;

#[test]
fn timeline_supplies_ordered_retained_sections_with_readers() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::Timeline, &VIEW, 1);
    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("the timeline has no retained part tree")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Window, RegionType::Header]);
    assert!(tree.background.is_some());
    assert!(tree.canvas.is_none());

    let header = tree.drawn.last().ok_or("header section missing")?;
    let mut widget = tree.tree.node(header.node).map_err(|_| "header tree node missing")?.first_child;
    let mut retained_ids = Vec::new();
    let header_keys = part.reads_of(RegionType::Header);

    while widget != NO_NODE_INDEX {
        let node = &tree.tree.nodes[widget as usize];

        for mark in tree.tree.instances_of(widget) {
            if let WidgetMark::Hit(target) = mark {
                retained_ids.push(target.control_id.as_str());
                assert!(header_keys.iter().any(|key| {
                    tree.tree
                        .readers_of_key
                        .get(key)
                        .is_some_and(|readers| readers.iter().any(|reader| reader.node.index == widget))
                }));
            }
        }

        widget = node.next_sibling;
    }

    assert!(!retained_ids.is_empty());

    let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

    retained_ids.sort_unstable();
    target_ids.sort_unstable();

    assert_eq!(retained_ids, target_ids);

    Ok(())
}

#[test]
fn a_key_change_repaints_only_its_readers() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let mut screen = InterfaceScreen::new(1200.0, 600.0, 2.0);
    let layout = ScreenAreaTree::Split {
        id: SPLIT,
        direction: SplitDirection::SideBySide,
        fraction: 0.5,
        first: Box::new(ScreenAreaTree::Area { id: TIMELINE_AREA, editor: ScreenEditor::Timeline }),
        second: Box::new(ScreenAreaTree::Area { id: INFO_AREA, editor: ScreenEditor::Info }),
    };

    screen.show("layout", Some(layout));
    screen.painted_groups(&mut atlas);
    screen.note_painted();

    let timeline = screen.shown_area(TIMELINE_AREA).ok_or("timeline area missing")?;
    let info = screen.shown_area(INFO_AREA).ok_or("info area missing")?;

    assert!(timeline.widget_tree().is_grafted());
    assert!(info.widget_tree().is_grafted());

    let timeline_nodes: BTreeSet<(u32, u32)> =
        timeline.widget_tree().widgets().iter().map(|widget| (widget.node().index, widget.node().generation)).collect();
    let info_nodes: BTreeSet<(u32, u32)> =
        info.widget_tree().widgets().iter().map(|widget| (widget.node().index, widget.node().generation)).collect();

    let window = screen.window_tree();
    let frame_readers: BTreeSet<(u32, u32)> = window
        .widgets_reading(FieldKey::whole(SCENE_FRAME))
        .into_iter()
        .map(|node| (node.index, node.generation))
        .collect();
    let job_readers: BTreeSet<(u32, u32)> =
        window.widgets_reading(FieldKey::whole(JOBS)).into_iter().map(|node| (node.index, node.generation)).collect();

    assert!(!frame_readers.is_empty());
    assert!(frame_readers.is_subset(&timeline_nodes));
    assert!(frame_readers.is_disjoint(&info_nodes));
    assert!(frame_readers.len() < timeline_nodes.len());

    assert!(!job_readers.is_empty());
    assert!(job_readers.is_subset(&info_nodes));
    assert!(job_readers.is_disjoint(&timeline_nodes));

    Ok(())
}

fn marks_reading(region: &TimelineRegion, key: FieldKey) -> Vec<Vec<WidgetMark>> {
    region
        .part_tree()
        .widgets_reading(key)
        .iter()
        .map(|node| region.part_tree().tree().instances_of(node.index).to_vec())
        .collect()
}

#[test]
fn timeline_changed_frame_patches_readers_in_place_like_a_fresh_build() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let view = RegionView { width_points: 1200.0, height_points: 160.0, scroll_y_points: 0.0 };
    let before = TimelineSnapshot { current_frame: 1.0, ..TimelineSnapshot::default() };
    let after = TimelineSnapshot { current_frame: 30.0, ..TimelineSnapshot::default() };
    let frame = FieldKey::whole(SCENE_FRAME);
    let mut patched = TimelineRegion::new();

    patched.adopt(before);
    patched.laid_out(&view, &mut atlas);

    let builds_before = patched.part_tree().section_builds();
    let readers_before = marks_reading(&patched, frame);

    assert!(!readers_before.is_empty());

    patched.note_changed_keys(&[frame]);
    patched.adopt(after.clone());
    patched.laid_out(&view, &mut atlas);

    let mut fresh = TimelineRegion::new();

    fresh.adopt(after);
    fresh.laid_out(&view, &mut atlas);

    assert_eq!(patched.part_tree().section_builds(), builds_before);
    assert_ne!(marks_reading(&patched, frame), readers_before);
    assert_eq!(marks_reading(&patched, frame), marks_reading(&fresh, frame));

    Ok(())
}

#[test]
fn a_frame_change_patches_the_playhead_and_keeps_the_keys_it_did_not_change() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::Animation(AnimationAction::ChangeFrame { frame: 7.0 }),
    )
    .unwrap_or_else(|error| panic!("{error}"));

    let published = engine.published_snapshot();
    let kept_keys = vec![MarkedKey { frame: 3.0, selected: true }];
    let previous = TimelineSnapshot { key_frames: kept_keys.clone(), ..TimelineSnapshot::default() };
    let patched = timeline_snapshot_patch(&*published, &previous, &[FieldKey::whole(SCENE_FRAME)])
        .unwrap_or_else(|| panic!("a frame change is patched"));

    assert_eq!(patched.current_frame, 7.0);
    assert_eq!(patched.key_frames, kept_keys, "the keys are not walked again");
    assert!(
        timeline_snapshot_patch(&*published, &previous, &[FieldKey::whole(SCENE_FRAME), FieldKey::whole(SCENE_TIMING)])
            .is_none(),
        "a timing change rebuilds the snapshot"
    );
    assert!(timeline_snapshot_patch(&*published, &previous, &[]).is_none(), "a first read rebuilds the snapshot");
}
