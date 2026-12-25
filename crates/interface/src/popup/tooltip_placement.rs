use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::tooltip_metrics::TooltipMetrics;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipAnchoring {
    pub control: PointRect,
    pub pointer: RegionPoint,
    pub window: PointRect,
    pub avoids_the_control: bool,
    pub is_tall_label: bool,
}

pub fn place_tooltip(metrics: &TooltipMetrics, content_points: (f32, f32), anchoring: TooltipAnchoring) -> PointRect {
    let content = if anchoring.avoids_the_control {
        beside_the_control(metrics, content_points, anchoring)
    } else {
        below_the_control(metrics, content_points, anchoring)
    };

    PointRect::new(
        content.x - metrics.inset_x_points(),
        content.y - metrics.inset_y_points(),
        content.width + metrics.padding_x_span_points,
        content.height + metrics.padding_y_span_points,
    )
}

fn clamp_room(window: PointRect, span_x_points: f32, span_y_points: f32) -> PointRect {
    PointRect::new(
        window.x + span_x_points,
        window.y + span_y_points,
        (window.width - 2.0 * span_x_points).max(0.0),
        (window.height - 2.0 * span_y_points).max(0.0),
    )
}

fn settled_clamp_room(metrics: &TooltipMetrics, window: PointRect) -> PointRect {
    clamp_room(
        window,
        metrics.clamp_pad_x_points + metrics.inset_x_points(),
        metrics.clamp_pad_y_points + metrics.inset_y_points(),
    )
}

fn avoiding_clamp_room(metrics: &TooltipMetrics, window: PointRect) -> PointRect {
    clamp_room(
        window,
        metrics.padding_x_span_points + metrics.overlap_pad_points,
        metrics.padding_y_span_points + metrics.overlap_pad_points,
    )
}

fn below_the_control(metrics: &TooltipMetrics, content_points: (f32, f32), anchoring: TooltipAnchoring) -> PointRect {
    let (width, height) = content_points;
    let window = anchoring.window;
    let room = settled_clamp_room(metrics, window);
    let below_points = if anchoring.is_tall_label {
        anchoring.pointer.y + 0.5 * metrics.popup_margin_points
    } else {
        anchoring.control.max_y() + 0.5 * metrics.popup_margin_points
    };
    let left = clamped_into(
        anchoring.pointer.x - metrics.pointer_offset_points - metrics.inset_x_points(),
        width,
        room.x,
        room.max_x(),
    );
    let top = clamped_into(
        below_points + metrics.pointer_offset_points + metrics.inset_y_points(),
        height,
        room.y,
        room.max_y(),
    );
    let content = PointRect::new(left, top, width, height);
    let init_position = RegionPoint { x: anchoring.pointer.x, y: below_points };

    PointRect { y: lifted_top_points(metrics, content, init_position, anchoring.window), ..content }
}

fn lifted_top_points(
    metrics: &TooltipMetrics,
    content: PointRect,
    init_position: RegionPoint,
    window: PointRect,
) -> f32 {
    if content.contains(init_position) && metrics.is_near_the_bottom(content.max_y() - window.y, window.height) {
        return content.y - metrics.lifted_points;
    }

    if init_position.y > window.max_y() - metrics.unit_points {
        return content.y - (metrics.unit_points - (window.max_y() - init_position.y));
    }

    content.y
}

fn beside_the_control(metrics: &TooltipMetrics, content_points: (f32, f32), anchoring: TooltipAnchoring) -> PointRect {
    let (width, height) = content_points;
    let padded = outset_by(anchoring.control, metrics.overlap_pad_points);
    let room = avoiding_clamp_room(metrics, anchoring.window);
    let centred_left = padded.x + 0.5 * padded.width - 0.5 * width;
    let centre_y_points = anchoring.control.y + 0.5 * anchoring.control.height;
    let beside_top = padded.y + metrics.popup_margin_points;
    let tried = [
        PointRect::new(padded.max_x(), beside_top, width, height),
        PointRect::new(padded.x - width, beside_top, width, height),
        PointRect::new(centred_left, padded.y - height, width, height),
        PointRect::new(centred_left, padded.max_y(), width, height),
    ];
    let chosen = tried.into_iter().find(|side| fits_inside(*side, room)).unwrap_or_else(|| {
        let fallback = tried[0];

        PointRect::new(
            clamped_into(fallback.x, width, room.x, room.max_x()),
            clamped_into(fallback.y, height, room.y, room.max_y()),
            width,
            height,
        )
    });

    let init_position = RegionPoint { x: anchoring.control.x + 0.5 * anchoring.control.width, y: centre_y_points };
    let lifted = lifted_top_points(metrics, chosen, init_position, anchoring.window);

    PointRect { x: chosen.x + metrics.popup_margin_points, y: lifted - 0.5 * metrics.popup_margin_points, ..chosen }
}

fn fits_inside(side: PointRect, room: PointRect) -> bool {
    side.x >= room.x && side.y >= room.y && side.max_x() <= room.max_x() && side.max_y() <= room.max_y()
}

fn outset_by(rect: PointRect, points: f32) -> PointRect {
    PointRect::new(rect.x - points, rect.y - points, rect.width + 2.0 * points, rect.height + 2.0 * points)
}

fn clamped_into(low: f32, size: f32, lowest: f32, highest: f32) -> f32 {
    let top_of_range = highest - size;

    if top_of_range < lowest { lowest } else { low.clamp(lowest, top_of_range) }
}
