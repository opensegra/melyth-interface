use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon, PictureMark};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::media_colours::{
    PICTURE_TINT, PREVIEW_CURSOR_RED, PREVIEW_CURSOR_WHITE, preview_back, preview_border, preview_metadata_back,
    preview_metadata_text, preview_safe_area, text_strip_cursor, text_strip_selection,
};
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::sequencer_preview_snapshot::{
    GraticuleBlendShown, PreviewFrameOverlay, PreviewFrameOverlayShown, PreviewGraticule, PreviewGuides,
    SequencerPreview,
};
use crate::media_editors::sequencer_preview_view::PreviewView;
use crate::region::metadata_boxes_drawing::MetadataPainter;
use melyth_engine_session::preview_pictures::StripTextEditMarks;
use melyth_engine_session::render_slots_view::MetadataBoxes;

const CURSOR_RADII: [f32; 3] = [0.25, 0.5, 1.0];
const CURSOR_UNIT_POINTS: f32 = 20.0;
const CURSOR_SEGMENTS: usize = 16;
const GUIDE_WIDTH_POINTS: f32 = 1.0;
const LABEL_PADDING_POINTS: f32 = 2.0;

fn rgba_of(colour: [f32; 4]) -> Rgba {
    Rgba { red: colour[0], green: colour[1], blue: colour[2], alpha: colour[3] }
}

fn additive(colour: [f32; 4]) -> Rgba {
    rgba_of([colour[0] * colour[3], colour[1] * colour[3], colour[2] * colour[3], colour[3]])
}

fn blended(colour: [f32; 4], blend: GraticuleBlendShown) -> Rgba {
    match blend {
        GraticuleBlendShown::Alpha => rgba_of(colour),
        GraticuleBlendShown::Additive => additive(colour),
    }
}

fn point_in(area: PointRect, fraction: [f32; 2]) -> RegionPoint {
    RegionPoint { x: area.x + fraction[0] * area.width, y: area.max_y() - fraction[1] * area.height }
}

fn box_in(area: PointRect, min: [f32; 2], max: [f32; 2]) -> PointRect {
    let lowest = point_in(area, [min[0], max[1]]);
    let highest = point_in(area, [max[0], min[1]]);

    PointRect::new(lowest.x, lowest.y, (highest.x - lowest.x).max(0.0), (highest.y - lowest.y).max(0.0))
}

fn lay_out_wire_box(painter: &mut MediaPainter<'_>, rect: PointRect, colour: Rgba) {
    painter.push_horizontal_line(rect.y - 0.5, rect.x, rect.max_x(), colour);
    painter.push_horizontal_line(rect.max_y() + 0.5, rect.x, rect.max_x(), colour);
    painter.push_vertical_line(rect.x - 0.5, rect.y, rect.max_y(), GUIDE_WIDTH_POINTS, colour);
    painter.push_vertical_line(rect.max_x() + 0.5, rect.y, rect.max_y(), GUIDE_WIDTH_POINTS, colour);
}

fn lay_out_guides(painter: &mut MediaPainter<'_>, frame: PointRect, guides: &PreviewGuides) {
    let composition = rgba_of(guides.composition_colour);

    for safe_area in &guides.safe_areas {
        lay_out_wire_box(painter, box_in(frame, safe_area.min, safe_area.max), preview_safe_area());
    }

    for segment in &guides.composition {
        painter.push_line(point_in(frame, segment[0]), point_in(frame, segment[1]), GUIDE_WIDTH_POINTS, composition);
    }
}

fn lay_out_graticule(painter: &mut MediaPainter<'_>, area: PointRect, graticule: &PreviewGraticule) {
    for drawn in &graticule.areas {
        let points = [drawn.corners[0], drawn.corners[1], drawn.corners[3], drawn.corners[2]];
        let colour = blended(drawn.colours[0], drawn.blend);

        painter.push_item(DrawItem::Polygon(FilledPolygon {
            points: points.iter().map(|corner| point_in(area, *corner)).collect(),
            colour,
        }));
    }

    for line in &graticule.lines {
        painter.push_line(
            point_in(area, line.from),
            point_in(area, line.to),
            GUIDE_WIDTH_POINTS,
            blended(line.colour, line.blend),
        );
    }

    for label in &graticule.labels {
        let at = point_in(area, label.at);
        let origin = RegionPoint { x: at.x + LABEL_PADDING_POINTS, y: at.y - LABEL_PADDING_POINTS };

        painter.push_text_at(label.text.clone(), origin, rgba_of(label.colour));
    }
}

fn lay_out_cursor(painter: &mut MediaPainter<'_>, frame: PointRect, cursor: [f32; 2]) {
    let centre = point_in(frame, cursor);
    let rings = [(CURSOR_RADII[2], PREVIEW_CURSOR_WHITE), (CURSOR_RADII[1], PREVIEW_CURSOR_RED)];

    for (share, colour) in rings {
        let radius = share * CURSOR_UNIT_POINTS;

        for step in 0..CURSOR_SEGMENTS {
            let from = ring_point(centre, radius, step);
            let to = ring_point(centre, radius, step + 1);

            painter.push_line(from, to, GUIDE_WIDTH_POINTS, colour);
        }
    }

    let cross = CURSOR_RADII[0] * CURSOR_UNIT_POINTS;

    painter.push_horizontal_line(centre.y, centre.x - cross, centre.x + cross, PREVIEW_CURSOR_WHITE);
    painter.push_vertical_line(centre.x, centre.y - cross, centre.y + cross, GUIDE_WIDTH_POINTS, PREVIEW_CURSOR_WHITE);
}

fn ring_point(centre: RegionPoint, radius_points: f32, step: usize) -> RegionPoint {
    let turn = step as f32 / CURSOR_SEGMENTS as f32 * std::f32::consts::TAU;

    RegionPoint { x: centre.x + radius_points * turn.cos(), y: centre.y + radius_points * turn.sin() }
}

fn overlay_rect(frame: PointRect, overlay: &PreviewFrameOverlay) -> PointRect {
    let [left, bottom, right, top] = overlay.region;

    box_in(frame, [left, bottom], [right, top])
}

fn lay_out_frame_overlay(painter: &mut MediaPainter<'_>, frame: PointRect, overlay: &PreviewFrameOverlay) {
    let rect = match overlay.kind {
        PreviewFrameOverlayShown::Rectangle => overlay_rect(frame, overlay),
        PreviewFrameOverlayShown::Reference | PreviewFrameOverlayShown::Current => frame,
    };

    if let Some(reference) = overlay.reference {
        painter.push_item(DrawItem::Picture(PictureMark { rect, picture: reference, tint: PICTURE_TINT }));
    }

    if overlay.kind == PreviewFrameOverlayShown::Rectangle {
        lay_out_wire_box(painter, rect, preview_border());
    }
}

fn lay_out_metadata(painter: &mut MediaPainter<'_>, frame: PointRect, boxes: &MetadataBoxes) {
    let mut metadata = MetadataPainter {
        draw: &mut *painter.draw,
        atlas: &mut *painter.atlas,
        theme: painter.theme,
        back: preview_metadata_back(),
        text: preview_metadata_text(),
    };

    metadata.paint(frame, boxes);
}

fn lay_out_text_marks(painter: &mut MediaPainter<'_>, frame: PointRect, marks: &StripTextEditMarks) {
    let selection = marks.selection.iter().map(|corners| (corners, text_strip_selection()));
    let cursor = marks.cursor.iter().map(|corners| (corners, text_strip_cursor()));

    for (corners, colour) in selection.chain(cursor) {
        let points = corners.iter().map(|corner| point_in(frame, *corner)).collect();

        painter.push_item(DrawItem::Polygon(FilledPolygon { points, colour }));
    }
}

pub fn lay_out_sequencer_preview(
    painter: &mut MediaPainter<'_>,
    area: PointRect,
    view: PreviewView,
    preview: &SequencerPreview,
) {
    if area.width <= 0.0 || area.height <= 0.0 {
        return;
    }

    let frame = view.frame_rect_in(area);

    painter.push_flat_box(area, preview_back());
    painter.push_clip(area);

    if let Some(picture) = preview.picture {
        painter.push_item(DrawItem::Picture(PictureMark { rect: frame, picture, tint: PICTURE_TINT }));
    }

    if let Some(overlay) = &preview.frame_overlay {
        lay_out_frame_overlay(painter, frame, overlay);
    }

    if let Some(overexposed) = preview.overexposed {
        painter.push_item(DrawItem::Picture(PictureMark { rect: frame, picture: overexposed, tint: PICTURE_TINT }));
    }

    if !preview.display_mode.is_a_scope() {
        lay_out_wire_box(painter, frame, preview_border());

        if !preview.guides.is_empty() {
            lay_out_guides(painter, frame, &preview.guides);
        }

        lay_out_metadata(painter, frame, &preview.metadata);

        if let Some(marks) = &preview.text_marks {
            lay_out_text_marks(painter, frame, marks);
        }
    }

    if !preview.graticule.is_empty() {
        lay_out_graticule(painter, area, &preview.graticule);
    }

    if let Some(cursor) = preview.cursor {
        lay_out_cursor(painter, frame, cursor);
    }

    painter.pop_clip();
}

pub fn lay_out_preview_border(
    painter: &mut MediaPainter<'_>,
    area: PointRect,
    view: PreviewView,
    corners: ([f32; 2], [f32; 2]),
) {
    let (start, corner) = corners;
    let frame = view.frame_rect_in(area);
    let min = [start[0].min(corner[0]), start[1].min(corner[1])];
    let max = [start[0].max(corner[0]), start[1].max(corner[1])];

    painter.push_clip(area);
    lay_out_wire_box(painter, box_in(frame, min, max), PREVIEW_CURSOR_WHITE);
    painter.pop_clip();
}
