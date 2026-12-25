pub const SHORTCUT_PREFIX: &str = "Shortcut: ";
pub const SHORTCUT_CYCLE_PREFIX: &str = "Shortcut Cycle: ";
pub const VALUE_PREFIX: &str = "Value: ";
pub const RADIANS_PREFIX: &str = "Radians: ";
pub const EXPRESSION_PREFIX: &str = "Expression: ";
pub const PYTHON_PREFIX: &str = "Python: ";
pub const DISABLED_PREFIX: &str = "Disabled: ";
pub const LIBRARY_PREFIX: &str = "Library: ";
pub const BUILT_IN_ASSET_PREFIX: &str = "Built-in Asset: ";
pub const MANY_WITH_SHIFT: &str = "(Shift-Click/Drag to select multiple)";
pub const ENUM_LABEL_SEPARATOR: &str = ": ";
pub const FULL_STOP: &str = ".";
pub const BULLET: &str = "\u{2022}";

const TERMINAL_PUNCTUATION: [char; 34] = [
    '\u{002E}', '\u{2024}', '\u{FE52}', '\u{FF0E}', '\u{0021}', '\u{003F}', '\u{0589}', '\u{061F}', '\u{06D4}',
    '\u{0964}', '\u{0965}', '\u{104A}', '\u{104B}', '\u{1362}', '\u{1367}', '\u{1368}', '\u{17D4}', '\u{17D5}',
    '\u{203C}', '\u{203D}', '\u{2047}', '\u{2048}', '\u{2049}', '\u{3002}', '\u{A9C8}', '\u{A9C9}', '\u{FE12}',
    '\u{FE15}', '\u{FE16}', '\u{FE56}', '\u{FE57}', '\u{FF01}', '\u{FF1F}', '\u{FF61}',
];

pub fn ends_a_sentence(text: &str) -> bool {
    text.chars().next_back().is_some_and(|last| TERMINAL_PUNCTUATION.contains(&last))
}

pub fn with_full_stop(text: &str) -> String {
    if text.is_empty() || ends_a_sentence(text) || text.contains(BULLET) {
        return text.to_owned();
    }

    format!("{text}{FULL_STOP}")
}

pub fn with_prefix(prefix: &str, text: &str) -> String {
    format!("{prefix}{text}")
}
