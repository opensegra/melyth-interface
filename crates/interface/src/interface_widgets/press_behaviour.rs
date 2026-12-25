use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::region_event::KeyModifiers;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

pub const ID_POINTER_CLEAR_ELEMENT: u8 = 1;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PressBehaviour<'hits> {
    FlipOnRelease { field: &'hits PanelField, flag: bool },
    RunOnRelease { operation: &'hits crate::hit_path::pressed_operation::PressedOperation },
    DragNumber,
    DragColour,
    PickColour { current: &'hits ShownValue },
    EditText,
    ClearOnRelease { field: &'hits PanelField },
    OpenMenu { options: &'hits [ChoiceOption] },
    OpenOperationMenu { choices: &'hits [OperationChoice] },
    OpenIconGrid { options: &'hits [ChoiceOption], pictures: &'hits [u64], chosen: Option<&'hits str> },
    SetChoice { field: &'hits PanelField, identifier: &'hits str },
    TogglePanel { panel_id: &'hits str },
    DragArea { control_id: &'hits str },
    Ignore,
}

pub fn classify_press(target: &HitTarget, modifiers: KeyModifiers) -> PressBehaviour<'_> {
    if !target.enabled {
        return PressBehaviour::Ignore;
    }

    match &target.action {
        HitAction::RunOperator { operation } => PressBehaviour::RunOnRelease { operation },
        HitAction::ChooseOperation { choices } => PressBehaviour::OpenOperationMenu { choices },
        HitAction::TogglePanel { id } => PressBehaviour::TogglePanel { panel_id: id },
        HitAction::Scroll | HitAction::ShowTooltip => PressBehaviour::Ignore,
        HitAction::DragArea { control_id } => PressBehaviour::DragArea { control_id },
        HitAction::SetProperty { field, control, current, element } => {
            classify_property_press(target.kind, field, control, current, *element, modifiers)
        }
    }
}

fn classify_property_press<'hits>(
    kind: WidgetKind,
    field: &'hits PanelField,
    control: &'hits PropertyControl,
    current: &'hits ShownValue,
    element: Option<u8>,
    modifiers: KeyModifiers,
) -> PressBehaviour<'hits> {
    match control {
        PropertyControl::Toggle => match current {
            ShownValue::Flag(flag) => PressBehaviour::FlipOnRelease { field, flag: *flag },
            _ => PressBehaviour::Ignore,
        },
        PropertyControl::Number { .. } | PropertyControl::Slider { .. } | PropertyControl::Vector { .. }
            if modifiers.control =>
        {
            PressBehaviour::EditText
        }
        PropertyControl::Number { .. } | PropertyControl::Slider { .. } | PropertyControl::Vector { .. } => {
            PressBehaviour::DragNumber
        }
        PropertyControl::Text => PressBehaviour::EditText,
        PropertyControl::Search { options } if options.is_empty() => PressBehaviour::EditText,
        PropertyControl::IdPointer { .. } if element == Some(ID_POINTER_CLEAR_ELEMENT) => {
            PressBehaviour::ClearOnRelease { field }
        }
        PropertyControl::IdPointer { .. } => PressBehaviour::EditText,
        PropertyControl::ChoiceGrid { options, .. } => {
            let chosen =
                element.and_then(|index| options.get(usize::from(index))).filter(|option| option.arrives.is_none());

            chosen.map_or(PressBehaviour::Ignore, |option| PressBehaviour::SetChoice {
                field,
                identifier: &option.identifier,
            })
        }
        PropertyControl::Choice { options, expanded } if *expanded || kind == WidgetKind::Tab => {
            let chosen =
                element.and_then(|index| options.get(usize::from(index))).filter(|option| option.arrives.is_none());
            chosen.map_or(PressBehaviour::Ignore, |option| PressBehaviour::SetChoice {
                field,
                identifier: &option.identifier,
            })
        }
        PropertyControl::IconView { options, pictures } => PressBehaviour::OpenIconGrid {
            options,
            pictures,
            chosen: match current {
                ShownValue::Choice(chosen) | ShownValue::Text(chosen) => Some(chosen),
                _ => None,
            },
        },
        PropertyControl::Choice { options, .. } | PropertyControl::Search { options } => {
            PressBehaviour::OpenMenu { options }
        }
        PropertyControl::Colour { .. } => PressBehaviour::Ignore,
        PropertyControl::ColourWheel => PressBehaviour::DragColour,
        PropertyControl::PaletteSwatch { .. } if modifiers.control => PressBehaviour::PickColour { current },
        PropertyControl::PaletteSwatch { .. } => PressBehaviour::FlipOnRelease { field, flag: false },
    }
}
