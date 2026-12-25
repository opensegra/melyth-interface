use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::WidgetStates;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::leaf_paint_context::LeafPaintContext;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::part_region::{typed_part, typed_part_mut};
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface::top_bar::top_bar_region::TopBarRegion;
use melyth_interface::top_bar::top_bar_snapshot::TopBarSnapshot;
use melyth_interface::tree::node_id::NO_NODE_INDEX;
use melyth_interface::tree::read_keys::{ACTIVE_WORKSPACE, JOBS, any_owner};

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1400.0, height_points: 26.0, scroll_y_points: 0.0 };

fn scene_snapshot() -> TopBarSnapshot {
    TopBarSnapshot {
        scenes: vec!["Scene".to_owned()],
        active_scene: "Scene".to_owned(),
        view_layers: vec!["ViewLayer".to_owned()],
        active_view_layer: "ViewLayer".to_owned(),
        ..TopBarSnapshot::default()
    }
}

#[test]
fn top_bar_supplies_a_retained_header_section_and_repaints_only_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::TopBar, &VIEW, 1);

    typed_part_mut::<TopBarRegion>(part.as_mut()).ok_or("top bar region missing")?.adopt(scene_snapshot());

    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("the top bar has no retained part tree")?;
    let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Header]);
    assert!(tree.background.is_some());
    assert!(tree.canvas.is_none());

    let section = tree.drawn.first().ok_or("header section missing")?;
    let mut widget = tree.tree.node(section.node).map_err(|_| "window tree node missing")?.first_child;
    let mut widget_controls: Vec<(u32, Vec<&str>)> = Vec::new();

    while widget != NO_NODE_INDEX {
        let controls = tree
            .tree
            .instances_of(widget)
            .iter()
            .filter_map(|mark| match mark {
                WidgetMark::Hit(target) => Some(target.control_id.as_str()),
                _ => None,
            })
            .collect();

        widget_controls.push((widget, controls));
        widget = tree.tree.nodes[widget as usize].next_sibling;
    }

    let mut retained_ids: Vec<&str> =
        widget_controls.iter().flat_map(|(_, controls)| controls.iter().copied()).collect();
    let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

    retained_ids.sort_unstable();
    target_ids.sort_unstable();

    assert!(!retained_ids.is_empty());
    assert_eq!(retained_ids, target_ids);

    let region = typed_part::<TopBarRegion>(part.as_ref()).ok_or("top bar region missing")?;
    let part_tree = region.part_tree();
    let held: Vec<(u32, BTreeSet<DataKey>)> = part_tree
        .held_widget_reads()
        .map(|(node, reads)| (node.index, reads.iter().map(|read| read.key).collect()))
        .collect();
    let control_widgets: BTreeSet<u32> =
        widget_controls.iter().filter(|(_, controls)| !controls.is_empty()).map(|(widget, _)| *widget).collect();
    let region_reads: BTreeSet<DataKey> = region.reads_of(RegionType::Header).into_iter().collect();
    let every_key: BTreeSet<DataKey> = held.iter().flat_map(|(_, reads)| reads.iter().copied()).collect();

    for widget in &control_widgets {
        let reads = held.iter().find(|(node, _)| node == widget).map(|(_, reads)| reads.clone()).unwrap_or_default();

        assert!(!reads.is_empty(), "control widget {widget} reads no key");
        assert_ne!(reads, region_reads, "control widget {widget} falls back to the region's reads");
    }

    let scene_readers: BTreeSet<u32> = part_tree
        .widgets_reading(FieldKey::whole(any_owner(DataField::Scenes)))
        .iter()
        .map(|node| node.index)
        .collect();
    let workspace_readers: BTreeSet<u32> =
        part_tree.widgets_reading(FieldKey::whole(ACTIVE_WORKSPACE)).iter().map(|node| node.index).collect();

    assert!(
        !scene_readers.is_empty() && scene_readers.len() < control_widgets.len(),
        "a scene key reaches a strict subset"
    );
    assert!(scene_readers.is_disjoint(&workspace_readers), "the scene selector and the workspace tabs read apart");
    assert!(every_key.contains(&ACTIVE_WORKSPACE));
    assert!(every_key.contains(&JOBS));

    for key in every_key {
        let reached: BTreeSet<u32> =
            part_tree.widgets_reading(FieldKey::whole(key)).iter().map(|node| node.index).collect();
        let expected: BTreeSet<u32> =
            held.iter().filter(|(_, reads)| reads.contains(&key)).map(|(widget, _)| *widget).collect();

        assert!(!reached.is_empty(), "{key:?} reaches no widget");
        assert_eq!(reached, expected, "{key:?} reaches non-readers or misses readers");

        let mut repainted_tree = (*tree.tree).clone();
        let revisions_before: Vec<_> = repainted_tree.nodes.iter().map(|node| node.revisions.paint).collect();
        let mut repainted: BTreeSet<u32> = BTreeSet::new();
        let mut context = LeafPaintContext {
            values: &HashMap::new(),
            states: &WidgetStates::default(),
            theme: &default_theme(),
            atlas: &mut atlas,
            property_split: false,
            zoom: 1.0,
        };
        let radius =
            repainted_tree.apply_change_set(&[key], |_, node, _| _ = repainted.insert(node.index), &mut context);

        assert_eq!(repainted, reached, "{key:?} repainted other than its readers");
        assert_eq!(radius.widgets_repainted as usize, reached.len());
        assert_eq!(radius.nodes_laid_out, 0);

        for (index, (node, before)) in repainted_tree.nodes.iter().zip(revisions_before).enumerate() {
            let is_reader = reached.contains(&(index as u32));

            assert_eq!(node.revisions.paint, before + u32::from(is_reader), "{key:?} moved node {index}");
        }
    }

    Ok(())
}
