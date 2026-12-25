use melyth_action_values::document::running_work_ids::JobKind;
use melyth_action_values::grease_pencil::image::data::ImageType;
use melyth_operators::jobs_core::jobs::JobStatus;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_preset_core::scene_rendering::rendered_size;
use melyth_action_values::preference_values::interface_preferences::RenderDisplay;

const WINDOW_MARGIN_POINTS: [f32; 2] = [30.0, 60.0];
const SMALLEST_WINDOW_PIXELS: [f32; 2] = [320.0, 256.0];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RenderViewFacts {
    pub display: RenderDisplay,
    pub image: u64,
    pub size_pixels: [u32; 2],
    pub rendering: bool,
}

impl RenderViewFacts {
    pub fn of_engine(engine: &EngineSnapshot) -> Option<Self> {
        let project = engine.project();
        let image = project.images().iter().find(|image| image.image_type == ImageType::RenderResult)?;

        Some(Self {
            display: RenderDisplay::chosen(&engine.animation_area().defaults),
            image: image.id.0,
            size_pixels: rendered_size(project.active_scene()?),
            rendering: engine
                .job_summaries()
                .iter()
                .any(|job| job.kind == JobKind::Render && matches!(job.status, JobStatus::Running | JobStatus::Queued)),
        })
    }

    pub fn window_points(&self, pixels_per_point: f32) -> [f32; 2] {
        std::array::from_fn(|axis| {
            let wanted_pixels = self.size_pixels[axis] as f32 + WINDOW_MARGIN_POINTS[axis] * pixels_per_point;

            wanted_pixels.max(SMALLEST_WINDOW_PIXELS[axis]) / pixels_per_point
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_holds_the_render_and_never_gets_tiny() {
        let facts =
            |size_pixels| RenderViewFacts { display: RenderDisplay::Window, image: 1, size_pixels, rendering: false };

        assert_eq!(facts([1920, 1080]).window_points(2.0), [990.0, 600.0]);
        assert_eq!(facts([16, 16]).window_points(2.0), [160.0, 128.0]);
    }
}
