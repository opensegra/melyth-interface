use std::collections::HashMap;
use std::sync::LazyLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ScriptedKey {
    pub characters: String,
    pub key_code: u16,
}

pub struct ScriptedKeys;

const NAMED: [(&str, u32, u16); 43] = [
    ("escape", 0x1B, 53),
    ("return", 0x0D, 36),
    ("enter", 0x03, 76),
    ("tab", 0x09, 48),
    ("space", 0x20, 49),
    ("delete", 0x7F, 51),
    ("forward_delete", 0xF728, 117),
    ("up", 0xF700, 126),
    ("down", 0xF701, 125),
    ("left", 0xF702, 123),
    ("right", 0xF703, 124),
    ("home", 0xF729, 115),
    ("end", 0xF72B, 119),
    ("page_up", 0xF72C, 116),
    ("page_down", 0xF72D, 121),
    ("f1", 0xF704, 122),
    ("f2", 0xF705, 120),
    ("f3", 0xF706, 99),
    ("f4", 0xF707, 118),
    ("f5", 0xF708, 96),
    ("f6", 0xF709, 97),
    ("f7", 0xF70A, 98),
    ("f8", 0xF70B, 100),
    ("f9", 0xF70C, 101),
    ("f10", 0xF70D, 109),
    ("f11", 0xF70E, 103),
    ("f12", 0xF70F, 111),
    ("numpad_plus", '+' as u32, 69),
    ("numpad_minus", '-' as u32, 78),
    ("numpad_asterisk", '*' as u32, 67),
    ("numpad_slash", '/' as u32, 75),
    ("numpad_period", '.' as u32, 65),
    ("numpad_equal", '=' as u32, 81),
    ("numpad_0", '0' as u32, 82),
    ("numpad_1", '1' as u32, 83),
    ("numpad_2", '2' as u32, 84),
    ("numpad_3", '3' as u32, 85),
    ("numpad_4", '4' as u32, 86),
    ("numpad_5", '5' as u32, 87),
    ("numpad_6", '6' as u32, 88),
    ("numpad_7", '7' as u32, 89),
    ("numpad_8", '8' as u32, 91),
    ("numpad_9", '9' as u32, 92),
];

const ANSI_KEY_CODES: [(char, u16); 47] = [
    ('a', 0),
    ('s', 1),
    ('d', 2),
    ('f', 3),
    ('h', 4),
    ('g', 5),
    ('z', 6),
    ('x', 7),
    ('c', 8),
    ('v', 9),
    ('b', 11),
    ('q', 12),
    ('w', 13),
    ('e', 14),
    ('r', 15),
    ('y', 16),
    ('t', 17),
    ('1', 18),
    ('2', 19),
    ('3', 20),
    ('4', 21),
    ('6', 22),
    ('5', 23),
    ('=', 24),
    ('9', 25),
    ('7', 26),
    ('-', 27),
    ('8', 28),
    ('0', 29),
    (']', 30),
    ('o', 31),
    ('u', 32),
    ('[', 33),
    ('i', 34),
    ('p', 35),
    ('l', 37),
    ('j', 38),
    ('\'', 39),
    ('k', 40),
    (';', 41),
    ('\\', 42),
    (',', 43),
    ('/', 44),
    ('n', 45),
    ('m', 46),
    ('.', 47),
    ('`', 50),
];

impl ScriptedKeys {
    pub const KEYPAD_KEY_CODES: [u16; 16] = [65, 67, 69, 75, 78, 81, 82, 83, 84, 85, 86, 87, 88, 89, 91, 92];

    pub fn typed(name: &str) -> Option<ScriptedKey> {
        static NAMED_MAP: LazyLock<HashMap<&'static str, (u32, u16)>> =
            LazyLock::new(|| NAMED.iter().map(|(named, scalar, key_code)| (*named, (*scalar, *key_code))).collect());
        static ANSI_MAP: LazyLock<HashMap<char, u16>> = LazyLock::new(|| ANSI_KEY_CODES.iter().copied().collect());

        let lowered = name.to_lowercase();

        if let Some(&(scalar, key_code)) = NAMED_MAP.get(lowered.as_str()) {
            return Some(ScriptedKey { characters: Self::string(scalar), key_code });
        }

        let mut characters = lowered.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else { return None };

        let key_code = ANSI_MAP.get(&character).copied().unwrap_or(0);

        Some(ScriptedKey { characters: lowered, key_code })
    }

    fn string(scalar: u32) -> String {
        char::from_u32(scalar).map_or_else(|| " ".to_owned(), |character| character.to_string())
    }
}
