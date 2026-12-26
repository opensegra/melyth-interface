use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::tool_column::TOOL_COLUMN_WIDTH_POINTS;
use crate::image_editor_drawing::image_editor_colours::{canvas_text, canvas_text_highlighted};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;

const TEXT_SHADOW: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.8);
const SHADOW_OFFSETS: [(f32, f32); 4] = [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)];
const INFO_LEFT_UNITS: f32 = 0.5;
const INFO_TOP_UNITS: f32 = 0.1;
const INFO_COLUMN_GAP_UNITS: f32 = 0.5;
const INFO_LINE_SHARE: f32 = 1.6;
const RENDER_SIZE_LABEL: &str = "Render Size";
const IMAGE_SIZE_LABEL: &str = "Image Size";

pub fn render_region_rect(picture: PointRect, image_size: [f64; 2], render_size: [u32; 2]) -> PointRect {
    let width = (f64::from(picture.width) * f64::from(render_size[0]) / image_size[0].max(1.0)) as f32;
    let height = (f64::from(picture.height) * f64::from(render_size[1]) / image_size[1].max(1.0)) as f32;

    PointRect::new(
        picture.x + 0.5 * (picture.width - width),
        picture.y + 0.5 * (picture.height - height),
        width,
        height,
    )
}

pub fn areas_outside(canvas: PointRect, frame: PointRect) -> [PointRect; 4] {
    let left = frame.x.clamp(canvas.x, canvas.max_x());
    let right = frame.max_x().clamp(canvas.x, canvas.max_x());
    let top = frame.y.clamp(canvas.y, canvas.max_y());
    let bottom = frame.max_y().clamp(canvas.y, canvas.max_y());

    [
        PointRect::new(canvas.x, canvas.y, canvas.width, top - canvas.y),
        PointRect::new(canvas.x, bottom, canvas.width, canvas.max_y() - bottom),
        PointRect::new(canvas.x, top, left - canvas.x, bottom - top),
        PointRect::new(right, top, canvas.max_x() - right, bottom - top),
    ]
}

pub fn paint_render_region(
    painter: &mut ImageEditorPainter<'_>,
    view: &ImageViewTransform,
    render_size: [u32; 2],
    passepartout_alpha: f32,
) {
    let image_size = [view.image_width_pixels, view.image_height_pixels];
    let frame = render_region_rect(view.image_rect(), image_size, render_size);
    let wire = canvas_text();

    if passepartout_alpha > 0.0 {
        for area in areas_outside(view.canvas, frame) {
            painter.push_flat_box(area, Rgba::new(0.0, 0.0, 0.0, passepartout_alpha));
        }
    }

    let corners = [
        RegionPoint { x: frame.x, y: frame.y },
        RegionPoint { x: frame.max_x(), y: frame.y },
        RegionPoint { x: frame.max_x(), y: frame.max_y() },
        RegionPoint { x: frame.x, y: frame.max_y() },
    ];

    for index in 0..corners.len() {
        let (from, to) = (corners[index], corners[(index + 1) % corners.len()]);

        painter.draw.push(DrawItem::Line(LineSegment { from, to, width_points: 1.0, colour: wire }));
    }
}

fn push_shadowed_text(painter: &mut ImageEditorPainter<'_>, text: &str, origin: RegionPoint) {
    for (x, y) in SHADOW_OFFSETS {
        painter.push_text_at(text.to_owned(), RegionPoint { x: origin.x + x, y: origin.y + y }, TEXT_SHADOW);
    }

    painter.push_text_at(text.to_owned(), origin, canvas_text_highlighted());
}

pub fn paint_text_info(
    painter: &mut ImageEditorPainter<'_>,
    view: &ImageViewTransform,
    render_size: [u32; 2],
    shows_toolbar: bool,
) {
    let canvas = view.canvas;
    let unit = painter.unit();
    let line_height = painter.theme.text_size_points * reference_scale_roots().ui_scale_factor * INFO_LINE_SHARE;
    let toolbar = if shows_toolbar { TOOL_COLUMN_WIDTH_POINTS } else { 0.0 };
    let left = canvas.x + toolbar + INFO_LEFT_UNITS * unit;
    let top = canvas.y + INFO_TOP_UNITS * unit;
    let widest = painter.measure(RENDER_SIZE_LABEL).max(painter.measure(IMAGE_SIZE_LABEL));
    let sizes_left = left + widest + INFO_COLUMN_GAP_UNITS * unit;
    let image_size = [view.image_width_pixels as u32, view.image_height_pixels as u32];

    for (index, (label, size)) in
        [(RENDER_SIZE_LABEL, render_size), (IMAGE_SIZE_LABEL, image_size)].into_iter().enumerate()
    {
        let y = top + line_height * (index + 1) as f32;

        push_shadowed_text(painter, label, RegionPoint { x: left, y });
        push_shadowed_text(painter, &format!("{} x {}", size[0], size[1]), RegionPoint { x: sizes_left, y });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_render_region_is_centred_on_the_picture_at_its_zoom() {
        let frame = render_region_rect(PointRect::new(100.0, 50.0, 200.0, 100.0), [400.0, 200.0], [200, 100]);

        assert_eq!((frame.x, frame.y, frame.width, frame.height), (150.0, 75.0, 100.0, 50.0));
    }

    #[test]
    fn the_areas_outside_cover_the_canvas_except_the_frame() {
        let canvas = PointRect::new(0.0, 0.0, 100.0, 80.0);
        let covered = |frame: PointRect| -> f32 {
            areas_outside(canvas, frame).iter().map(|area| area.width.max(0.0) * area.height.max(0.0)).sum()
        };

        assert!((covered(PointRect::new(20.0, 10.0, 30.0, 40.0)) - 6800.0).abs() < 1e-3);
        assert!(covered(PointRect::new(-50.0, -50.0, 300.0, 300.0)).abs() < 1e-3);
    }
}
