use std::collections::BTreeSet;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::node_id::NO_NODE_INDEX;
use melyth_interface::tree::read_keys::{SCENE_FRAME, reads_reaching};

const VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };
const EDITORS: [ScreenEditor; 2] = [ScreenEditor::Image { uv: false }, ScreenEditor::Image { uv: true }];
const IMAGE_AREA: i64 = 1;

#[test]
fn image_editors_supply_ordered_retained_sections_with_canvas_and_readers() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);

    for editor in EDITORS {
        let mut part = part_region_for(&editor, &VIEW, 1);
        let mut draws = Vec::new();
        let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
        let tree = part.part_tree().ok_or("the image editor has no retained part tree")?;
        let canvas = tree.canvas.ok_or("the retained image canvas is missing")?;
        let canvas_node = tree.tree.node(canvas).map_err(|_| "the retained image canvas is stale")?;
        let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

        assert_eq!(canvas_node.kind, InterfaceNodeKind::ViewportLayer);
        assert!(tree.background.is_none());

        let expected_before = match editor {
            ScreenEditor::Image { uv: false } => vec![RegionType::Window, RegionType::Tools, RegionType::Header],
            _ => vec![RegionType::Window, RegionType::Header],
        };

        assert_eq!(regions, expected_before, "{editor:?}");

        let mut retained_ids = Vec::new();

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
                                .any(|readers| readers.iter().any(|reader| reader.node.index == widget))
                        );
                    }
                }

                widget = tree.tree.nodes[widget as usize].next_sibling;
            }
        }

        let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

        retained_ids.sort_unstable();
        target_ids.sort_unstable();

        assert!(!retained_ids.is_empty(), "{editor:?}");
        assert_eq!(retained_ids, target_ids, "{editor:?}");

        assert!(part.toggle_sidebar());
        draws.clear();
        part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);

        let tree = part.part_tree().ok_or("the image editor has no retained part tree after sidebar toggle")?;
        let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

        let expected_after = match editor {
            ScreenEditor::Image { uv: false } => {
                vec![RegionType::Window, RegionType::Tools, RegionType::Ui, RegionType::Header]
            }
            _ => vec![RegionType::Window, RegionType::Ui, RegionType::Header],
        };

        assert_eq!(tree.canvas, Some(canvas));
        assert_eq!(regions, expected_after, "{editor:?}");
    }

    Ok(())
}

#[test]
fn image_editor_key_change_repaints_only_its_readers() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0)?;
    let mut screen = InterfaceScreen::new(VIEW.width_points, VIEW.height_points, 2.0);
    let layout = ScreenAreaTree::Area { id: IMAGE_AREA, editor: ScreenEditor::Image { uv: false } };

    screen.show("layout", Some(layout));
    screen.painted_groups(&mut atlas);
    screen.note_painted();
    assert!(screen.toggle_area_region(IMAGE_AREA, RegionType::Ui));
    screen.painted_groups(&mut atlas);
    screen.note_painted();

    let area = screen.shown_area(IMAGE_AREA).ok_or("the image area is missing")?;

    assert!(area.widget_tree().is_grafted(), "the image editor part tree is grafted");
    assert!(!area.widget_tree().widgets().is_empty());

    let reaching = reads_reaching(SCENE_FRAME);
    let expected: BTreeSet<(u32, u32)> = area
        .widget_tree()
        .widgets()
        .iter()
        .filter(|widget| widget.reads.iter().any(|read| reaching.contains(read)))
        .map(|widget| (widget.node().index, widget.node().generation))
        .collect();
    let reached: BTreeSet<(u32, u32)> = screen
        .window_tree()
        .widgets_reading(FieldKey::whole(SCENE_FRAME))
        .into_iter()
        .map(|node| (node.index, node.generation))
        .collect();

    assert!(!reached.is_empty(), "SCENE_FRAME must reach at least one canvas or sidebar widget");
    assert!(
        reached.len() < area.widget_tree().widgets().len(),
        "SCENE_FRAME must not repaint header or tool-column widgets"
    );
    assert_eq!(reached, expected);

    Ok(())
}
