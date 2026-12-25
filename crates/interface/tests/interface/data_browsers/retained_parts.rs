use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::data_browsers::spreadsheet_commands::USE_FILTER_PATH;
use melyth_interface::data_browsers::spreadsheet_region::SpreadsheetRegion;
use melyth_interface::data_browsers::spreadsheet_snapshot::{
    SpreadsheetCell, SpreadsheetCellShown, SpreadsheetColumnShape, SpreadsheetLoadedRows, SpreadsheetObject,
    SpreadsheetSnapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor};
use melyth_interface::screen::window_tree::WindowTree;
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 700.0, height_points: 400.0, scroll_y_points: 0.0 };
const EDITORS: [(ScreenEditor, &[RegionType]); 3] = [
    (ScreenEditor::FileBrowser { assets: false }, &[RegionType::Window, RegionType::Header]),
    (ScreenEditor::FileBrowser { assets: true }, &[RegionType::Window, RegionType::Header]),
    (ScreenEditor::Spreadsheet, &[RegionType::Window, RegionType::Header, RegionType::Footer]),
];

#[test]
fn data_browsers_supply_retained_sections_with_hit_targets_and_reads() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);

    for (editor, expected) in EDITORS {
        let mut part = part_region_for(&editor, &VIEW, 1);
        let mut draws = Vec::new();
        let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
        let tree = part.part_tree().ok_or("the editor has no retained part tree")?;
        let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

        assert_eq!(regions, expected, "{editor:?}");
        assert!(tree.canvas.is_none());

        let mut retained_ids = Vec::new();
        let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

        for section in &tree.drawn {
            let node = tree.tree.node(section.node).map_err(|_| "the region tree section is missing")?;
            let mut widget = node.first_child;

            while widget != NO_NODE_INDEX {
                for mark in tree.tree.instances_of(widget) {
                    if let WidgetMark::Hit(target) = mark {
                        retained_ids.push(target.control_id.as_str());
                        assert!(
                            tree.tree
                                .readers_of_key
                                .values()
                                .any(|readers| { readers.iter().any(|reader| reader.node.index == widget) })
                        );
                    }
                }

                widget = tree.tree.nodes[widget as usize].next_sibling;
            }
        }

        retained_ids.sort_unstable();
        target_ids.sort_unstable();

        assert!(!retained_ids.is_empty(), "{editor:?}");
        assert_eq!(retained_ids, target_ids, "{editor:?}");
    }

    Ok(())
}

#[test]
fn spreadsheet_mesh_change_repaints_only_readers_in_the_window_tree() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let frame = ScreenAreaFrame {
        id: 1,
        editor: ScreenEditor::Spreadsheet,
        rect: PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points),
        meets_window_top: false,
    };
    let mut area = ScreenArea::new(&frame, 2.0, "modeling");
    let mut window = WindowTree::new();
    let mesh = DataKey::of(7, DataField::Mesh);
    let mut snapshot = SpreadsheetSnapshot {
        object: Some(SpreadsheetObject { name: "Cube".to_owned(), icon: "OBJECT_DATA".to_owned() }),
        reads: vec![mesh],
        columns: vec![SpreadsheetColumnShape { name: "Count".to_owned(), width_points: 100.0, components: 1 }],
        total_rows: 1,
        loaded: SpreadsheetLoadedRows {
            first_row: 0,
            row_labels: vec![0],
            cells_by_column: vec![vec![SpreadsheetCell {
                shown: SpreadsheetCellShown::Numbers(vec!["1".to_owned()]),
                tooltip: Some("Count".to_owned()),
            }]],
        },
        ..SpreadsheetSnapshot::default()
    };

    area.typed_region_mut::<SpreadsheetRegion>().ok_or("spreadsheet region missing")?.adopt(snapshot.clone());
    area.append_items(&mut window, &mut Vec::new(), &mut atlas);

    let area_node = window.area_node(frame.id).ok_or("spreadsheet is missing from the window tree")?;
    let readers = window.widgets_reading(FieldKey::whole(mesh));
    let tree = window.tree();
    let mut before = Vec::new();

    for (index, node) in tree.nodes.iter().enumerate() {
        let id = InterfaceNodeId { index: index as u32, generation: node.generation };

        if node.kind == InterfaceNodeKind::Widget && tree.node(id).is_ok() {
            before.push((id, node.revisions.paint));
        }
    }

    let filter = before
        .iter()
        .map(|(id, _)| *id)
        .find(|id| {
            tree.instances_of(id.index)
                .iter()
                .any(|mark| matches!(mark, WidgetMark::Hit(target) if target.control_id == USE_FILTER_PATH))
        })
        .ok_or("filter control is missing from the window tree")?;

    assert!(!readers.contains(&filter), "the filter toggle does not read mesh values");
    assert!(!readers.is_empty());
    assert!(before.len() > readers.len());

    snapshot.loaded.cells_by_column[0][0].shown = SpreadsheetCellShown::Numbers(vec!["2".to_owned()]);
    area.typed_region_mut::<SpreadsheetRegion>().ok_or("spreadsheet region missing")?.adopt(snapshot);
    area.append_items(&mut window, &mut Vec::new(), &mut atlas);

    assert_eq!(window.area_node(frame.id), Some(area_node));

    let mut repainted = 0;

    for (id, previous) in before {
        let node = window.tree().node(id).map_err(|_| "spreadsheet widget was replaced")?;

        if node.revisions.paint != previous {
            assert!(readers.contains(&id), "repainted a widget that does not read the mesh");
            repainted += 1;
        }
    }

    assert!(repainted > 0, "the changed cell was not repainted");

    Ok(())
}
