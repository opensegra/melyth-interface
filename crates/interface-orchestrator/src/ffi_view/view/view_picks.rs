use super::view_core::*;
use glam::Vec2;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::element::selection::MeshElement;
use melyth_engine_session::element_pick::ElementPick;
use melyth_engine_session::part_pick::PartPick;

use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn pick_part(&mut self, session: &mut dyn ViewEngineSession, pixel: (u32, u32)) -> Option<PartId> {
        self.sync(session);

        let reach = WIRE_REACH_POINTS * self.pixels_per_point;
        let pick = self.part_pick(pixel);

        if let Some(part) = session.wire_part_at(pick, reach) {
            return Some(part);
        }

        let mesh_index = self.viewport.pick_mesh(&self.gpu, &self.camera, pixel).ok().flatten()?;

        session.pickable_drawn_part(self.scene_options.overlays.viewer, mesh_index)
    }

    pub fn pick_part_cycling(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: (u32, u32),
        has_motion: bool,
    ) -> Option<PartId> {
        if has_motion && !self.shading.xray_active() {
            return self.pick_part(session, pixel);
        }

        let under = self.parts_at(session, pixel, false);

        session.part_cycled_after_active(&under)
    }

    pub fn parts_at(&mut self, session: &mut dyn ViewEngineSession, pixel: (u32, u32), by_origin: bool) -> Vec<PartId> {
        self.sync(session);

        let pick = self.part_pick(pixel);

        session.parts_at(pick, by_origin)
    }

    fn part_pick(&self, pixel: (u32, u32)) -> PartPick {
        PartPick {
            camera: self.camera,
            size_pixels: self.window.size(),
            centre_pixel: Vec2::new(pixel.0 as f32 + 0.5, pixel.1 as f32 + 0.5),
            pixels_per_point: self.pixels_per_point,
            extras_shown: self.scene_options.overlays.shows_extras(),
        }
    }

    pub fn pick_element(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: (u32, u32),
        click: Option<bool>,
    ) -> Option<(PartId, MeshElement)> {
        self.sync(session);

        let pick = ElementPick {
            projection: self.view_projection(),
            centre_pixel: Vec2::new(pixel.0 as f32 + 0.5, pixel.1 as f32 + 0.5),
            pixels_per_point: self.pixels_per_point,
            curve_handles: self.scene_options.overlays.curve_handles,
            xray: self.shading.xray_active(),
            click,
        };

        session.pick_element_seen_through(self.view_id, pick)
    }
}
