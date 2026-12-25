use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::header_bars::{BarField, BarOperation};
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::{BarWidth, RowLook};
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use crate::viewport_chrome::chrome_header_rows::{ChromePress, chrome_pressed};
use crate::viewport_chrome::curves_tool_header::size_edit_button_after;
use crate::viewport_chrome::header_button_widths::{
    icon_toggle_width_points, number_text_pad_points, swatch_width_points,
};
use crate::viewport_chrome::header_transform_controls::flip_command;
use crate::viewport_chrome::last_operation_fields::{AXIS_NAMES, FieldControl, OperationField};
use crate::viewport_chrome::last_operation_layout::{FieldForm, HEADLESS_FLAG, write_field};
use crate::viewport_chrome::setting_path::SettingChange;
use crate::viewport_chrome::tool_header_layout::{
    HEADER_PATHS, SELECT_MODE_KEY, tool_header_axis_path, tool_header_fields, tool_header_path, tool_header_values,
};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popup_kind::{TOOL_HEADER_PANEL_ID, TOOL_HEADER_POPUP, ViewportPopup};
use crate::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;

pub const MIRROR_AXIS_SCALE_X: f32 = 0.6;
const SELECT_MODE_ICONS: [(&str, &str); 5] = [
    ("set", "SELECT_SET"),
    ("add", "SELECT_EXTEND"),
    ("subtract", "SELECT_SUBTRACT"),
    ("difference", "SELECT_DIFFERENCE"),
    ("intersect", "SELECT_INTERSECT"),
];

#[derive(Default)]
pub struct HeaderSettings {
    pub operations: Vec<BarOperation>,
    pub values: HashMap<String, ShownValue>,
}

impl HeaderSettings {
    fn press(&mut self, operation: BarOperation) {
        self.operations.push(operation);
    }

    fn field(&mut self, field: BarField, shown: ShownValue) {
        self.values.insert(field.path.clone(), shown);
        self.operations.push(BarOperation::Choice { field });
    }
}

pub fn aligned(operations: Vec<BarOperation>) -> BarOperation {
    BarOperation::Each { operations }
}

fn label_of_choice(options: &[(&str, &str)], listed: Option<&Vec<ChoiceOption>>, current: &str) -> String {
    if let Some(found) = listed.and_then(|listed| listed.iter().find(|option| option.identifier == current)) {
        return found.label.clone();
    }

    options
        .iter()
        .find(|(identifier, _)| *identifier == current)
        .map_or_else(|| current.to_owned(), |(_, label)| (*label).to_owned())
}

fn summary_of(snapshot: &ViewportChromeSnapshot, field: &OperationField, shown: &ShownValue, label: &str) -> String {
    let path = tool_header_path(field.key);
    let value_text = match (&field.control, shown) {
        (FieldControl::Choice { options } | FieldControl::Listed { options }, ShownValue::Choice(current)) => {
            label_of_choice(options, snapshot.panels.choices.get(&path), current)
        }
        (_, ShownValue::Whole(whole)) => whole.to_string(),
        (FieldControl::Degrees { .. }, ShownValue::Real(real)) => format!("{real:.0}°"),
        (_, ShownValue::Real(real)) => format!("{real:.3}"),
        _ => String::new(),
    };

    if label.is_empty() { value_text } else { format!("{label}: {value_text}") }
}

fn summary_pressed(key: &str, text: &str) -> BarOperation {
    let opening = ChromeCommand::OpenMenu {
        menu: ChromeMenu::Popover(ViewportPopup::Table(TOOL_HEADER_POPUP)),
        options: Vec::new(),
        opener: Some(key.to_owned()),
    };

    chrome_pressed(ChromePress {
        operation: opening.into(),
        label: Some(text),
        icon: None,
        tooltip: TOOL_HEADER_POPUP.title,
        look: RowLook::PLAIN.flat().with_arrow().menu(),
    })
}

pub struct HeaderFlag<'flag> {
    pub label: &'flag str,
    pub tooltip: &'flag str,
    pub icon: Option<&'flag str>,
    pub on: bool,
    pub operation: PressedOperation,
    pub width_points: Option<f32>,
    pub scale_x: Option<f32>,
}

pub fn flag_pressed(flag: HeaderFlag<'_>) -> BarOperation {
    let sized = match flag.width_points {
        Some(width_points) => RowLook::points(width_points),
        None => RowLook::PLAIN,
    };
    let look = match flag.scale_x {
        Some(scale_x) => sized.scaled_x(scale_x),
        None => sized,
    };

    chrome_pressed(ChromePress {
        operation: flag.operation,
        label: Some(if flag.icon.is_some() { "" } else { flag.label }),
        icon: flag.icon,
        tooltip: flag.tooltip,
        look: look.pressed(flag.on),
    })
}

fn icon_flag(label: &str, icon: Option<&str>, on: bool, operation: PressedOperation) -> BarOperation {
    flag_pressed(HeaderFlag {
        label,
        tooltip: label,
        icon,
        on,
        operation,
        width_points: Some(icon_toggle_width_points()),
        scale_x: None,
    })
}

fn select_modes(field: &OperationField, current: &str) -> Option<BarOperation> {
    static MODE_ICON_MAP: LazyLock<HashMap<&'static str, &'static str>> =
        LazyLock::new(|| SELECT_MODE_ICONS.iter().copied().collect());

    let FieldControl::Choice { options } = &field.control else { return None };

    let modes = options
        .iter()
        .map(|(identifier, label)| {
            let change = SettingChange::new(&tool_header_path(field.key), ShownValue::Choice((*identifier).to_owned()));

            icon_flag(label, MODE_ICON_MAP.get(identifier).copied(), current == *identifier, change.into())
        })
        .collect();

    Some(aligned(modes))
}

fn axes(field: &OperationField, values: &HashMap<String, ShownValue>) -> BarOperation {
    let toggles = AXIS_NAMES
        .iter()
        .enumerate()
        .map(|(axis, name)| {
            let path = tool_header_axis_path(field.key, axis);
            let on = matches!(values.get(&path), Some(ShownValue::Flag(true)));

            flag_pressed(HeaderFlag {
                label: name,
                tooltip: field.label,
                icon: None,
                on,
                operation: SettingChange::new(&path, ShownValue::Flag(!on)).into(),
                width_points: None,
                scale_x: Some(MIRROR_AXIS_SCALE_X),
            })
        })
        .collect();

    aligned(toggles)
}

fn expanded_choice(path: &str, options: &[ChoiceOption], current: &str) -> BarOperation {
    let choices = options
        .iter()
        .map(|option| {
            let change = SettingChange::new(path, ShownValue::Choice(option.identifier.clone()));

            flag_pressed(HeaderFlag {
                label: &option.label,
                tooltip: &option.label,
                icon: option.icon.as_deref(),
                on: option.identifier == current,
                operation: change.into(),
                width_points: option.icon.as_ref().map(|_| icon_toggle_width_points()),
                scale_x: None,
            })
        })
        .collect();

    aligned(choices)
}

fn is_number_control(control: &PropertyControl) -> bool {
    matches!(control, PropertyControl::Number { .. } | PropertyControl::Slider { .. })
}

fn number_look() -> RowLook {
    RowLook::PLAIN.least(BarWidth::Points(number_text_pad_points()))
}

fn bound_field(path: &str, label: &str, control: &PropertyControl, look: RowLook) -> BarField {
    BarField {
        label: Some(label.to_owned()),
        control: Some(control.clone()),
        look: Some(look),
        ..BarField::bound(path)
    }
}

fn live_setting(settings: &mut HeaderSettings, snapshot: &ViewportChromeSnapshot, row: &LiveHeaderRow) {
    let shown = snapshot.panels.value(&row.path);

    match (&row.control, shown) {
        (PropertyControl::Toggle, _) => settings.press(flag_pressed(HeaderFlag {
            label: &row.label,
            tooltip: &row.label,
            icon: row.icon.as_deref(),
            on: matches!(shown, ShownValue::Flag(true)),
            operation: flip_command(snapshot, &row.path).into(),
            width_points: None,
            scale_x: None,
        })),
        (PropertyControl::Choice { options, expanded: true }, ShownValue::Choice(current)) => {
            settings.press(expanded_choice(&row.path, options, current));
        }
        (PropertyControl::Colour { .. }, ShownValue::Reals(_)) => settings
            .field(bound_field(&row.path, "", &row.control, RowLook::points(swatch_width_points())), shown.clone()),
        (PropertyControl::Choice { options, .. }, ShownValue::Choice(current)) => {
            let text = options
                .iter()
                .find(|option| option.identifier == *current)
                .map_or_else(|| current.clone(), |option| option.label.clone());

            settings.press(summary_pressed(&row.path, &text));
        }
        (control, ShownValue::Real(_) | ShownValue::Whole(_)) if is_number_control(control) => {
            let bound = bound_field(&row.path, &row.label, control, number_look());

            settings.field(BarField { enabled: row.enabled, ..bound }, shown.clone());
        }
        _ => {
            let value_text = match &shown {
                ShownValue::Real(real) => format!("{real:.3}"),
                ShownValue::Whole(whole) => whole.to_string(),
                ShownValue::Choice(choice) | ShownValue::Text(choice) => choice.clone(),
                _ => String::new(),
            };
            let text = if row.label.is_empty() { value_text } else { format!("{}: {value_text}", row.label) };

            settings.press(summary_pressed(&row.path, &text));
        }
    }
}

fn loaded_number(snapshot: &ViewportChromeSnapshot, field: &OperationField, label: &str) -> Option<BarField> {
    let mut form = FieldForm::new(TOOL_HEADER_PANEL_ID, "", HEADLESS_FLAG);

    write_field(&mut form, snapshot, field, label, &HEADER_PATHS, 0);

    let panel = form.panel()?;

    panel.body.iter().find_map(|row| match row {
        PanelRow::Property { field: path, label, control, .. } if is_number_control(control) => {
            Some(bound_field(path.path(), label, control, number_look()))
        }
        _ => None,
    })
}

fn number_setting(
    settings: &mut HeaderSettings,
    snapshot: &ViewportChromeSnapshot,
    field: &OperationField,
    values: &HashMap<String, ShownValue>,
    label: &str,
) {
    let loaded = loaded_number(snapshot, field, label).and_then(|bound| {
        values.get(&bound.path).filter(|shown| is_number_value(shown)).cloned().map(|shown| (bound, shown))
    });

    match loaded {
        Some((bound, shown)) => settings.field(bound, shown),
        None => {
            let shown = values.get(&tool_header_path(field.key)).cloned().unwrap_or(ShownValue::Missing);

            settings.press(summary_pressed(field.key, &summary_of(snapshot, field, &shown, label)));
        }
    }
}

fn is_number_value(shown: &ShownValue) -> bool {
    matches!(shown, ShownValue::Real(_) | ShownValue::Whole(_))
}

pub fn live_tool_settings(snapshot: &ViewportChromeSnapshot) -> HeaderSettings {
    let mut settings = HeaderSettings::default();

    for row in &snapshot.panels.tool_header.live_rows {
        live_setting(&mut settings, snapshot, row);
        settings.operations.extend(size_edit_button_after(&row.path));
    }

    settings
}

pub fn active_tool_settings(snapshot: &ViewportChromeSnapshot) -> HeaderSettings {
    let mut settings = HeaderSettings::default();
    let values = tool_header_values(snapshot);
    let path_of = |key: &str| tool_header_path(key);

    for field in tool_header_fields(snapshot) {
        if !field.is_shown(&values, path_of) || !field.is_enabled(&values, path_of) {
            continue;
        }

        let path = tool_header_path(field.key);
        let shown = values.get(&path).cloned().unwrap_or(ShownValue::Missing);
        let label = field.shown_label(&values, path_of);

        match (&field.control, &shown) {
            (FieldControl::Choice { .. }, ShownValue::Choice(current)) if field.key == SELECT_MODE_KEY => {
                settings.operations.extend(select_modes(field, current));
            }
            (FieldControl::Toggle, ShownValue::Flag(on)) => settings.press(flag_pressed(HeaderFlag {
                label,
                tooltip: label,
                icon: None,
                on: *on,
                operation: SettingChange::new(&path, ShownValue::Flag(!on)).into(),
                width_points: None,
                scale_x: None,
            })),
            (FieldControl::Axes, _) => settings.press(axes(field, &values)),
            (FieldControl::Number { .. } | FieldControl::Whole { .. } | FieldControl::Degrees { .. }, _) => {
                number_setting(&mut settings, snapshot, field, &values, label);
            }
            (
                FieldControl::Note { .. }
                | FieldControl::Flags { .. }
                | FieldControl::Vector { .. }
                | FieldControl::Text,
                _,
            ) => {}
            _ => settings.press(summary_pressed(field.key, &summary_of(snapshot, field, &shown, label))),
        }
    }

    settings
}

#[cfg(test)]
mod tests {
    use crate::layout::shown_value_text::write_shown_number_text;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;

    #[test]
    fn a_pixel_size_reads_in_pixels_not_as_its_unit_token() {
        let mut text = String::new();

        write_shown_number_text(&mut text, &ShownValue::Real(100.0), 0, Some("PIXEL_DIAMETER"));

        assert_eq!(text, "100 px");
    }
}
