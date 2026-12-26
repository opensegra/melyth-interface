use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::collapsed_menus_icon::COLLAPSED_MENUS_ICON;
use crate::panels::header_menu::HeaderMenu;
use crate::panels::panel_definition::{PanelDefinition, PanelsById};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_tables::{panel_of_tab, panels_of_tab, tab_of_panel};
use crate::panels::recorded_tables::{RecordedRowKind, recorded_menu};
use crate::panels::row_look::{BarWidth, RowLook};
use crate::panels::shown_condition::Condition;

const HEADER_BAR_FAMILY: &str = "bar";
const NEW_WIDTH_UNITS: f32 = 6.0;
const MENUS_REGION: &str = "menus";
const ICON_KEY_SEPARATOR: char = '@';
const OPEN_PART: &str = "open";
const EDIT_MODE_PARTS: [&str; 3] = ["VERTEXSEL", "EDGESEL", "FACESEL"];
const IMAGE_LAYER_PARTS: [&str; 4] = ["slot", "layer", "pass", "view"];
pub const DRAWN_LABEL_KEY: &str = "label";
const NAMED_LABEL_MARK: char = '@';

pub fn header_bar_tab(space: &str, region: &str) -> String {
    format!("{HEADER_BAR_FAMILY}.{space}.{region}")
}

pub fn header_bar(space: &str, region: &str) -> Option<&'static PanelDefinition> {
    panels_of_tab(&header_bar_tab(space, region)).first()
}

pub fn header_menus_bar(space: &str, menu: &str) -> Option<&'static PanelDefinition> {
    panel_of_tab(&header_bar_tab(space, MENUS_REGION), menu)
}

pub fn icon_keyed(control_id: &str, icon: &str) -> String {
    format!("{control_id}{ICON_KEY_SEPARATOR}{icon}")
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BarField {
    pub path: String,
    pub label: Option<String>,
    pub icon: Option<String>,
    pub options: Option<Vec<ChoiceOption>>,
    pub tooltip: Option<String>,
    pub control: Option<PropertyControl>,
    pub look: Option<RowLook>,
    pub enabled: bool,
}

impl BarField {
    pub fn bound(path: impl Into<String>) -> BarField {
        BarField { path: path.into(), enabled: true, ..BarField::default() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum BarOperation {
    Pressed {
        operation: PressedOperation,
        icon: Option<String>,
        tooltip: String,
        look: Option<RowLook>,
        label: Option<String>,
        enabled: bool,
    },
    Options {
        tooltip: String,
        options: Vec<ChoiceOption>,
        enabled: bool,
    },
    Choice {
        field: BarField,
    },
    Each {
        operations: Vec<BarOperation>,
    },
    Drawn {
        rows: Vec<PanelRow>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeldBlock {
    pub name_path: String,
    pub name_width_points: f32,
    pub fake_user_path: String,
    pub fake_user: bool,
    pub copy: PressedOperation,
    pub unlink: PressedOperation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BarDataBlock {
    pub browse_path: String,
    pub browse_icon: String,
    pub candidates: Vec<ChoiceOption>,
    pub enabled: bool,
    pub held: Option<HeldBlock>,
    pub new: PressedOperation,
    pub new_tooltip: String,
    pub new_enabled: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct BarValues<'bar> {
    pub editor_icon: &'bar str,
    pub read: &'bar HashMap<String, ShownValue>,
    pub states: &'bar PanelStateContext,
    pub fields: &'bar HashMap<String, BarField>,
    pub operations: &'bar HashMap<String, BarOperation>,
    pub data_blocks: &'bar HashMap<String, BarDataBlock>,
}

pub fn header_bar_rows(space: &str, region: &str, values: &BarValues<'_>) -> Vec<PanelRow> {
    let Some(bar) = header_bar(space, region) else { return Vec::new() };

    let resolving = Resolving { space, values: *values };

    vec![PanelRow::Bar { children: resolved_rows(&bar.body, &resolving) }]
}

pub fn bound_panel_rows(rows: &[PanelRow], values: &BarValues<'_>) -> Vec<PanelRow> {
    resolved_rows(rows, &Resolving { space: "", values: *values })
}

pub fn bound_popover_panels(panel_id: &str, values: &BarValues<'_>) -> Vec<PanelDefinition> {
    let Some(tab) = tab_of_panel(panel_id) else { return Vec::new() };

    let panels = panels_of_tab(tab);
    let by_id = PanelsById::of(panels);

    panels
        .iter()
        .filter(|panel| by_id.shows(panel, &[panel_id]))
        .map(|panel| PanelDefinition {
            hides_header: panel.id == panel_id,
            header: bound_panel_rows(&panel.header, values),
            body: bound_panel_rows(&panel.body, values),
            ..panel.clone()
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Resolving<'bar> {
    space: &'bar str,
    values: BarValues<'bar>,
}

fn resolved_rows(rows: &[PanelRow], resolving: &Resolving<'_>) -> Vec<PanelRow> {
    rows.iter().flat_map(|row| resolved_row(row, resolving)).collect()
}

fn holds(condition: &Condition, values: &BarValues<'_>) -> bool {
    condition.is_met(values.read, values.states)
}

fn kept_when_filled(children: Vec<PanelRow>, rebuilt: impl FnOnce(Vec<PanelRow>) -> PanelRow) -> Vec<PanelRow> {
    if children.is_empty() {
        return Vec::new();
    }

    vec![rebuilt(children)]
}

fn resolved_row(row: &PanelRow, resolving: &Resolving<'_>) -> Vec<PanelRow> {
    let values = &resolving.values;

    match row {
        PanelRow::Shown { condition, children } if holds(condition, values) => resolved_rows(children, resolving),
        PanelRow::Shown { .. } => Vec::new(),
        PanelRow::ActiveWhen { condition, children } => {
            let shown = resolved_rows(children, resolving);

            if holds(condition, values) {
                return shown;
            }

            kept_when_filled(shown, |children| PanelRow::Inactive { children })
        }
        PanelRow::EnabledWhen { condition, children } => {
            let shown = resolved_rows(children, resolving);

            if holds(condition, values) {
                return shown;
            }

            shown.into_iter().map(|row| enabled_row(row, false)).collect()
        }
        PanelRow::Row { children, aligned } => kept_when_filled(resolved_rows(children, resolving), |children| {
            PanelRow::Row { children, aligned: *aligned }
        }),
        PanelRow::Column { children, aligned, heading } => {
            kept_when_filled(resolved_rows(children, resolving), |children| PanelRow::Column {
                children,
                aligned: *aligned,
                heading: heading.clone(),
            })
        }
        PanelRow::Boxed { children } => {
            kept_when_filled(resolved_rows(children, resolving), |children| PanelRow::Boxed { children })
        }
        PanelRow::Presented { look, children } => kept_when_filled(resolved_rows(children, resolving), |children| {
            PanelRow::Presented { look: *look, children }
        }),
        PanelRow::Tooltip { text, children } => kept_when_filled(resolved_rows(children, resolving), |children| {
            PanelRow::Tooltip { text: text.clone(), children }
        }),
        PanelRow::Property { field, label, control, icon, enabled } => {
            let recorded = RecordedProperty { field, label, control, icon: icon.as_deref(), enabled: *enabled };

            bound_property(&recorded, values)
        }
        PanelRow::Operator { operation, label, icon, enabled } => {
            bound_operation(operation, label, icon.as_deref(), *enabled, resolving)
        }
        PanelRow::Label { text, icon } if text.is_empty() => {
            vec![drawn_label(DRAWN_LABEL_KEY, icon.as_deref(), values)]
        }
        PanelRow::Label { text, icon } if text.starts_with(NAMED_LABEL_MARK) => {
            vec![drawn_label(text.trim_start_matches(NAMED_LABEL_MARK), icon.as_deref(), values)]
        }
        other => vec![other.clone()],
    }
}

fn drawn_label(key: &str, icon: Option<&str>, values: &BarValues<'_>) -> PanelRow {
    let text = match values.read.get(key) {
        Some(ShownValue::Text(shown)) => shown.clone(),
        _ => String::new(),
    };

    PanelRow::Label { text, icon: icon.map(str::to_owned) }
}

struct RecordedProperty<'row> {
    field: &'row PanelField,
    label: &'row str,
    control: &'row PropertyControl,
    icon: Option<&'row str>,
    enabled: bool,
}

fn bound_property(recorded: &RecordedProperty<'_>, values: &BarValues<'_>) -> Vec<PanelRow> {
    if let Some(operation) = values.operations.get(recorded.field.path()) {
        return pressed_rows(operation, recorded.label, recorded.enabled);
    }

    let Some(bound) = values.fields.get(recorded.field.path()) else {
        return vec![PanelRow::Property {
            field: recorded.field.clone(),
            label: recorded.label.to_owned(),
            control: recorded.control.clone(),
            icon: recorded.icon.map(str::to_owned),
            enabled: false,
        }];
    };

    vec![field_row(bound, recorded.control, recorded.label, recorded.icon, recorded.enabled)]
}

pub fn field_row(
    bound: &BarField,
    control: &PropertyControl,
    label: &str,
    icon: Option<&str>,
    enabled: bool,
) -> PanelRow {
    let control = bound.control.as_ref().unwrap_or(control);
    let control = match (control, &bound.options) {
        (PropertyControl::Choice { expanded, .. }, Some(options)) => {
            PropertyControl::Choice { options: options.clone(), expanded: *expanded }
        }
        (_, Some(options)) => PropertyControl::Choice { options: options.clone(), expanded: false },
        (control, None) => control.clone(),
    };
    let property = PanelRow::Property {
        field: PanelField::of(bound.path.clone()),
        label: bound.label.clone().unwrap_or_else(|| label.to_owned()),
        control,
        icon: bound.icon.clone().or_else(|| icon.map(str::to_owned)),
        enabled: enabled && bound.enabled,
    };

    let described = match &bound.tooltip {
        Some(text) => tooltip_row(text, property),
        None => property,
    };

    match bound.look {
        Some(look) => presented_row(look, described),
        None => described,
    }
}

fn pressed_rows(operation: &BarOperation, label: &str, enabled: bool) -> Vec<PanelRow> {
    match operation {
        BarOperation::Each { operations } => operations.iter().map(|each| pressed_row(each, label, enabled)).collect(),
        BarOperation::Drawn { rows } => rows.iter().map(|row| enabled_row(row.clone(), enabled)).collect(),
        single => vec![pressed_row(single, label, enabled)],
    }
}

fn pressed_row(operation: &BarOperation, label: &str, enabled: bool) -> PanelRow {
    match operation {
        BarOperation::Pressed { operation, icon, tooltip, look, label: shown_label, enabled: offered } => {
            let pressed = operation_row(operation.clone(), shown_label.as_deref().unwrap_or(label), icon.as_deref());
            let described = match tooltip.is_empty() {
                true => pressed,
                false => tooltip_row(tooltip, pressed),
            };
            let shown = match look {
                Some(look) => presented_row(*look, described),
                None => described,
            };

            enabled_row(shown, enabled && *offered)
        }
        BarOperation::Options { tooltip, options, enabled: offered } => {
            enabled_row(tooltip_row(tooltip, choice_menu_row("", "", options.clone(), None)), enabled && *offered)
        }
        BarOperation::Choice { field } => {
            field_row(field, &PropertyControl::Choice { options: Vec::new(), expanded: false }, label, None, enabled)
        }
        BarOperation::Each { .. } | BarOperation::Drawn { .. } => aligned_row(pressed_rows(operation, label, enabled)),
    }
}

fn bound_operation(
    operation: &PressedOperation,
    label: &str,
    icon: Option<&str>,
    enabled: bool,
    resolving: &Resolving<'_>,
) -> Vec<PanelRow> {
    let values = &resolving.values;
    let control_id = operation.control_id();
    let by_icon = icon.and_then(|icon| values.operations.get(&icon_keyed(&control_id, icon)));

    if let Some(bound) = by_icon.or_else(|| values.operations.get(&control_id)) {
        return pressed_rows(bound, label, enabled);
    }

    match operation {
        PressedOperation::Template { template: PanelTemplate::EditorType, .. } => {
            vec![editor_type_row(values.editor_icon)]
        }
        PressedOperation::Template { template: PanelTemplate::Id, .. } => values
            .data_blocks
            .get(&control_id)
            .map(|block| data_block_rows(block, values.operations.get(&icon_keyed(&control_id, OPEN_PART))))
            .unwrap_or_default(),
        PressedOperation::Template { template: PanelTemplate::EditModeSelection, .. } => {
            kept_when_filled(template_part_rows(&control_id, &EDIT_MODE_PARTS, values), aligned_row)
        }
        PressedOperation::Template { template: PanelTemplate::ImageLayers, .. } => {
            template_part_rows(&control_id, &IMAGE_LAYER_PARTS, values)
        }
        PressedOperation::MenuContents { menu } => {
            kept_when_filled(menu_rows(menu, resolving), |children| PanelRow::Pulldown { children })
        }
        PressedOperation::Menu { menu } if icon == Some(COLLAPSED_MENUS_ICON) => {
            vec![collapsed_menus_row(menu, &header_menus_of(menu, resolving))]
        }
        PressedOperation::Menu { .. } => {
            vec![PanelRow::Operator {
                operation: operation.clone(),
                label: label.to_owned(),
                icon: icon.map(str::to_owned),
                enabled,
            }]
        }
        _ => vec![PanelRow::Operator {
            operation: operation.clone(),
            label: label.to_owned(),
            icon: icon.map(str::to_owned),
            enabled: false,
        }],
    }
}

fn header_menus_of(menu: &str, resolving: &Resolving<'_>) -> Vec<HeaderMenu> {
    if let Some(traced) = header_menus_bar(resolving.space, menu) {
        return drawn_menus_of(&resolved_rows(&traced.body, resolving));
    }

    let Some(recorded) = recorded_menu(menu) else { return Vec::new() };

    recorded
        .rows
        .iter()
        .filter(|row| row.kind == RecordedRowKind::Submenu)
        .map(|row| HeaderMenu::new(&row.title, &row.key))
        .collect()
}

fn drawn_menus_of(rows: &[PanelRow]) -> Vec<HeaderMenu> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation: PressedOperation::Menu { menu }, label, .. } => {
                vec![HeaderMenu::new(&menu_title_of(menu, label), menu)]
            }
            other => drawn_menus_of(other.child_rows()),
        })
        .collect()
}

fn menu_title_of(menu: &str, label: &str) -> String {
    if !label.is_empty() {
        return label.to_owned();
    }

    recorded_menu(menu).map(|recorded| recorded.title.clone()).unwrap_or_default()
}

fn template_part_rows(control_id: &str, parts: &[&str], values: &BarValues<'_>) -> Vec<PanelRow> {
    parts
        .iter()
        .filter_map(|part| values.operations.get(&icon_keyed(control_id, part)))
        .map(|bound| pressed_row(bound, "", true))
        .collect()
}

fn menu_rows(menu: &str, resolving: &Resolving<'_>) -> Vec<PanelRow> {
    header_menus_of(menu, resolving)
        .iter()
        .flat_map(|shown| {
            bound_operation(
                &PressedOperation::Menu { menu: shown.menu_id.clone() },
                &shown.title,
                None,
                true,
                resolving,
            )
        })
        .collect()
}

fn data_block_rows(block: &BarDataBlock, open: Option<&BarOperation>) -> Vec<PanelRow> {
    let opened = open.map(|bound| enabled_row(pressed_row(bound, "", true), block.enabled));
    let browse = enabled_row(
        tooltip_row(
            "Browse: choose a data-block to show here",
            choice_menu_row(&block.browse_path, "", block.candidates.clone(), Some(&block.browse_icon)),
        ),
        block.enabled,
    );

    let Some(held) = &block.held else {
        let new = presented_row(
            RowLook::PLAIN.least(BarWidth::Units(NEW_WIDTH_UNITS)),
            tooltip_row(&block.new_tooltip, operation_row(block.new.clone(), "New", Some("ADD"))),
        );

        let mut children = vec![browse, enabled_row(new, block.enabled && block.new_enabled)];

        children.extend(opened);

        return vec![aligned_row(children)];
    };

    let fake_user_icon = if held.fake_user { "FAKE_USER_ON" } else { "FAKE_USER_OFF" };
    let name = presented_row(
        RowLook::points(held.name_width_points),
        tooltip_row("Name: the data-block's name", text_row(&held.name_path, "")),
    );
    let fake_user = (!held.fake_user_path.is_empty()).then(|| {
        tooltip_row(
            "Fake User: keep this data-block saved even with no users",
            toggle_row(&held.fake_user_path, fake_user_icon),
        )
    });
    let copy = tooltip_row(
        "New: copy this data-block and show the copy",
        operation_row(held.copy.clone(), "", Some("DUPLICATE")),
    );
    let unlink =
        tooltip_row("Unlink: stop showing this data-block here", operation_row(held.unlink.clone(), "", Some("X")));
    let rest = [Some(name), fake_user, Some(copy)].into_iter().flatten().map(|row| enabled_row(row, block.enabled));
    let mut children = vec![browse];

    children.extend(rest);
    children.extend(opened);
    children.push(enabled_row(unlink, block.enabled));

    vec![aligned_row(children)]
}

pub fn operation_row(operation: PressedOperation, label: &str, icon: Option<&str>) -> PanelRow {
    PanelRow::Operator { operation, label: label.to_owned(), icon: icon.map(str::to_owned), enabled: true }
}

pub fn control_row(press: PressedOperation, label: &str, icon: Option<&str>) -> PanelRow {
    operation_row(press, label, icon)
}

pub fn collapsed_menus_row(editor_menus: &str, menus: &[HeaderMenu]) -> PanelRow {
    let opens = PressedOperation::CollapsedMenus { editor_menus: editor_menus.to_owned(), menus: menus.to_vec() };

    presented_row(RowLook::PLAIN.menu().flat().without_arrow(), control_row(opens, "", Some(COLLAPSED_MENUS_ICON)))
}

pub fn editor_type_row(icon: &str) -> PanelRow {
    tooltip_row(
        "Editor Type: current editor type for this area",
        control_row(PressedOperation::EditorTypeMenu, "", Some(icon)),
    )
}

pub fn menu_row(menu: &str, label: &str) -> PanelRow {
    operation_row(PressedOperation::Menu { menu: menu.to_owned() }, label, None)
}

pub fn property_row(path: &str, label: &str, control: PropertyControl, icon: Option<&str>) -> PanelRow {
    PanelRow::Property {
        field: PanelField::of(path),
        label: label.to_owned(),
        control,
        icon: icon.map(str::to_owned),
        enabled: true,
    }
}

pub fn toggle_row(path: &str, icon: &str) -> PanelRow {
    property_row(path, "", PropertyControl::Toggle, Some(icon))
}

pub fn choice_menu_row(path: &str, label: &str, options: Vec<ChoiceOption>, icon: Option<&str>) -> PanelRow {
    property_row(path, label, PropertyControl::Choice { options, expanded: false }, icon)
}

pub fn text_row(path: &str, placeholder: &str) -> PanelRow {
    property_row(path, placeholder, PropertyControl::Text, None)
}

pub fn tooltip_row(text: &str, row: PanelRow) -> PanelRow {
    PanelRow::Tooltip { text: text.to_owned(), children: vec![row] }
}

pub fn presented_row(look: RowLook, row: PanelRow) -> PanelRow {
    PanelRow::Presented { look, children: vec![row] }
}

pub fn aligned_row(children: Vec<PanelRow>) -> PanelRow {
    PanelRow::Row { children, aligned: true }
}

pub fn enabled_row(row: PanelRow, enabled: bool) -> PanelRow {
    if enabled {
        return row;
    }

    match row {
        PanelRow::Property { field, label, control, icon, .. } => {
            PanelRow::Property { field, label, control, icon, enabled: false }
        }
        PanelRow::Operator { operation, label, icon, .. } => {
            PanelRow::Operator { operation, label, icon, enabled: false }
        }
        PanelRow::Tooltip { text, children } => {
            PanelRow::Tooltip { text, children: children.into_iter().map(|child| enabled_row(child, false)).collect() }
        }
        PanelRow::Presented { look, children } => PanelRow::Presented {
            look,
            children: children.into_iter().map(|child| enabled_row(child, false)).collect(),
        },
        PanelRow::Row { children, aligned } => {
            PanelRow::Row { children: children.into_iter().map(|child| enabled_row(child, false)).collect(), aligned }
        }
        other => other,
    }
}

#[cfg(test)]
#[path = "header_bars_tests.rs"]
mod header_bars_tests;
