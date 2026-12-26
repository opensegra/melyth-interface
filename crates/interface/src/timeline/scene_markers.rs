use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::rigging::anim_data_scene_timing::SceneTiming;
use melyth_action_values::rigging::timeline_marker::TimelineMarker;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::animation_editors::animation_snapshot::{MarkerCamera, MarkerFlag};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SceneMarkers {
    pub marks: Vec<MarkerFlag>,
    pub locked: bool,
}

pub fn marker_flag_of(engine: &dyn SnapshotReads, marker: &TimelineMarker) -> MarkerFlag {
    let camera = marker.camera.and_then(|camera| {
        let name = engine.data_block_name(DataBlockKey { kind: DataBlockKind::Object, id: camera.0 })?;
        let renders = !engine.object_row_facts(camera).is_some_and(|facts| facts.is_disabled_in_renders);

        Some(MarkerCamera { name, renders })
    });

    MarkerFlag { name: marker.name.clone(), frame: marker.frame, selected: marker.selected, camera }
}

pub fn scene_markers_of(engine: &dyn SnapshotReads, timing: &SceneTiming) -> SceneMarkers {
    SceneMarkers {
        marks: timing.markers.iter().map(|marker| marker_flag_of(engine, marker)).collect(),
        locked: timing.markers_locked,
    }
}
