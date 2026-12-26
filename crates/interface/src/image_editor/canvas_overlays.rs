use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::image_editor_drawing::image_editor_colours::{
    BOX_OUTLINE, BRUSH_RING, READOUT_BACK, READOUT_SWATCH_OUTLINE, WHITE, canvas_text, faded, metadata_back_colour,
    metadata_text_colour,
};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{DrawItem, PictureId, PictureMark};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::image_editor_shown::ShownSampledPixel;
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::region::metadata_boxes_drawing::MetadataPainter;

const RING_SEGMENTS: usize = 48;
const READOUT_EDGE_POINTS: f32 = 6.0;
const READOUT_BASELINE_SHARE: f32 = 0.3;
const SWATCH_ADVANCE_UNITS: f32 = 0.25;
const SWATCH_WIDTH_UNITS: f32 = 1.5;
const SWATCH_BOTTOM_SHARE: f32 = 0.15;
const SWATCH_TOP_SHARE: f32 = 0.85;
const PAST_SWATCH_UNITS: f32 = 1.75;
const LASSO_DASH_POINTS: f32 = 4.0;
const SAMPLE_LINE_WIDTH_POINTS: f32 = 1.0;

pub fn paint_ring(painter: &mut ImageEditorPainter<'_>, centre: RegionPoint, radius_points: f32, colour: Rgba) {
    let point_at = |index: usize| {
        let angle = index as f32 / RING_SEGMENTS as f32 * std::f32::consts::TAU;
        RegionPoint { x: centre.x + radius_points * angle.cos(), y: centre.y + radius_points * angle.sin() }
    };

    for index in 0..RING_SEGMENTS {
        painter.push_line(point_at(index), point_at(index + 1), 1.0, colour);
    }
}

pub fn paint_brush_ring(painter: &mut ImageEditorPainter<'_>, centre: RegionPoint, radius_points: f32) {
    paint_ring(painter, centre, radius_points, faded(BRUSH_RING, 0.8));
}

pub fn paint_lasso(painter: &mut ImageEditorPainter<'_>, points: &[RegionPoint]) {
    if points.len() < 2 {
        return;
    }

    for (index, from) in points.iter().enumerate() {
        let to = points[(index + 1) % points.len()];
        painter.push_dashed_line(*from, to, LASSO_DASH_POINTS, BOX_OUTLINE);
    }
}

pub fn paint_sample_line(painter: &mut ImageEditorPainter<'_>, view: &ImageViewTransform, line_pixels: [[f32; 2]; 2]) {
    let point_of_pixel = |pixel: [f32; 2]| {
        let uv =
            [pixel[0] / view.image_width_pixels.max(1.0) as f32, pixel[1] / view.image_height_pixels.max(1.0) as f32];
        view.point_of_uv(uv)
    };

    painter.push_line(point_of_pixel(line_pixels[0]), point_of_pixel(line_pixels[1]), SAMPLE_LINE_WIDTH_POINTS, WHITE);
}

pub fn paint_tinted_picture(painter: &mut ImageEditorPainter<'_>, rect: PointRect, picture: PictureId, opacity: f32) {
    painter.draw.push(DrawItem::Picture(PictureMark { rect, picture, tint: faded(WHITE, opacity) }));
}

fn readout_text_points() -> f32 {
    widget_text_points() * reference_scale_roots().ui_scale_factor
}

pub fn paint_readout(painter: &mut ImageEditorPainter<'_>, canvas: PointRect, sample: &ShownSampledPixel) {
    let unit = painter.unit();
    let size = readout_text_points();
    let band = PointRect::new(canvas.x, canvas.max_y() - unit, canvas.width, unit);
    let baseline_y = band.max_y() - READOUT_BASELINE_SHARE * unit;
    let text_colour = canvas_text();
    let leading = sample.readout_before_swatch();
    let trailing = sample.readout_after_swatch();

    painter.push_flat_box(band, READOUT_BACK);
    painter.push_monospaced_text_at(
        leading.clone(),
        RegionPoint { x: band.x + READOUT_EDGE_POINTS, y: baseline_y },
        size,
        text_colour,
    );

    let swatch_x =
        band.x + READOUT_EDGE_POINTS + painter.measure_monospaced(&leading, size) + SWATCH_ADVANCE_UNITS * unit;
    let swatch = PointRect::new(
        swatch_x,
        band.max_y() - SWATCH_TOP_SHARE * unit,
        SWATCH_WIDTH_UNITS * unit,
        (SWATCH_TOP_SHARE - SWATCH_BOTTOM_SHARE) * unit,
    );

    painter.push_flat_box(swatch, Rgba::new(sample.display[0], sample.display[1], sample.display[2], 1.0));
    painter.push_outline_box(swatch, READOUT_SWATCH_OUTLINE);
    painter.push_monospaced_text_at(
        trailing,
        RegionPoint { x: swatch_x + PAST_SWATCH_UNITS * unit, y: baseline_y },
        size,
        text_colour,
    );
}

pub fn paint_metadata(painter: &mut ImageEditorPainter<'_>, image_rect: PointRect, boxes: &MetadataBoxes) {
    let mut metadata = MetadataPainter {
        draw: &mut *painter.draw,
        atlas: &mut *painter.atlas,
        theme: painter.theme,
        back: metadata_back_colour(),
        text: metadata_text_colour(),
    };

    metadata.paint(image_rect, boxes);
}

pub fn paint_sample_square(
    painter: &mut ImageEditorPainter<'_>,
    view: &ImageViewTransform,
    pixel: [u32; 2],
    size: u32,
) {
    if size <= 1 || view.image_width_pixels <= 0.0 || view.image_height_pixels <= 0.0 {
        return;
    }

    let centre = view.point_of_uv([
        ((f64::from(pixel[0]) + 0.5) / view.image_width_pixels) as f32,
        ((f64::from(pixel[1]) + 0.5) / view.image_height_pixels) as f32,
    ]);
    let half = (f64::from(size) / 2.0 * view.points_per_pixel()) as f32;

    painter.push_outline_box(PointRect::new(centre.x - half, centre.y - half, 2.0 * half, 2.0 * half), WHITE);
}
