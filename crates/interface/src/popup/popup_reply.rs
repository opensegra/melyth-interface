use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::popup_geometry::PopupPlacement;
use crate::popup::popup_spec::PopupContent;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PopupId(pub u32);

#[derive(Clone, Debug, PartialEq)]
pub enum PickedValue {
    Pressed,
    Flag(bool),
    Choice(String),
    Operation(ChoiceMenuOperation),
    Number(f64),
    Released,
    Text(String),
    Colour([f32; 4]),
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupPick {
    pub control_id: String,
    pub picked: PickedValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PopupChoice {
    pub popup: PopupId,
    pub control_id: String,
    pub picked: PickedValue,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChildPopupRequest {
    pub owner_control: String,
    pub anchor: PointRect,
    pub placement: PopupPlacement,
    pub content: PopupContent,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionPopupReply {
    pub redraw: bool,
    pub closes: bool,
    pub picks: Vec<PopupPick>,
    pub opens_child: Option<ChildPopupRequest>,
    pub closes_children: bool,
    pub tooltip: Option<String>,
}

impl RegionPopupReply {
    pub fn picked(control_id: impl Into<String>, picked: PickedValue, closes: bool) -> Self {
        Self {
            redraw: true,
            closes,
            picks: vec![PopupPick { control_id: control_id.into(), picked }],
            ..Self::default()
        }
    }

    pub fn closing() -> Self {
        Self { redraw: true, closes: true, ..Self::default() }
    }

    pub fn redrawn(redraw: bool) -> Self {
        Self { redraw, ..Self::default() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct StackReply {
    pub redraw: bool,
    pub consumed: bool,
    pub opened: Vec<PopupId>,
    pub closed: Vec<PopupId>,
    pub choices: Vec<PopupChoice>,
    pub operations: Vec<PressedOperation>,
    pub tooltip: Option<String>,
    pub frame: Option<PointRect>,
    pub animating: bool,
}
