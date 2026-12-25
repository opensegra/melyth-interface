use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::outliner::outliner_snapshot::{OutlinerRowKind, OutlinerSnapshot, ShownOutlinerRow};
use melyth_interface::screen::part_region::PartRegion;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};
use melyth_interface::tree::read_keys::ACTIVE_OBJECT;

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 500.0, height_points: 300.0, scroll_y_points: 0.0 };

fn sample_row(id: &str, name: &str, key: DataKey) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: id.to_owned(),
        name: name.to_owned(),
        icon: "OBJECT_DATA".to_owned(),
        depth: 0,
        kind: OutlinerRowKind::Object,
        reads: vec![key],
        ..Default::default()
    }
}

#[test]
fn outliner_supplies_ordered_retained_sections_with_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::Outliner { display: "view_layer".to_owned() }, &VIEW, 1);
    let mut draws = Vec::new();
    let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
    let tree = part.part_tree().ok_or("the outliner has no retained part tree")?;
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
fn outliner_key_change_repaints_only_its_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let key_a = DataKey::of(100, DataField::Active);
    let key_b = DataKey::of(101, DataField::Active);
    let mut region = OutlinerRegion::new();

    region.adopt(OutlinerSnapshot {
        rows: vec![sample_row("obj_a", "Cube", key_a), sample_row("obj_b", "Camera", key_b)].into(),
        ..Default::default()
    });
    region.laid_out(&VIEW, &mut atlas);

    let readers_a = region.part_tree().widgets_reading(FieldKey::whole(key_a));
    let readers_b = region.part_tree().widgets_reading(FieldKey::whole(key_b));
    let header_readers = region.part_tree().widgets_reading(FieldKey::whole(ACTIVE_OBJECT));

    assert!(!readers_a.is_empty());
    assert!(!readers_b.is_empty());
    assert!(!header_readers.is_empty());

    let control_ids = |nodes: &[InterfaceNodeId]| -> Vec<String> {
        nodes
            .iter()
            .flat_map(|node| region.part_tree().tree().instances_of(node.index))
            .filter_map(|mark| match mark {
                WidgetMark::Hit(target) => Some(target.control_id.clone()),
                _ => None,
            })
            .collect()
    };

    let ids_a = control_ids(&readers_a);
    let ids_b = control_ids(&readers_b);
    let ids_header = control_ids(&header_readers);

    assert!(ids_a.iter().all(|id| id.contains("obj_a")));
    assert!(ids_b.iter().all(|id| id.contains("obj_b")));
    assert!(ids_header.iter().all(|id| !id.contains("obj_a") && !id.contains("obj_b")));

    region.forget_drawing();
    region.laid_out(&VIEW, &mut atlas);

    let view = PartRegion::part_tree(&region).ok_or("the outliner lost its retained part tree after forget_drawing")?;
    let regions: Vec<_> = view.drawn.iter().map(|section| section.region).collect();

    assert_eq!(regions, [RegionType::Window, RegionType::Header]);
    assert_eq!(region.part_tree().widgets_reading(FieldKey::whole(key_a)), readers_a);

    Ok(())
}

#[test]
fn outliner_changed_key_patches_only_the_widgets_reading_it() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let key_a = DataKey::of(100, DataField::Active);
    let key_b = DataKey::of(101, DataField::Active);
    let mut region = OutlinerRegion::new();

    region.adopt(OutlinerSnapshot {
        rows: vec![sample_row("obj_a", "Cube", key_a), sample_row("obj_b", "Camera", key_b)].into(),
        ..Default::default()
    });
    region.laid_out(&VIEW, &mut atlas);

    let marks_of = |region: &OutlinerRegion, key: DataKey| -> Vec<Vec<WidgetMark>> {
        region
            .part_tree()
            .widgets_reading(FieldKey::whole(key))
            .iter()
            .map(|node| region.part_tree().tree().instances_of(node.index).to_vec())
            .collect()
    };
    let readers_b_before = marks_of(&region, key_b);
    let readers_a_before = marks_of(&region, key_a);
    let builds_before = region.part_tree().section_builds();

    region.note_changed_keys(&[FieldKey::whole(key_a)]);
    region.adopt(OutlinerSnapshot {
        rows: vec![sample_row("obj_a", "Cube renamed", key_a), sample_row("obj_b", "Camera", key_b)].into(),
        ..Default::default()
    });
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(region.part_tree().section_builds(), builds_before);
    assert_ne!(marks_of(&region, key_a), readers_a_before);
    assert_eq!(marks_of(&region, key_b), readers_b_before);

    Ok(())
}
