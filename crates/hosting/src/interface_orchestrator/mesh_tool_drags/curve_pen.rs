use std::sync::atomic::{AtomicU64, Ordering};

use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

static NEXT_CURVE_PEN_GESTURE: AtomicU64 = AtomicU64::new(7_000_000);

pub fn began_curve_draw(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_curve_draw(session, (pixel, 1.0), (false, false)).is_ok();
    });

    began
}

pub fn began_curves_draw(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_curve_draw(session, (pixel, 1.0), (true, false)).is_ok();
    });

    began
}

pub fn began_curve_pen(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let gesture = NEXT_CURVE_PEN_GESTURE.fetch_add(1, Ordering::Relaxed);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_curve_pen_default(session, pixel, gesture);
    });

    began
}

pub fn began_curves_pen(melyth: &mut MelythEngine, place: ViewOperatorPlace, _variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let gesture = NEXT_CURVE_PEN_GESTURE.fetch_add(1, Ordering::Relaxed);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_curves_pen_default(session, pixel, gesture);
    });

    began
}
