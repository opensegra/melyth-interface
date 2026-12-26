use melyth_engine_session::camera_guides::{CameraGuides, FrameBox};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::shaded_bytes;
use melyth_foundation::interface_theme::view_theme;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::{alarm_colour, rgba_of_bytes, theme_rgba};
use crate::viewport_chrome::view_guides_layout::{DashStyle, push_dashed};
use crate::viewport_chrome::viewport_guides_snapshot::CameraFrameFacts;

const FRAME_DASH: DashStyle = DashStyle { dash_points: 3.0, width_points: 1.0 };
const RENDER_REGION_COLOUR: Rgba = Rgba::new(1.0, 0.25, 0.25, 1.0);
const SAFE_AREA_ALPHA: f32 = 0.75;
const SENSOR_SHADE: i32 = 100;
const NAME_DROP_POINTS: f32 = 14.0;

fn corners_of(rect: PointRect) -> [RegionPoint; 4] {
    [
        RegionPoint { x: rect.x, y: rect.y },
        RegionPoint { x: rect.max_x(), y: rect.y },
        RegionPoint { x: rect.max_x(), y: rect.max_y() },
        RegionPoint { x: rect.x, y: rect.max_y() },
    ]
}

fn push_solid_box(canvas: &mut ChromeCanvas<'_>, rect: PointRect, colour: Rgba) {
    let corners = corners_of(rect);

    for (index, from) in corners.iter().enumerate() {
        let to = corners[(index + 1) % corners.len()];

        canvas.draw.push(DrawItem::Line(LineSegment { from: *from, to, width_points: 1.0, colour }));
    }
}

fn push_dashed_box(canvas: &mut ChromeCanvas<'_>, rect: PointRect, colour: Rgba) {
    let corners = corners_of(rect);

    for (index, from) in corners.iter().enumerate() {
        push_dashed(canvas, *from, corners[(index + 1) % corners.len()], colour, FRAME_DASH);
    }
}

fn point_in(frame: PointRect, [across, up]: [f32; 2]) -> RegionPoint {
    RegionPoint { x: frame.x + across * frame.width, y: frame.max_y() - up * frame.height }
}

fn box_in(frame: PointRect, bounds: &FrameBox) -> PointRect {
    let low = point_in(frame, bounds.min);
    let high = point_in(frame, bounds.max);

    PointRect::new(low.x, high.y, high.x - low.x, low.y - high.y)
}

fn lay_out_passepartout(canvas: &mut ChromeCanvas<'_>, frame: PointRect, alpha: f32, area: PointRect) {
    let shade = Rgba { alpha, ..theme_rgba(&view_theme::CAMERA_PASSEPARTOUT) };
    let left = frame.x.clamp(area.x, area.max_x());
    let right = frame.max_x().clamp(area.x, area.max_x());
    let top = frame.y.clamp(area.y, area.max_y());
    let bottom = frame.max_y().clamp(area.y, area.max_y());

    for rect in [
        PointRect::new(area.x, area.y, left - area.x, area.height),
        PointRect::new(right, area.y, area.max_x() - right, area.height),
        PointRect::new(left, area.y, right - left, top - area.y),
        PointRect::new(left, bottom, right - left, area.max_y() - bottom),
    ] {
        if rect.width > 0.0 && rect.height > 0.0 {
            canvas.push_fill(rect, 0.0, RoundedCorners::ALL, shade);
        }
    }

    push_solid_box(canvas, frame, theme_rgba(&view_theme::VIEW_BACK));
}

fn lay_out_guides(canvas: &mut ChromeCanvas<'_>, frame: PointRect, guides: &CameraGuides) {
    let [red, green, blue, alpha] = guides.composition_color;
    let safe_colour = Rgba { alpha: SAFE_AREA_ALPHA, ..theme_rgba(&view_theme::VIEW_OVERLAY) };

    if let Some(region) = &guides.render_region {
        push_dashed_box(canvas, box_in(frame, region), RENDER_REGION_COLOUR);
    }

    for [from, to] in &guides.composition {
        let colour = Rgba::new(red, green, blue, alpha);

        push_dashed(canvas, point_in(frame, *from), point_in(frame, *to), colour, FRAME_DASH);
    }

    for safe_area in &guides.safe_areas {
        push_dashed_box(canvas, box_in(frame, safe_area), safe_colour);
    }

    if let Some(sensor) = &guides.sensor {
        let [red, green, blue, _] = shaded_bytes(view_theme::VIEW_OVERLAY.bytes(), SENSOR_SHADE);

        push_dashed_box(canvas, box_in(frame, sensor), rgba_of_bytes([red, green, blue, u8::MAX]));
    }
}

pub fn lay_out_camera_frame(canvas: &mut ChromeCanvas<'_>, shown: &CameraFrameFacts, area: PointRect) {
    let frame = shown.frame;

    canvas.draw.push(DrawItem::ClipPush(area));

    if let Some(alpha) = shown.passepartout_alpha {
        lay_out_passepartout(canvas, frame, alpha, area);
    }

    if let Some(guides) = &shown.guides {
        if shown.locks_camera {
            let around = PointRect::new(frame.x - 1.0, frame.y - 1.0, frame.width + 2.0, frame.height + 2.0);

            push_dashed_box(canvas, around, alarm_colour());
        }

        push_dashed_box(canvas, frame, theme_rgba(&view_theme::VIEW_OVERLAY));
        lay_out_guides(canvas, frame, guides);
    }

    if let Some(name) = &shown.name {
        canvas.draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: frame.x, y: frame.max_y() + NAME_DROP_POINTS },
            text: name.clone(),
            size_points: widget_text_points(),
            colour: theme_rgba(&view_theme::TEXT_HIGHLIGHTED),
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    canvas.draw.push(DrawItem::ClipPop);
}
