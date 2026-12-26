use std::f32::consts::SQRT_2;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_snapshot::{
    CORNER_PINNED, CORNER_VERTEX_SELECTED, ImageEditorSnapshot, UvMeshShown, UvSelectModeShown, UvToolsShown,
};
use melyth_interface::image_editor_drawing::image_editor_colours::{
    BLACK, UV_EDGE_WIDTH, UV_FACE_DOT_SIZE, UV_PIN, UV_VERTEX_SIZE, uv_face_active_colour, uv_face_dot_selected_colour,
    uv_vertex_colour, uv_vertex_selected_colour, uv_wire_colour,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::draw_list::DrawItem;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const PIXELS_PER_POINT: f32 = 2.0;
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn two_quads(select_mode: UvSelectModeShown) -> ImageEditorSnapshot {
    let mesh = UvMeshShown {
        object: "Pair".to_owned(),
        corner_counts: vec![4, 4],
        uvs: vec![[0.0, 0.0], [0.5, 0.0], [0.5, 1.0], [0.0, 1.0], [0.5, 0.0], [1.0, 0.0], [1.0, 1.0], [0.5, 1.0]],
        corner_flags: vec![CORNER_VERTEX_SELECTED | CORNER_PINNED, 0, 0, 0, 0, 0, 0, 0],
        face_selected: vec![true, false],
        active_face: Some(1),
        ..UvMeshShown::default()
    };

    ImageEditorSnapshot {
        is_uv_editor: true,
        in_edit_mode: true,
        uv_tools: UvToolsShown { sync_select: false, select_mode, ..UvToolsShown::default() },
        uv_meshes: vec![mesh],
        ..ImageEditorSnapshot::default()
    }
}

fn drawn_items(select_mode: UvSelectModeShown) -> Result<Vec<DrawItem>, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?;
    let mut region = ImageEditorRegion::new(true);

    region.respond(&RegionEvent::Resized {
        width_points: REGION_VIEW.width_points,
        height_points: REGION_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(two_quads(select_mode));

    Ok(region.laid_out(&REGION_VIEW, &mut atlas).draw.items.clone())
}

fn box_sides(items: &[DrawItem], fill: Rgba) -> Vec<f32> {
    items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shown) if shown.fill_top == fill && shown.rect.width == shown.rect.height => {
                Some(shown.rect.width)
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_active_face_is_filled_with_the_active_colour() -> TestOutcome {
    let items = drawn_items(UvSelectModeShown::Vertex)?;
    let active = uv_face_active_colour();
    let filled = items
        .iter()
        .filter(|drawn| {
            matches!(drawn, DrawItem::Polygon(face) if (face.colour.red, face.colour.green, face.colour.blue)
                == (active.red, active.green, active.blue))
        })
        .count();

    assert_eq!(filled, 1);

    Ok(())
}

#[test]
fn face_mode_draws_a_dot_of_the_theme_size_on_every_face() -> TestOutcome {
    let in_face_mode = drawn_items(UvSelectModeShown::Face)?;
    let in_vertex_mode = drawn_items(UvSelectModeShown::Vertex)?;
    let size = UV_FACE_DOT_SIZE.drawn();
    let selected = box_sides(&in_face_mode, uv_face_dot_selected_colour());

    assert_eq!(selected, [size]);
    assert!(box_sides(&in_face_mode, BLACK).contains(&size), "the unselected face has a dot too");
    assert!(box_sides(&in_vertex_mode, uv_face_dot_selected_colour()).is_empty());

    Ok(())
}

#[test]
fn vertices_and_edges_follow_the_theme_sizes() -> TestOutcome {
    let items = drawn_items(UvSelectModeShown::Vertex)?;
    let sprite = (UV_VERTEX_SIZE.drawn() + 1.5) * SQRT_2;
    let close = |side: &f32, wanted: f32| (side - wanted).abs() < 0.01;
    let wire = uv_wire_colour();
    let wire_widths: Vec<f32> = items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Line(line) if (line.colour.red, line.colour.green) == (wire.red, wire.green) => {
                Some(line.width_points)
            }
            _ => None,
        })
        .collect();

    assert!(box_sides(&items, uv_vertex_colour()).iter().any(|side| close(side, sprite - 2.5)));
    assert!(box_sides(&items, UV_PIN).iter().any(|side| close(side, sprite - 1.0)));
    assert!(box_sides(&items, uv_vertex_selected_colour()).iter().any(|side| close(side, sprite - 2.5)));
    assert!(wire_widths.iter().any(|width| *width == UV_EDGE_WIDTH.drawn().max(1.0)), "{wire_widths:?}");

    Ok(())
}
