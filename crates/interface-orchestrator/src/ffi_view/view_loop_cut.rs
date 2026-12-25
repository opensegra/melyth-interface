use glam::Vec2;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::loop_cut_step::{LoopCutEvent, LoopCutOutcome};

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_loop_cut(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2) -> bool {
        self.sync(session);

        let projection = self.view_projection();

        session.begin_loop_cut(self.view_id, &projection, pixel, self.pixels_per_point)
    }

    pub fn loop_cut_event(
        &mut self,
        session: &mut dyn ViewEngineSession,
        event: LoopCutEvent,
        pixel: Vec2,
        gesture: u64,
    ) -> Result<(LoopCutOutcome, bool), EngineSessionError> {
        let projection = self.view_projection();
        let outcome = session.step_loop_cut(self.view_id, &projection, event, self.pixels_per_point);

        match outcome {
            LoopCutOutcome::Confirmed { part, edge, choices } => {
                let sliding = self.begin_loop_cut_slide(session, pixel, (part, edge), choices, gesture);

                Ok((outcome, sliding))
            }
            LoopCutOutcome::Cancelled | LoopCutOutcome::Running => Ok((outcome, false)),
        }
    }

    pub fn loop_cut_named_event(
        &mut self,
        session: &mut dyn ViewEngineSession,
        name: &str,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let event = match name {
            "move" => LoopCutEvent::Move(pixel),
            "confirm" => LoopCutEvent::Confirm,
            "cancel" => LoopCutEvent::Cancel,
            "increase" => LoopCutEvent::Step { steps: 1, smoothness: false },
            "decrease" => LoopCutEvent::Step { steps: -1, smoothness: false },
            _ => return false,
        };

        self.loop_cut_event(session, event, pixel, gesture).is_ok()
    }
}
