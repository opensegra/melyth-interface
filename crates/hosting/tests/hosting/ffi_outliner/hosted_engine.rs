use melyth_application::engine_host::hosted_engine_of;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_operators::select_core::engine::engine_core::Engine;

pub fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the host holds no engine"))
}
