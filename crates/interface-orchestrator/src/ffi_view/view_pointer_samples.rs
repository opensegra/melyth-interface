use glam::Vec2;
use melyth_action_values::sculpt_paint::sculpt_choices::FaceSetVisibilityChange;
use melyth_actions::actions_paint::PaintAction;
use melyth_actions::operator_ids::Action;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn change_face_set_visibility_at(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        mode: FaceSetVisibilityChange,
    ) -> bool {
        self.sync(session);

        session.change_face_set_visibility_at(self.view_projection(), pixel, mode)
    }

    pub fn sample_color_at(&mut self, session: &mut dyn ViewEngineSession, pixel: Vec2, merged: bool) -> bool {
        self.sync(session);

        let action = Action::Paint(PaintAction::SampleColor {
            points: vec![[pixel.x, pixel.y]],
            merged,
            palette: false,
            width: None,
            height: None,
            look: None,
            orthographic: None,
            frame: None,
        });

        session.apply_stroke_action(self.view_projection(), action)
    }
}
