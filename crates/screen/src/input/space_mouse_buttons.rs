use std::collections::HashMap;
use std::sync::LazyLock;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "A 3D mouse button, by the NDOF button it reports.")]
pub enum SpaceMouseButton {
    Menu,
    Fit,
    Top,
    Left,
    Right,
    Front,
    Bottom,
    Back,
    RollClockwise,
    RollCounterClockwise,
    Iso1,
    Iso2,
    Button1,
    Button2,
    Button3,
    Button4,
    Button5,
    Button6,
    Button7,
    Button8,
    Button9,
    Button10,
    Escape,
    Alt,
    Shift,
    Control,
    Rotate,
    PanZoom,
    Dominant,
    Plus,
    Minus,
    SpinClockwise,
    SpinCounterClockwise,
    TiltClockwise,
    TiltCounterClockwise,
    Enter,
    Delete,
    Tab,
    Space,
}

static SEQUENTIAL_CODES: LazyLock<HashMap<SpaceMouseButton, i64>> =
    LazyLock::new(|| SEQUENTIAL.iter().enumerate().map(|(index, button)| (*button, index as i64 + 1)).collect());

impl SpaceMouseButton {
    pub fn code(self) -> i64 {
        match self {
            Self::Tab => 175,
            Self::Space => 176,
            listed => SEQUENTIAL_CODES.get(&listed).copied().unwrap_or(0),
        }
    }
}

const SEQUENTIAL: [SpaceMouseButton; 37] = [
    SpaceMouseButton::Menu,
    SpaceMouseButton::Fit,
    SpaceMouseButton::Top,
    SpaceMouseButton::Left,
    SpaceMouseButton::Right,
    SpaceMouseButton::Front,
    SpaceMouseButton::Bottom,
    SpaceMouseButton::Back,
    SpaceMouseButton::RollClockwise,
    SpaceMouseButton::RollCounterClockwise,
    SpaceMouseButton::Iso1,
    SpaceMouseButton::Iso2,
    SpaceMouseButton::Button1,
    SpaceMouseButton::Button2,
    SpaceMouseButton::Button3,
    SpaceMouseButton::Button4,
    SpaceMouseButton::Button5,
    SpaceMouseButton::Button6,
    SpaceMouseButton::Button7,
    SpaceMouseButton::Button8,
    SpaceMouseButton::Button9,
    SpaceMouseButton::Button10,
    SpaceMouseButton::Escape,
    SpaceMouseButton::Alt,
    SpaceMouseButton::Shift,
    SpaceMouseButton::Control,
    SpaceMouseButton::Rotate,
    SpaceMouseButton::PanZoom,
    SpaceMouseButton::Dominant,
    SpaceMouseButton::Plus,
    SpaceMouseButton::Minus,
    SpaceMouseButton::SpinClockwise,
    SpaceMouseButton::SpinCounterClockwise,
    SpaceMouseButton::TiltClockwise,
    SpaceMouseButton::TiltCounterClockwise,
    SpaceMouseButton::Enter,
    SpaceMouseButton::Delete,
];

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
#[schemars(description = "Which 3D mouse model is connected, by its vendor and product id.")]
pub enum SpaceMouseDevice {
    #[default]
    Unknown,
    Navigator,
    Explorer,
    PilotPro,
    MousePro,
    MouseWireless,
    MouseProWireless,
    Enterprise,
    Pilot,
    Other,
}

const SHARED_MAP: [Option<SpaceMouseButton>; 31] = [
    Some(SpaceMouseButton::Menu),
    Some(SpaceMouseButton::Fit),
    Some(SpaceMouseButton::Top),
    Some(SpaceMouseButton::Left),
    Some(SpaceMouseButton::Right),
    Some(SpaceMouseButton::Front),
    Some(SpaceMouseButton::Bottom),
    Some(SpaceMouseButton::Back),
    Some(SpaceMouseButton::RollClockwise),
    Some(SpaceMouseButton::RollCounterClockwise),
    Some(SpaceMouseButton::Iso1),
    Some(SpaceMouseButton::Iso2),
    Some(SpaceMouseButton::Button1),
    Some(SpaceMouseButton::Button2),
    Some(SpaceMouseButton::Button3),
    Some(SpaceMouseButton::Button4),
    Some(SpaceMouseButton::Button5),
    Some(SpaceMouseButton::Button6),
    Some(SpaceMouseButton::Button7),
    Some(SpaceMouseButton::Button8),
    Some(SpaceMouseButton::Button9),
    Some(SpaceMouseButton::Button10),
    Some(SpaceMouseButton::Escape),
    Some(SpaceMouseButton::Alt),
    Some(SpaceMouseButton::Shift),
    Some(SpaceMouseButton::Control),
    Some(SpaceMouseButton::Rotate),
    Some(SpaceMouseButton::PanZoom),
    Some(SpaceMouseButton::Dominant),
    Some(SpaceMouseButton::Plus),
    Some(SpaceMouseButton::Minus),
];

const EXPLORER_MAP: [Option<SpaceMouseButton>; 15] = [
    Some(SpaceMouseButton::Button1),
    Some(SpaceMouseButton::Button2),
    Some(SpaceMouseButton::Top),
    Some(SpaceMouseButton::Left),
    Some(SpaceMouseButton::Right),
    Some(SpaceMouseButton::Front),
    Some(SpaceMouseButton::Escape),
    Some(SpaceMouseButton::Alt),
    Some(SpaceMouseButton::Shift),
    Some(SpaceMouseButton::Control),
    Some(SpaceMouseButton::Fit),
    Some(SpaceMouseButton::Menu),
    Some(SpaceMouseButton::Plus),
    Some(SpaceMouseButton::Minus),
    Some(SpaceMouseButton::Rotate),
];

const PILOT_MAP: [Option<SpaceMouseButton>; 21] = [
    Some(SpaceMouseButton::Button1),
    Some(SpaceMouseButton::Button2),
    Some(SpaceMouseButton::Button3),
    Some(SpaceMouseButton::Button4),
    Some(SpaceMouseButton::Button5),
    Some(SpaceMouseButton::Button6),
    Some(SpaceMouseButton::Top),
    Some(SpaceMouseButton::Left),
    Some(SpaceMouseButton::Right),
    Some(SpaceMouseButton::Front),
    Some(SpaceMouseButton::Escape),
    Some(SpaceMouseButton::Alt),
    Some(SpaceMouseButton::Shift),
    Some(SpaceMouseButton::Control),
    Some(SpaceMouseButton::Fit),
    Some(SpaceMouseButton::Menu),
    Some(SpaceMouseButton::Plus),
    Some(SpaceMouseButton::Minus),
    Some(SpaceMouseButton::Dominant),
    Some(SpaceMouseButton::Rotate),
    None,
];

const GENERIC_MAP: [Option<SpaceMouseButton>; 9] = [
    Some(SpaceMouseButton::Button1),
    Some(SpaceMouseButton::Button2),
    Some(SpaceMouseButton::Button3),
    Some(SpaceMouseButton::Button4),
    Some(SpaceMouseButton::Button5),
    Some(SpaceMouseButton::Button6),
    Some(SpaceMouseButton::Button7),
    Some(SpaceMouseButton::Button8),
    Some(SpaceMouseButton::Button9),
];

const LOGITECH: u16 = 0x046D;
const CONNEXION: u16 = 0x256F;
const PRO_BUTTON_MASK: u32 = 0x07C0_F137;

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(
    description = "A 3D mouse's buttons: the device, its button map and count, the mask of buttons it reports and the buttons held."
)]
pub struct SpaceMouseButtons {
    pub device: SpaceMouseDevice,
    pub map: Vec<Option<SpaceMouseButton>>,
    pub count: usize,
    pub mask: u32,
    pub held: u32,
}

impl Default for SpaceMouseButtons {
    fn default() -> Self {
        SpaceMouseButtons {
            device: SpaceMouseDevice::Unknown,
            map: GENERIC_MAP.to_vec(),
            count: GENERIC_MAP.len(),
            mask: 0,
            held: 0,
        }
    }
}

impl SpaceMouseButtons {
    pub fn uses_bitmask(&self) -> bool {
        matches!(
            self.device,
            SpaceMouseDevice::Navigator
                | SpaceMouseDevice::Explorer
                | SpaceMouseDevice::PilotPro
                | SpaceMouseDevice::MousePro
                | SpaceMouseDevice::MouseWireless
                | SpaceMouseDevice::MouseProWireless
                | SpaceMouseDevice::Pilot
        )
    }

    pub fn identify(&mut self, vendor: u16, product: u16) {
        let generic = SpaceMouseButtons::default();
        let (device, map, count, mask): (SpaceMouseDevice, Vec<Option<SpaceMouseButton>>, usize, u32) =
            match (vendor, product) {
                (LOGITECH, 0xC626 | 0xC628) => (SpaceMouseDevice::Navigator, SHARED_MAP.to_vec(), 2, 0),
                (LOGITECH, 0xC627) => (SpaceMouseDevice::Explorer, EXPLORER_MAP.to_vec(), 15, 0),
                (LOGITECH, 0xC629) => (SpaceMouseDevice::PilotPro, SHARED_MAP.to_vec(), 31, 0),
                (LOGITECH, 0xC62B) => (SpaceMouseDevice::MousePro, SHARED_MAP.to_vec(), 27, PRO_BUTTON_MASK),
                (LOGITECH, 0xC625) => (SpaceMouseDevice::Pilot, PILOT_MAP.to_vec(), 21, 0),
                (LOGITECH, 0xC621) => (SpaceMouseDevice::Other, generic.map, 12, 0),
                (LOGITECH, 0xC623) => (SpaceMouseDevice::Other, generic.map, 8, 0),
                (CONNEXION, 0xC62E | 0xC62F | 0xC658) => (SpaceMouseDevice::MouseWireless, SHARED_MAP.to_vec(), 2, 0),
                (CONNEXION, 0xC631 | 0xC632 | 0xC638 | 0xC652) => {
                    (SpaceMouseDevice::MouseProWireless, SHARED_MAP.to_vec(), 27, PRO_BUTTON_MASK)
                }
                (CONNEXION, 0xC633 | 0xC664 | 0xC668 | 0xC665) => {
                    (SpaceMouseDevice::Enterprise, generic.map, generic.count, 0)
                }
                _ => (SpaceMouseDevice::Unknown, generic.map, generic.count, 0),
            };

        self.device = device;
        self.map = map;
        self.count = count;
        self.mask = if mask != 0 {
            mask
        } else if count >= 32 {
            u32::MAX
        } else {
            (1u32 << count) - 1
        };
    }

    pub fn changes(&mut self, bits: u32) -> Vec<(SpaceMouseButton, bool)> {
        if !self.uses_bitmask() {
            return Vec::new();
        }

        let pressed = bits & self.mask;
        let changed = self.held ^ pressed;

        self.held = pressed;

        (0..self.count.min(self.map.len()))
            .filter(|index| changed & (1 << index) != 0)
            .filter_map(|index| {
                let button = self.map.get(index).copied().flatten()?;

                Some((button, pressed & (1 << index) != 0))
            })
            .collect()
    }
}
