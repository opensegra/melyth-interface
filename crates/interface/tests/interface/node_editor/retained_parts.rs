use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::node_editor::node_editor_snapshot::NodeEditorKind;
use melyth_interface::screen::part_region::typed_part;
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::part_regions::node_editor_part::AnimatedNodeEditor;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface::tree::interface_node::InterfaceNodeKind;

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 800.0, height_points: 600.0, scroll_y_points: 0.0 };
const MODES: [NodeEditorKind; 4] =
    [NodeEditorKind::Shader, NodeEditorKind::GeometryNodes, NodeEditorKind::Compositor, NodeEditorKind::TextureNodes];

#[test]
fn node_modes_retain_the_canvas_header_and_visible_sidebar() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);

    for kind in MODES {
        let mut part = part_region_for(&ScreenEditor::Nodes { kind }, &VIEW, 1);
        let editor = typed_part::<AnimatedNodeEditor>(part.as_ref()).ok_or("node editor part missing")?;

        assert_eq!(editor.region.snapshot().kind, kind);

        let mut draws = Vec::new();

        part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);

        let tree = part.part_tree().ok_or("the retained node editor tree is missing")?;
        let canvas = tree.canvas.ok_or("the retained node canvas is missing")?;
        let canvas_node = tree.tree.node(canvas).map_err(|_| "the retained node canvas is stale")?;
        let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

        assert_eq!(canvas_node.kind, InterfaceNodeKind::ViewportLayer);
        assert_eq!(regions, [RegionType::Window, RegionType::Header], "{kind:?}");
        assert!(part.toggle_sidebar());
        draws.clear();
        part.append_translated_items(&mut draws, &VIEW, content, &mut atlas);

        let tree = part.part_tree().ok_or("the retained node editor tree is missing")?;
        let regions: Vec<_> = tree.drawn.iter().map(|section| section.region).collect();

        assert_eq!(tree.canvas, Some(canvas));
        assert_eq!(regions, [RegionType::Window, RegionType::Header, RegionType::Ui], "{kind:?}");
    }

    Ok(())
}
