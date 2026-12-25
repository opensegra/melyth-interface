use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface::tree::node_id::NO_NODE_INDEX;

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 500.0, height_points: 300.0, scroll_y_points: 0.0 };
const EDITORS: [ScreenEditor; 3] = [ScreenEditor::Text, ScreenEditor::Console, ScreenEditor::Info];

#[test]
fn text_editors_supply_ordered_retained_sections_with_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);

    for editor in EDITORS {
        let mut part = part_region_for(&editor, &VIEW, 1);
        let mut draws = Vec::new();
        let targets = part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);
        let tree = part.part_tree().ok_or("the editor has no retained part tree")?;
        let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

        assert_eq!(regions, [RegionType::Window, RegionType::Header], "{editor:?}");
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

        assert!(!retained_ids.is_empty(), "{editor:?}");

        let mut target_ids: Vec<_> = targets.iter().map(|target| target.control_id.as_str()).collect();

        retained_ids.sort_unstable();
        target_ids.sort_unstable();

        assert_eq!(retained_ids, target_ids, "{editor:?}");
    }

    Ok(())
}
