use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_screen::workspace::scripted_keys::ScriptedKeys;

use crate::host_events::modifiers_of;

const COMMAND_OR_CONTROL: usize = 0x0010_0000 | 0x0004_0000;
const AUXILIARY_CONTROL_BUTTONS_SUBTYPE: i16 = 8;
const AUXILIARY_KEY_DOWN_STATE: isize = 0x0A;

pub fn media_key_name(code: isize) -> Option<&'static str> {
    match code {
        16 => Some("media_play"),
        17 | 19 => Some("media_last"),
        18 | 20 => Some("media_first"),
        _ => None,
    }
}

pub fn media_key_events(subtype: i16, data1: isize) -> Vec<RegionEvent> {
    let code = (data1 >> 16) & 0xFFFF;
    let state = (data1 >> 8) & 0xFF;

    if subtype != AUXILIARY_CONTROL_BUTTONS_SUBTYPE || state != AUXILIARY_KEY_DOWN_STATE {
        return Vec::new();
    }

    media_key_name(code)
        .map(|key| RegionEvent::KeyPressed { key: key.to_owned(), modifiers: KeyModifiers::default() })
        .into_iter()
        .collect()
}

pub fn named_key(code: u16) -> Option<&'static str> {
    match code {
        18 => Some("1"),
        19 => Some("2"),
        20 => Some("3"),
        21 => Some("4"),
        22 => Some("6"),
        23 => Some("5"),
        24 => Some("="),
        25 => Some("9"),
        26 => Some("7"),
        27 => Some("-"),
        28 => Some("8"),
        29 => Some("0"),
        30 => Some("]"),
        33 => Some("["),
        36 => Some("return"),
        39 => Some("'"),
        41 => Some(";"),
        42 => Some("\\"),
        43 => Some(","),
        44 => Some("/"),
        47 => Some("."),
        76 => Some("enter"),
        48 => Some("tab"),
        50 => Some("`"),
        51 => Some("delete"),
        53 => Some("escape"),
        115 => Some("home"),
        116 => Some("page_up"),
        117 => Some("forward_delete"),
        119 => Some("end"),
        121 => Some("page_down"),
        123 => Some("left"),
        124 => Some("right"),
        125 => Some("down"),
        126 => Some("up"),
        _ => None,
    }
}

pub fn key_name(code: u16, unmodified: &str) -> Option<String> {
    if let Some(named) = named_key(code) {
        return Some(named.to_owned());
    }

    let typed = unmodified.chars().next()?;

    typed.is_control().then_some(()).map_or_else(|| Some(typed.to_lowercase().to_string()), |()| None)
}

pub fn types_text(code: u16, flags: usize, typed: &str) -> bool {
    named_key(code).is_none() && flags & COMMAND_OR_CONTROL == 0 && typed.chars().all(|letter| !letter.is_control())
}

pub fn key_events(code: u16, flags: usize, unmodified: &str, typed: &str) -> Vec<RegionEvent> {
    let mut events = Vec::new();

    if let Some(key) = key_name(code, unmodified) {
        let modifiers =
            KeyModifiers { numeric_pad: ScriptedKeys::KEYPAD_KEY_CODES.contains(&code), ..modifiers_of(flags) };

        events.push(RegionEvent::KeyPressed { key, modifiers });
    }

    if !typed.is_empty() && types_text(code, flags, typed) {
        events.push(RegionEvent::TextTyped { text: typed.to_owned() });
    }

    events
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_is_named_and_types_nothing() {
        assert_eq!(
            key_events(53, 0, "\u{1b}", "\u{1b}"),
            vec![RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: modifiers_of(0) }]
        );
    }

    #[test]
    fn a_letter_is_both_a_key_and_typed_text() {
        assert_eq!(
            key_events(2, 0, "d", "d"),
            vec![
                RegionEvent::KeyPressed { key: "d".to_owned(), modifiers: modifiers_of(0) },
                RegionEvent::TextTyped { text: "d".to_owned() },
            ]
        );
    }

    #[test]
    fn a_shifted_letter_keeps_its_lower_case_key_and_types_the_capital() {
        let events = key_events(2, 0x0002_0000, "D", "D");

        assert_eq!(events[0], RegionEvent::KeyPressed { key: "d".to_owned(), modifiers: modifiers_of(0x0002_0000) });
        assert_eq!(events[1], RegionEvent::TextTyped { text: "D".to_owned() });
    }

    #[test]
    fn a_command_shortcut_types_no_text() {
        assert_eq!(key_events(2, 0x0010_0000, "d", "d").len(), 1);
    }

    #[test]
    fn a_keypad_digit_is_marked_as_the_numeric_pad_and_a_row_digit_is_not() {
        let keypad = key_events(83, 0, "1", "1");
        let row = key_events(18, 0, "1", "1");

        assert_eq!(
            keypad[0],
            RegionEvent::KeyPressed {
                key: "1".to_owned(),
                modifiers: KeyModifiers { numeric_pad: true, ..KeyModifiers::default() }
            }
        );
        assert_eq!(row[0], RegionEvent::KeyPressed { key: "1".to_owned(), modifiers: KeyModifiers::default() });
    }

    #[test]
    fn the_system_s_play_previous_and_next_keys_are_the_media_keys_on_their_press_only() {
        let pressed = |code: isize| (code << 16) | (0x0A << 8);
        let released = |code: isize| (code << 16) | (0x0B << 8);

        assert_eq!(
            media_key_events(8, pressed(16)),
            vec![RegionEvent::KeyPressed { key: "media_play".to_owned(), modifiers: KeyModifiers::default() }]
        );
        assert_eq!(media_key_name(18), Some("media_first"));
        assert_eq!(media_key_name(17), Some("media_last"));
        assert!(media_key_events(8, released(16)).is_empty());
        assert!(media_key_events(7, pressed(16)).is_empty());
        assert!(media_key_events(8, pressed(0)).is_empty());
    }

    #[test]
    fn the_arrows_are_named() {
        assert_eq!(named_key(123), Some("left"));
        assert_eq!(named_key(126), Some("up"));
    }
}
