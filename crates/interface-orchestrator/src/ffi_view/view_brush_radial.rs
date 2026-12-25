use glam::Vec2;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_engine_session::brush_radial::BrushRadialStart;
use melyth_engine_session::radial_control::RadialControlTarget;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::renderer_core_viewport_new::renderer::{MarkerShape, ScreenMarker, ToolOverlay};

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

const RING_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.9];
const RING_DEPTH_METRES: f32 = 1.0;

pub fn radial_target_of(names: impl Fn(ChoiceWord) -> bool) -> Option<RadialControlTarget> {
    if names(ChoiceWord::Strength) {
        return Some(RadialControlTarget::Strength);
    }
    if names(ChoiceWord::Size) {
        return Some(RadialControlTarget::Size);
    }
    if names(ChoiceWord::Weight) {
        return Some(RadialControlTarget::Weight);
    }
    if names(ChoiceWord::TextureSlot) && names(ChoiceWord::Angle) {
        return Some(RadialControlTarget::TextureAngle);
    }

    (names(ChoiceWord::MaskTextureSlot) && names(ChoiceWord::Angle)).then_some(RadialControlTarget::MaskTextureAngle)
}

impl View {
    pub fn begin_brush_radial(
        &mut self,
        session: &mut dyn ViewEngineSession,
        target: RadialControlTarget,
        pixel: Vec2,
        gesture: u64,
    ) -> bool {
        let start = BrushRadialStart { target, pixel, pixels_per_point: self.pixels_per_point, gesture };

        if !session.begin_brush_radial(self.view_id, start) {
            return false;
        }

        self.sync(session);

        true
    }

    pub fn has_modal_brush_radial(&self, session: &dyn ViewEngineSession) -> bool {
        session.shown_brush_radial(self.view_id).is_some()
    }

    pub fn follow_brush_radial(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        slow: bool,
        snapping: bool,
    ) -> bool {
        session.follow_brush_radial(self.view_id, pixel, (slow, snapping))
    }

    pub fn cancel_brush_radial(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        session.cancel_brush_radial(self.view_id)
    }

    pub fn confirm_brush_radial(&mut self, session: &mut dyn ViewEngineSession) -> bool {
        session.confirm_brush_radial(self.view_id)
    }

    pub fn brush_radial_overlay(&self, session: &dyn ViewEngineSession, view: &ViewProjection) -> Option<ToolOverlay> {
        let shown = session.shown_brush_radial(self.view_id)?;
        let (origin, direction) = view.pixel_ray(shown.center_pixel);
        let ring = ScreenMarker {
            center: origin + direction * RING_DEPTH_METRES,
            radius_points: shown.radius_points,
            shape: MarkerShape::Ring { dashes: 0 },
            color: RING_COLOR,
        };

        Some(ToolOverlay { front_markers: vec![ring], ..ToolOverlay::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row_names(row: &str) -> impl Fn(ChoiceWord) -> bool + '_ {
        move |word| row.split('.').any(|part| ChoiceWord::parse_word(part) == Some(word))
    }

    #[test]
    fn each_keymap_row_reads_its_primary_property_as_the_target() {
        let weight = "tool_settings.weight_paint.brush.cursor_color_add.tool_settings.weight_paint.brush.weight.tool_settings.weight_paint.unified_paint_settings.weight.tool_settings.weight_paint.brush.tool_settings.weight_paint.brush.texture_slot.angle.tool_settings.weight_paint.unified_paint_settings.use_unified_weight";
        let angle = "tool_settings.vertex_paint.brush.cursor_color_add.tool_settings.vertex_paint.brush.texture_slot.angle.tool_settings.vertex_paint.unified_paint_settings.color";
        let mask_angle = "tool_settings.image_paint.brush.mask_texture_slot.angle.tool_settings.image_paint.brush.mask_texture_slot.angle";
        let strength = "tool_settings.sculpt.brush.strength.tool_settings.sculpt.brush.texture_slot.angle";
        let size = "tool_settings.sculpt.brush.size.tool_settings.sculpt.brush.texture_slot.angle";

        assert_eq!(radial_target_of(row_names(strength)), Some(RadialControlTarget::Strength));
        assert_eq!(radial_target_of(row_names(size)), Some(RadialControlTarget::Size));
        assert_eq!(radial_target_of(row_names(weight)), Some(RadialControlTarget::Weight));
        assert_eq!(radial_target_of(row_names(angle)), Some(RadialControlTarget::TextureAngle));
        assert_eq!(radial_target_of(row_names(mask_angle)), Some(RadialControlTarget::MaskTextureAngle));
        assert_eq!(radial_target_of(row_names("tool_settings.sculpt")), None);
    }
}
