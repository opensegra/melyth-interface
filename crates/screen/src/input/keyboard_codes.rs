use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const ESCAPE_KEY_CODE: u16 = 53;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct KeyboardCodes {
    pub escape: u16,
}

pub fn keyboard_codes() -> KeyboardCodes {
    KeyboardCodes { escape: ESCAPE_KEY_CODE }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_is_the_key_code_the_window_listens_for() {
        assert_eq!(keyboard_codes().escape, 53);
    }
}
