use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, TextRun, TextStyle};
use melyth_interface_draw::point_rect::RegionPoint;

const OUTLINE_OFFSETS: [(f32, f32); 8] =
    [(-1.0, -1.0), (0.0, -1.0), (1.0, -1.0), (-1.0, 0.0), (1.0, 0.0), (-1.0, 1.0), (0.0, 1.0), (1.0, 1.0)];

pub fn push_outlined_text(
    draw: &mut DrawList,
    text: &str,
    origin: RegionPoint,
    size_points: f32,
    colour: Rgba,
    outline: Rgba,
) {
    for (sideways, down) in OUTLINE_OFFSETS {
        draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: origin.x + sideways, y: origin.y + down },
            text: text.to_owned(),
            size_points,
            colour: outline,
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    draw.push(DrawItem::Text(TextRun {
        baseline_origin: origin,
        text: text.to_owned(),
        size_points,
        colour,
        clip: None,
        style: TextStyle::Plain,
    }));
}
