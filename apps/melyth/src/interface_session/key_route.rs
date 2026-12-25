use melyth_actions::keymap::pressed_binding::PressedBinding;
use serde_json::Value;

use super::twin_digest_replies::{KeyRouteReading, reading_value};

pub struct KeyRoute {
    keymap: String,
    operation: String,
    outcome: &'static str,
}

impl KeyRoute {
    pub fn of(pressed: &PressedBinding, outcome: &'static str) -> Self {
        Self { keymap: pressed.keymap.clone(), operation: pressed.operation.clone(), outcome }
    }

    pub fn unbound(matched: usize) -> Self {
        let outcome = if matched == 0 { "no binding" } else { "no binding polls" };

        Self { keymap: String::new(), operation: String::new(), outcome }
    }

    pub fn reading(&self) -> Value {
        reading_value(&KeyRouteReading { keymap: &self.keymap, operation: &self.operation, outcome: self.outcome })
    }
}
