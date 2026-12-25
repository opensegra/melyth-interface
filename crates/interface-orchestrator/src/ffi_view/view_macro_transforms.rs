use glam::Vec2;
use melyth_engine_session::transform_kind::ExtrudeMove;
use melyth_engine_session::transform_session::TransformStart;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MacroFirstStep {
    Duplicate { linked: bool },
    Extrude(ExtrudeMove),
    OffsetEdgeLoops { caps_endpoint: bool },
}

impl View {
    pub fn begin_macro_transform(
        &mut self,
        session: &mut dyn ViewEngineSession,
        first_step: MacroFirstStep,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let start = match first_step {
            MacroFirstStep::Duplicate { linked } => TransformStart::Duplicate { linked },
            MacroFirstStep::Extrude(extrusion) => TransformStart::Extrude(extrusion),
            MacroFirstStep::OffsetEdgeLoops { caps_endpoint } => TransformStart::OffsetEdgeSlide { caps_endpoint },
        };

        self.begin_view_transform(session, start, pixel, gesture)
    }
}
