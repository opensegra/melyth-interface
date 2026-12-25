use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use melyth_engine_session::snapshot_reads::SnapshotReads;
use crate::ffi_host::melyth_engine::MelythEngine;

use melyth_interface::viewport_chrome::chrome_readings::{chrome_mode_of, chrome_object_kind_of};

pub fn chrome_inputs_digest(
    melyth: &mut MelythEngine,
    view: u32,
    active_tool: Option<&str>,
    owns_last_operation: bool,
) -> Option<u64> {
    let snapshot = melyth.engine.published_snapshot();
    let shown = melyth.views.get(&view)?;
    let read = [
        format!("{:?}", snapshot.project_revision()),
        format!("{:?}", snapshot.geometry_revision()),
        format!("{:?}", chrome_mode_of(&*snapshot)),
        format!("{:?}", chrome_object_kind_of(&*snapshot)),
        format!("{:?}", shown.chosen_shading),
        format!("{:?}", shown.scene_options.overlays),
        format!("{:?}", shown.camera),
        format!("{:?}", shown.is_through_camera()),
        format!("{:?}", shown.moves_camera_object()),
        format!("{:?}", shown.shows_statistics),
        format!("{:?}", shown.lock_settings().0),
        format!("{active_tool:?}"),
        format!("{owns_last_operation:?}"),
    ];
    let mut hasher = DefaultHasher::new();

    read.hash(&mut hasher);

    Some(hasher.finish())
}

#[cfg(test)]
mod tests {
    use melyth_actions::render_gpu_core::OrbitCamera;
    use melyth_actions::render_gpu_core_shading_pipelines::{ShadingKind, ViewShading};

    use super::*;

    fn digest_of(revision: u64, shading: &ViewShading, camera: &OrbitCamera, tool: Option<&str>) -> u64 {
        let read = (revision, format!("{shading:?}"), format!("{camera:?}"), tool.map(str::to_owned));
        let mut hasher = DefaultHasher::new();

        read.hash(&mut hasher);

        hasher.finish()
    }

    #[test]
    fn inputs_that_have_not_moved_read_as_the_same_digest() {
        let shading = ViewShading::default();
        let camera = OrbitCamera::default();

        assert_eq!(
            digest_of(7, &shading, &camera, Some("select_box")),
            digest_of(7, &shading, &camera, Some("select_box"))
        );
    }

    #[test]
    fn a_revision_a_tool_a_shading_or_a_camera_that_moved_reads_as_another_digest() {
        let shading = ViewShading::default();
        let camera = OrbitCamera::default();
        let held = digest_of(7, &shading, &camera, Some("select_box"));
        let rendered = ViewShading { kind: ShadingKind::Rendered, ..shading.clone() };
        let nearer = OrbitCamera { distance: camera.distance + 1.0, ..camera };

        assert_ne!(held, digest_of(8, &shading, &camera, Some("select_box")));
        assert_ne!(held, digest_of(7, &shading, &camera, Some("move")));
        assert_ne!(held, digest_of(7, &rendered, &camera, Some("select_box")));
        assert_ne!(held, digest_of(7, &shading, &nearer, Some("select_box")));
    }

    #[test]
    fn a_field_added_to_a_read_value_changes_its_digest_without_anyone_naming_it() {
        let camera = OrbitCamera::default();
        let lensed = OrbitCamera { lens_mm: camera.lens_mm + 10.0, ..camera };

        assert_ne!(
            digest_of(7, &ViewShading::default(), &camera, None),
            digest_of(7, &ViewShading::default(), &lensed, None)
        );
    }
}
