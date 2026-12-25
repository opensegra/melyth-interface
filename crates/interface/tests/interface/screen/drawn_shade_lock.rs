use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

static SHADE_CHANGES: OnceLock<Mutex<()>> = OnceLock::new();

pub fn hold_the_drawn_shade() -> MutexGuard<'static, ()> {
    SHADE_CHANGES.get_or_init(|| Mutex::new(())).lock().unwrap_or_else(PoisonError::into_inner)
}
