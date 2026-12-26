use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::header_side::HeaderSide;

impl AnimationEditorsRegion {
    pub fn set_footer_side(&mut self, side: Option<HeaderSide>) {
        if !self.footer.set_side(side) {
            return;
        }

        self.clamp_channel_scroll();
        self.forget_layout();
    }

    pub(super) fn respond_in_footer(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let footer = self.geometry().footer;
        let hovers = matches!(event, RegionEvent::PointerMoved { .. } | RegionEvent::PointerLeft);
        let held = self.footer.controls.holds_pointer();
        let takes = self.footer.controls.takes_press(footer, event);
        if !takes && !hovers {
            return None;
        }

        let (mut reply, changed) = self.footer.controls.respond(event);

        if changed {
            self.forget_layout();
            reply.redraw = true;
        }

        let over_footer = match event {
            RegionEvent::PointerMoved { point, .. } => {
                self.gesture.is_none() && footer.is_some_and(|footer| footer.contains(*point))
            }
            _ => false,
        };

        if takes || held || over_footer {
            return Some(reply);
        }

        None
    }
}
