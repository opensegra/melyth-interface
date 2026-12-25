use glam::Vec2;
use melyth_action_values::modeling::mesh::knife::KnifeChoices;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::knife_step::KnifeOutcome;
use melyth_foundation::names::serde_defaults::serde_defaults;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn begin_knife(
        &mut self,
        session: &mut dyn ViewEngineSession,
        choices: KnifeChoices,
        pixel: Vec2,
        waits_for_input: bool,
    ) -> Result<(), EngineSessionError> {
        self.sync(session);

        let projection = self.view_projection();
        let first_cut = (!waits_for_input).then_some(pixel);

        session.begin_knife(self.view_id, &projection, (choices, self.pixels_per_point), first_cut)
    }

    pub fn begin_knife_from_variant(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        only_selected: bool,
        occlude_geometry: bool,
        waits_for_input: bool,
    ) -> bool {
        let Some(mut choices) = serde_defaults::<KnifeChoices>() else {
            return false;
        };

        choices.only_selected = only_selected;
        choices.use_occlude_geometry = occlude_geometry;

        self.begin_knife(session, choices, pixel, waits_for_input).is_ok()
    }

    pub fn knife_input(
        &self,
        session: &mut dyn ViewEngineSession,
        modal_item: &str,
        released: bool,
        pixel: Vec2,
    ) -> Result<KnifeOutcome, EngineSessionError> {
        let projection = self.view_projection();

        session.step_knife(self.view_id, &projection, (modal_item, released), pixel)
    }

    pub fn knife_named_input(&self, session: &mut dyn ViewEngineSession, name: &str, shift: bool, pixel: Vec2) -> bool {
        self.knife_input(session, name, shift, pixel).is_ok()
    }
}
