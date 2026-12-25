use melyth_engine_session::snapshot_reads::SnapshotReads;
use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_engine_view::view_core::area_view_settings::LocalCameraSettings;

use crate::interface_orchestrator::view_operators::{ViewOperator, ViewOperatorPlace};

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::VIEW3D_VIEW_LOCK_CLEAR, choice: "", run: cleared_view_lock },
    ViewOperator { id: OperatorId::VIEW3D_VIEW_LOCK_TO_ACTIVE, choice: "", run: locked_view_to_active },
    ViewOperator { id: OperatorId::VIEW3D_TOGGLE_MATCAP_FLIP, choice: "", run: flipped_matcap },
    ViewOperator { id: OperatorId::VIEW3D_OBJECT_AS_CAMERA, choice: "", run: looked_through_active },
    ViewOperator { id: OperatorId::VIEW3D_CAMERA_TO_VIEW, choice: "", run: moved_camera_to_view },
];

fn cleared_view_lock(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut cleared = false;

    melyth.with_session(place.view, |view, _| {
        let rotation = view.lock.rotation;

        view.set_camera_lock(false);
        view.set_lock(None, false, rotation);
        cleared = true;
    });

    cleared
}

fn locked_view_to_active(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut locked = false;
    let active = melyth.engine.published_snapshot().active_part();

    melyth.with_session(place.view, |view, session| {
        let rotation = view.lock.rotation;

        view.set_camera_lock(false);
        view.set_lock(active, false, rotation);
        view.follow_lock(session);
        locked = true;
    });

    locked
}

fn flipped_matcap(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut flipped = false;

    melyth.with_session(place.view, |view, _| {
        let mut shading = view.chosen_shading.clone();

        shading.matcap_flipped = !shading.matcap_flipped;
        view.set_shading(shading);
        flipped = true;
    });

    flipped
}

fn looked_through_active(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut looked = false;
    let active = melyth.engine.published_snapshot().active_part();

    melyth.with_session(place.view, |view, session| {
        let Some(active) = active else {
            looked = true;
            return;
        };

        if view.local_camera_settings.is_on {
            view.set_local_camera_settings(LocalCameraSettings { is_on: true, camera_id: Some(active.0) });
        } else if session.set_scene_camera(active).is_err() {
            return;
        }

        looked = view.is_through_camera() || view.toggle_camera_view(session, true);
    });

    looked
}

fn moved_camera_to_view(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let mut moved = false;

    melyth.with_session(place.view, |view, session| {
        let local = view.local_camera_settings.shown_camera().map(PartId);
        let scene = session.scene_camera();
        let Some(camera) = local.or(scene) else { return };

        let own = view.settled_camera();

        if session.place_camera_at_view(camera, (own.eye(), own.rotation)).is_err() {
            return;
        }

        moved = view.is_through_camera() || view.toggle_camera_view(session, false);
    });

    moved
}

#[cfg(test)]
mod tests {
    use crate::interface_orchestrator::view_operator_table::find_view_operator;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn view_lock_rows_resolve_their_operator_ids() {
        for id in [
            OperatorId::VIEW3D_VIEW_LOCK_CLEAR,
            OperatorId::VIEW3D_VIEW_LOCK_TO_ACTIVE,
            OperatorId::VIEW3D_TOGGLE_MATCAP_FLIP,
            OperatorId::VIEW3D_OBJECT_AS_CAMERA,
            OperatorId::VIEW3D_CAMERA_TO_VIEW,
        ] {
            assert!(find_view_operator(id.idname()).is_some(), "missing {}", id.idname());
        }
    }
}
