use std::sync::atomic::{AtomicU64, Ordering};

use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

static NEXT_NORMALS_GESTURE: AtomicU64 = AtomicU64::new(6_000_000);

pub fn began_point_normals(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let gesture = NEXT_NORMALS_GESTURE.fetch_add(1, Ordering::Relaxed);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_point_normals(session, gesture);
    });

    began
}
