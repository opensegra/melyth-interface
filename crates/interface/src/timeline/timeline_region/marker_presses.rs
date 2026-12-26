use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::timeline::marker_band::{MarkerAnswer, MarkerGesture, MarkerPlot};
use crate::timeline::timeline_marker_layout::marker_plot_of;

use super::{PointerGesture, TimelineRegion};

const ESCAPE_KEY: &str = "escape";

impl TimelineRegion {
    fn marker_plot(&self) -> Option<MarkerPlot> {
        marker_plot_of(&self.snapshot, &self.geometry(), self.frame_view())
    }

    pub fn pointer_is_over_markers(&self) -> bool {
        let Some(point) = self.pointer else { return false };

        self.marker_plot().is_some_and(|plot| plot.band.contains(point))
    }

    pub fn holds_marker_box(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::Markers(MarkerGesture::WaitingBox { .. })))
    }

    pub fn arm_marker_box(&mut self) -> bool {
        if self.marker_plot().is_none() {
            return false;
        }

        let corner = self.pointer.unwrap_or_default();

        self.gesture = Some(PointerGesture::Markers(MarkerGesture::WaitingBox { corner }));
        self.forget_layout();

        true
    }

    fn adopted_marker_answer(&mut self, answer: MarkerAnswer) -> RegionReply {
        let commands = answer.operation.map(|operation| RegionCommand::RunOperator { operation });

        self.gesture = answer.gesture.map(PointerGesture::Markers);
        self.forget_layout();

        RegionReply { redraw: true, commands: commands.into_iter().collect(), ..RegionReply::default() }
    }

    fn pressed_markers(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        (modifiers, clicks): (KeyModifiers, u8),
    ) -> Option<RegionReply> {
        if let Some(PointerGesture::Markers(waiting)) = &self.gesture {
            let placed = waiting.placed_at(point, modifiers).filter(|_| button == LogicalPointerButton::Primary);

            return Some(self.adopted_marker_answer(MarkerAnswer { gesture: placed, operation: None }));
        }
        if button != LogicalPointerButton::Primary || modifiers.option || self.gesture.is_some() {
            return None;
        }

        let plot = self.marker_plot().filter(|plot| plot.band.contains(point))?;
        let answer = plot.pressed(&self.snapshot.markers, self.snapshot.current_frame, (point, modifiers, clicks));

        Some(self.adopted_marker_answer(answer))
    }

    pub(super) fn answered_over_markers(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        match event {
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                self.pointer = Some(*point);

                self.pressed_markers(*point, *button, (*modifiers, *clicks))
            }
            RegionEvent::PointerMoved { point, .. } => {
                self.pointer = Some(*point);

                let Some(PointerGesture::Markers(held)) = &self.gesture else { return None };
                let answer = held.clone().moved_to(*point);

                Some(self.adopted_marker_answer(answer))
            }
            RegionEvent::PointerReleased { .. } => {
                let Some(PointerGesture::Markers(held)) = self.gesture.clone() else { return None };
                let answer = self.marker_plot().map(|plot| plot.released(held)).unwrap_or_default();

                Some(self.adopted_marker_answer(answer))
            }
            RegionEvent::PointerLeft => {
                self.pointer = None;

                None
            }
            RegionEvent::KeyPressed { key, .. } if self.holds_marker_box() => {
                let answer = match key.eq_ignore_ascii_case(ESCAPE_KEY) {
                    true => MarkerAnswer::default(),
                    false => return Some(RegionReply::default()),
                };

                Some(self.adopted_marker_answer(answer))
            }
            _ => None,
        }
    }
}
