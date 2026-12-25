use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_engine_session::animation_area_engine_requests::AnimationAreaEngineRequest;

pub fn answer_area_request(melyth: &mut MelythEngine, request: AnimationAreaEngineRequest) -> bool {
    melyth.engine.answer_animation_area_request(request).is_ok()
}
