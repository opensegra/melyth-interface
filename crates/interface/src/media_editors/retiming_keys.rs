use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, FilledPolygon};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_snapshot::KeyKind;
use crate::animation_editors::editor_colours::{key_fill_of, key_scale_of};
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::widget_identity::widget_id_of;
use crate::media_editors::media_colours::{
    RETIMING_SEGMENT, RETIMING_SEGMENT_SELECTED, STRIP_TEXT, STRIP_TEXT_IDLE, retiming_key_border,
};
use crate::media_editors::media_editor_snapshot::SequencerStrip;
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::media_widget_press::MediaWidgetPress;

const KEY_SIDE_POINTS: f32 = 10.0;
const KEY_GAP_POINTS: f32 = 4.0;
const KEY_BORDER_POINTS: f32 = 1.0;
const LABEL_GAP_POINTS: f32 = 5.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RetimingKeyShown {
    pub frame: i32,
    pub kind: KeyKind,
    pub selected: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RetimingSegmentShown {
    pub from: i32,
    pub to: i32,
    pub selected: bool,
    pub speed: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StripRetiming {
    pub keys: Vec<RetimingKeyShown>,
    pub segments: Vec<RetimingSegmentShown>,
}

#[derive(Clone, Copy, Debug)]
pub struct StripPlace {
    pub rect: PointRect,
    pub points_per_frame: f32,
    pub moved_key_frames: i64,
}

impl StripPlace {
    fn x_of(&self, strip: &SequencerStrip, frame: i32) -> f32 {
        self.rect.x + (frame as f32 - strip.frame_start) * self.points_per_frame
    }

    fn key_centre_y(&self) -> f32 {
        self.rect.max_y() - KEY_GAP_POINTS - 0.5 * KEY_SIDE_POINTS
    }
}

fn push_diamond(painter: &mut MediaPainter<'_>, centre: RegionPoint, half: f32, colour: Rgba) {
    let corner = |x: f32, y: f32| RegionPoint { x: centre.x + x, y: centre.y + y };

    painter.push_item(DrawItem::Polygon(FilledPolygon {
        points: vec![corner(0.0, -half), corner(half, 0.0), corner(0.0, half), corner(-half, 0.0)],
        colour,
    }));
}

fn paint_segments(
    painter: &mut MediaPainter<'_>,
    strip: &SequencerStrip,
    retiming: &StripRetiming,
    place: &StripPlace,
) {
    let rect = place.rect;
    let top = place.key_centre_y() - 0.5 * KEY_SIDE_POINTS;
    let text_colour = if strip.selected { STRIP_TEXT } else { STRIP_TEXT_IDLE };

    for segment in &retiming.segments {
        let left = place.x_of(strip, segment.from).max(rect.x);
        let right = place.x_of(strip, segment.to).min(rect.max_x());

        if right <= left {
            continue;
        }

        let fill = if segment.selected { RETIMING_SEGMENT_SELECTED } else { RETIMING_SEGMENT };

        painter.push_flat_box(PointRect::new(left, top, right - left, KEY_SIDE_POINTS), fill);

        let width = painter.measure(&segment.speed);

        if right - left - KEY_SIDE_POINTS >= width {
            let origin = RegionPoint { x: 0.5 * (left + right - width), y: rect.max_y() - LABEL_GAP_POINTS };

            painter.push_text_at(segment.speed.clone(), origin, text_colour);
        }
    }
}

fn paint_key(painter: &mut MediaPainter<'_>, strip: &SequencerStrip, key: &RetimingKeyShown, place: &StripPlace) {
    let rect = place.rect;
    let reach = 0.5 * KEY_SIDE_POINTS;
    let moved = if key.selected { place.moved_key_frames as i32 } else { 0 };
    let shown = place.x_of(strip, key.frame + moved);

    if shown < rect.x || shown > rect.max_x() {
        return;
    }

    let x = shown.min(rect.max_x() - reach).max(rect.x + reach);
    let centre = RegionPoint { x, y: place.key_centre_y() };
    let half = reach * key_scale_of(key.kind);

    push_diamond(painter, centre, half, retiming_key_border(key.selected));
    push_diamond(
        painter,
        centre,
        half - KEY_BORDER_POINTS * std::f32::consts::SQRT_2,
        key_fill_of(key.kind, key.selected),
    );

    let press = MediaWidgetPress::RetimingKey { strip: strip.id.clone(), frame: key.frame };
    let control_id = press.control_id();

    painter.push_hit(HitTarget {
        rect: PointRect::new(centre.x - reach, centre.y - reach, KEY_SIDE_POINTS, KEY_SIDE_POINTS),
        widget: widget_id_of(&control_id),
        kind: WidgetKind::Button,
        control_id,
        action: HitAction::RunOperator { operation: PressedOperation::MediaWidget(press) },
        enabled: true,
        ..HitTarget::default()
    });
}

pub fn paint_retiming(painter: &mut MediaPainter<'_>, strip: &SequencerStrip, place: &StripPlace) {
    let Some(retiming) = &strip.retiming else { return };

    paint_segments(painter, strip, retiming, place);

    for key in &retiming.keys {
        paint_key(painter, strip, key, place);
    }
}
