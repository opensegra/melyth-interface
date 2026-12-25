use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetId};
use crate::hit_path::region_event::RegionCommand;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface_draw::property_units::DisplayUnit;

use crate::interface_widgets::shown_number::{
    format_number_for_editing, format_shown_for_editing, read_shown_number, replace_shown_number,
};
use crate::interface_widgets::widget_error::WidgetError;

#[derive(Clone, Debug, PartialEq)]
pub struct EditedField {
    pub widget: WidgetId,
    pub control_id: String,
    pub rect: PointRect,
    pub field: PanelField,
    pub control: PropertyControl,
    pub current: ShownValue,
    pub element: Option<u8>,
}

impl EditedField {
    pub fn from_target(target: &HitTarget) -> Option<Self> {
        let HitAction::SetProperty { field, control, current, element } = &target.action else {
            return None;
        };

        let editable = matches!(
            control,
            PropertyControl::Number { .. }
                | PropertyControl::Slider { .. }
                | PropertyControl::Vector { .. }
                | PropertyControl::Text
                | PropertyControl::IdPointer { .. }
        );
        if !editable {
            return None;
        }

        Some(Self {
            widget: target.widget,
            control_id: target.control_id.clone(),
            rect: target.rect,
            field: field.clone(),
            control: control.clone(),
            current: current.clone(),
            element: *element,
        })
    }

    pub fn format_starting_text(&self) -> Option<String> {
        let unit = self.display_unit();
        if matches!(self.current, ShownValue::Real(_)) && unit != DisplayUnit::Plain {
            let number = read_shown_number(&self.current, self.element)?;

            return Some(format_number_for_editing(unit.editing_number(number)));
        }

        format_shown_for_editing(&self.current, self.element)
            .or_else(|| matches!(self.current, ShownValue::Missing).then(String::new))
    }

    fn display_unit(&self) -> DisplayUnit<'_> {
        match &self.control {
            PropertyControl::Number { unit, .. } => DisplayUnit::of_token(unit.as_deref()),
            _ => DisplayUnit::Plain,
        }
    }

    pub fn build_commit_command(&self, text: &str) -> Result<RegionCommand, WidgetError> {
        let shown = self.parse_edited_text(text)?;

        Ok(RegionCommand::SetProperty { field: self.field.clone(), value: shown, gesture: None })
    }

    fn parse_edited_text(&self, text: &str) -> Result<ShownValue, WidgetError> {
        let (minimum, maximum) = match &self.control {
            PropertyControl::Text | PropertyControl::IdPointer { .. } => {
                return Ok(ShownValue::Text(text.to_owned()));
            }
            PropertyControl::Number { minimum, maximum, .. }
            | PropertyControl::Slider { minimum, maximum, .. }
            | PropertyControl::Vector { minimum, maximum, .. } => (*minimum, *maximum),
            _ => return Err(WidgetError::NotEditableAsText),
        };

        let parsed =
            self.display_unit().typed_number(text).ok_or_else(|| WidgetError::NotANumber { text: text.to_owned() })?;
        if !parsed.is_finite() {
            return Err(WidgetError::NotANumber { text: text.to_owned() });
        }

        let clamped = parsed.clamp(minimum.min(maximum), maximum.max(minimum));

        Ok(replace_shown_number(&self.current, self.element, clamped))
    }
}
