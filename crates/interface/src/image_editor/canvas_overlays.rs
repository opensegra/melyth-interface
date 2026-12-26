use crate::image_editor_drawing::image_editor_colours::{
    BOX_OUTLINE, BRUSH_RING, READOUT_BACK, READOUT_SWATCH_OUTLINE, WHITE, faded, metadata_back_colour,
};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{DrawItem, PictureId, PictureMark};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::image_editor_shown::{MetadataShown, ShownSampledPixel};
use crate::image_editor::image_view_transform::ImageViewTransform;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const RING_SEGMENTS: usize = 48;
const READOUT_EDGE_POINTS: f32 = 6.0;
const READOUT_TEXT_POINTS: f32 = 11.0;
const READOUT_BASELINE_SHARE: f32 = 0.3;
const SWATCH_ADVANCE_UNITS: f32 = 0.25;
const SWATCH_WIDTH_UNITS: f32 = 1.5;
const SWATCH_BOTTOM_SHARE: f32 = 0.15;
const SWATCH_TOP_SHARE: f32 = 0.85;
const PAST_SWATCH_UNITS: f32 = 1.75;
const METADATA_MARGIN_SHARE: f32 = 0.125;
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
    READOUT_TEXT_POINTS * reference_scale_roots().ui_scale_factor
}

pub fn paint_readout(painter: &mut ImageEditorPainter<'_>, canvas: PointRect, sample: &ShownSampledPixel) {
    let unit = painter.unit();
    let size = readout_text_points();
    let band = PointRect::new(canvas.x, canvas.max_y() - unit, canvas.width, unit);
    let baseline_y = band.max_y() - READOUT_BASELINE_SHARE * unit;
    let text_colour = painter.theme.text;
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

struct MetadataPitch {
    size_points: f32,
    margin_points: f32,
    descent_points: f32,
    step_points: f32,
}

fn metadata_pitch(painter: &ImageEditorPainter<'_>) -> MetadataPitch {
    let size_points = painter.theme.text_size_points * reference_scale_roots().ui_scale_factor;
    let height_points = painter.monospaced_line_height_points(size_points);
    let margin_points = METADATA_MARGIN_SHARE * height_points;

    MetadataPitch {
        size_points,
        margin_points,
        descent_points: painter.monospaced_descent_points(size_points),
        step_points: height_points + margin_points,
    }
}

fn paint_metadata_block(
    painter: &mut ImageEditorPainter<'_>,
    lines: &[String],
    rect: PointRect,
    alignment: TextAlignment,
) {
    let text_colour = painter.theme.text;
    let pitch = metadata_pitch(painter);

    for (index, line) in lines.iter().enumerate() {
        let x = match alignment {
            TextAlignment::Right => {
                rect.x + rect.width - pitch.margin_points - painter.measure_monospaced(line, pitch.size_points)
            }
            TextAlignment::Left | TextAlignment::Center => rect.x + pitch.margin_points,
        };
        let baseline_y = rect.y + pitch.margin_points + pitch.descent_points + (index + 1) as f32 * pitch.step_points;

        painter.push_monospaced_text_at(line.clone(), RegionPoint { x, y: baseline_y }, pitch.size_points, text_colour);
    }
}

pub fn paint_metadata(painter: &mut ImageEditorPainter<'_>, image_rect: PointRect, metadata: &MetadataShown) {
    if metadata.is_empty() {
        return;
    }

    let mut top: Vec<String> = Vec::new();

    top.extend(metadata.top_left.iter().cloned());
    top.extend(metadata.top_lines.iter().cloned());
    top.extend(metadata.note.iter().cloned());

    let mut bottom = metadata.bottom_lines.clone();

    if !metadata.bottom_row.is_empty() {
        bottom.push(metadata.bottom_row.join("  "));
    }

    let step = metadata_pitch(painter).step_points;
    let box_height = |count: usize| count as f32 * step;

    if !top.is_empty() || metadata.top_right.is_some() {
        let height = box_height(top.len().max(1));
        let rect = PointRect::new(image_rect.x, image_rect.y - height, image_rect.width, height);

        painter.push_flat_box(rect, faded(metadata_back_colour(), 0.6));
        paint_metadata_block(painter, &top, rect, TextAlignment::Left);

        if let Some(top_right) = &metadata.top_right {
            paint_metadata_block(painter, std::slice::from_ref(top_right), rect, TextAlignment::Right);
        }
    }
    if !bottom.is_empty() {
        let rect = PointRect::new(image_rect.x, image_rect.max_y(), image_rect.width, box_height(bottom.len()));

        painter.push_flat_box(rect, faded(metadata_back_colour(), 0.6));
        paint_metadata_block(painter, &bottom, rect, TextAlignment::Left);
    }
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
