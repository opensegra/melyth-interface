use glam::Vec2;
use melyth_action_values::rigging::render_region::RenderRegion;
use melyth_actions::render_gpu_core_shading_pipelines::ShadingKind;
use melyth_render::renderer_core_viewport_new::renderer::RegionFractions;

use crate::ffi_view::view::view_core::View;
use melyth_render::view_engine_session::ViewEngineSession;

impl View {
    pub fn set_render_region_used(&mut self, used: bool) {
        self.render_region.use_border = used;
    }

    pub fn render_border(&mut self, first_pixel: Vec2, second_pixel: Vec2) -> Option<RenderRegion> {
        let size = self.size_pixels().max(Vec2::ONE);
        let to_ndc = |pixel: Vec2| Vec2::new(pixel.x / size.x * 2.0 - 1.0, 1.0 - pixel.y / size.y * 2.0);

        if let Some(frame) = self.shown_frame() {
            let extent = (frame.high - frame.low).max(Vec2::splat(1e-6));
            let fraction = |pixel: Vec2| ((to_ndc(pixel) - frame.low) / extent).to_array();

            return Some(RenderRegion::of_box(fraction(first_pixel), fraction(second_pixel)));
        }

        let fraction = |pixel: Vec2| [pixel.x / size.x, 1.0 - pixel.y / size.y];

        self.render_region = RenderRegion::of_box(fraction(first_pixel), fraction(second_pixel));

        None
    }

    pub fn clear_render_border(&mut self) -> bool {
        if self.shown_frame().is_some() {
            return true;
        }

        self.render_region = RenderRegion::default();

        false
    }

    pub fn shown_render_region(&self, session: &dyn ViewEngineSession) -> Option<RegionFractions> {
        if !matches!(self.shading.kind, ShadingKind::Material | ShadingKind::Rendered) {
            return None;
        }

        let Some(frame) = self.shown_frame() else {
            let region = self.render_region;

            return region.use_border.then(|| RegionFractions {
                top_left: Vec2::new(region.min[0], 1.0 - region.max[1]),
                bottom_right: Vec2::new(region.max[0], 1.0 - region.min[1]),
            });
        };

        let region = session.active_scene_render_region().filter(|region| region.use_border)?;
        let at = |fraction: [f32; 2]| {
            let ndc = frame.low + Vec2::from_array(fraction) * (frame.high - frame.low);

            Vec2::new((ndc.x + 1.0) / 2.0, (1.0 - ndc.y) / 2.0)
        };
        let (low, high) = (at(region.min), at(region.max));

        Some(RegionFractions { top_left: Vec2::new(low.x, high.y), bottom_right: Vec2::new(high.x, low.y) })
    }
}
