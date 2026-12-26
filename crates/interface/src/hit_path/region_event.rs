use crate::fields::panel_field::PanelField;
use crate::hit_path::drag_payload::DragPayload;
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::hosted_key::HostedPopoverOpening;
use crate::popup::popup_identity::PopupIdentity;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LogicalPointerButton {
    Primary,
    Secondary,
    Middle,
    Back,
    Forward,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyModifiers {
    pub shift: bool,
    pub control: bool,
    pub option: bool,
    pub command: bool,
    pub numeric_pad: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RegionEvent {
    PointerMoved { point: RegionPoint, modifiers: KeyModifiers },
    PointerPressed { point: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers, clicks: u8 },
    PointerReleased { point: RegionPoint, button: LogicalPointerButton, modifiers: KeyModifiers },
    PointerLeft,
    Scrolled { point: RegionPoint, delta_x_points: f32, delta_y_points: f32 },
    ModifiedScroll { point: RegionPoint, delta_x_points: f32, delta_y_points: f32, modifiers: KeyModifiers },
    Magnified { point: RegionPoint, scale_delta: f32 },
    ColourChosen { control_id: String, colour: Rgba },
    KeyPressed { key: String, modifiers: KeyModifiers },
    TextTyped { text: String },
    Resized { width_points: f32, height_points: f32, pixels_per_point: f32 },
    MenuChosen { control_id: String, choice: MenuChoice },
    MenuDismissed { control_id: String },
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CursorShape {
    #[default]
    Arrow,
    Text,
    HorizontalResize,
    VerticalResize,
    Hand,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RegionCommand {
    SetProperty {
        field: PanelField,
        value: ShownValue,
        gesture: Option<u64>,
    },
    RunOperator {
        operation: crate::hit_path::pressed_operation::PressedOperation,
    },
    TogglePanel {
        id: String,
    },
    ToggleRegion {
        region: String,
    },
    OpenMenu {
        control_id: String,
        options: Vec<ChoiceOption>,
        below: PointRect,
    },
    OpenRecordedMenu {
        menu: String,
        below: PointRect,
    },
    OpenOperationMenu {
        control_id: String,
        choices: Vec<OperationChoice>,
        below: PointRect,
    },
    OpenButtonContextMenu {
        choices: Vec<OperationChoice>,
        below: PointRect,
    },
    OpenIconGrid {
        control_id: String,
        options: Vec<ChoiceOption>,
        pictures: Vec<u64>,
        chosen: Option<String>,
        below: PointRect,
    },
    StartTextEditing {
        control_id: String,
    },
    EndTextEditing,
    OpenPopup {
        popup: PopupIdentity,
        anchor: PointRect,
    },
    OpenHostedPopover {
        popover: HostedPopoverOpening,
        below: PointRect,
    },
    StartDrag {
        payload: DragPayload,
        from: PointRect,
    },
    ResizeRegion {
        height_points: f32,
    },
    OpenColourPicker {
        control_id: String,
        colour: Rgba,
        has_alpha: bool,
        below: PointRect,
    },
}

impl RegionCommand {
    pub fn run_operation(&self) -> Option<&PressedOperation> {
        match self {
            RegionCommand::RunOperator { operation } => Some(operation),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionReply {
    pub redraw: bool,
    pub cursor: CursorShape,
    pub tooltip: Option<String>,
    pub commands: Vec<RegionCommand>,
    pub hides_cursor: bool,
}
