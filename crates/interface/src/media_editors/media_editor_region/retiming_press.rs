use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::RegionReply;
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::MediaContent;

use super::{DRAG_THRESHOLD_POINTS, MediaEditorRegion, PointerGesture, run_operator};

#[derive(Clone, Debug, PartialEq)]
pub struct RetimingPress {
    start: RegionPoint,
    strip: String,
    frame: i32,
    was_selected: bool,
    extend: bool,
    dragging: bool,
    pub frames: i64,
}

impl RetimingPress {
    pub fn moved_to(&mut self, point: RegionPoint, points_per_frame: f32) -> bool {
        let (delta_x, delta_y) = (point.x - self.start.x, point.y - self.start.y);

        if !self.dragging && delta_x.hypot(delta_y) < DRAG_THRESHOLD_POINTS {
            return false;
        }

        let frames = (delta_x / points_per_frame.max(f32::EPSILON)).round() as i64;
        let has_moved = frames != self.frames;

        self.dragging = true;
        self.frames = frames;

        has_moved
    }
}

impl MediaEditorRegion {
    fn retiming_key_is_selected(&self, strip: &str, frame: i32) -> bool {
        let MediaContent::Sequencer { strips, .. } = &self.snapshot.content else { return false };

        strips
            .by_name(strip)
            .and_then(|shown| shown.retiming.as_ref())
            .is_some_and(|retiming| retiming.keys.iter().any(|key| key.frame == frame && key.selected))
    }

    pub(super) fn press_retiming_key(
        &mut self,
        start: RegionPoint,
        (strip, frame): (String, i32),
        extend: bool,
        reply: &mut RegionReply,
    ) {
        let was_selected = self.retiming_key_is_selected(&strip, frame);

        if !was_selected || extend {
            let operator = MediaEditorOperator::SelectRetimingKey { strip: strip.clone(), frame, extend };

            run_operator(reply, operator.into());
        }

        let pressed = RetimingPress { start, strip, frame, was_selected, extend, dragging: false, frames: 0 };

        self.gesture = Some(PointerGesture::RetimingPress(pressed));
        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn release_retiming_key(&mut self, pressed: RetimingPress, reply: &mut RegionReply) {
        let RetimingPress { strip, frame, was_selected, extend, dragging, frames, .. } = pressed;

        if frames != 0 {
            run_operator(reply, MediaEditorOperator::MoveRetimingKeys { frames }.into());
        } else if !dragging && was_selected && !extend {
            run_operator(reply, MediaEditorOperator::SelectRetimingKey { strip, frame, extend }.into());
        }

        self.forget_layout();
        reply.redraw = true;
    }
}
