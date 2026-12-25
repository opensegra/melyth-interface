use std::collections::HashMap;

use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::operations::row_operation::PanelTemplate;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::panel_tables::{panels_of_tab, unescaped_field};
use melyth_interface::panels::property_definitions::property_definition;
use melyth_interface::panels::shown_condition::{Condition, is_condition_met};
use melyth_interface::region::tab_layout::region_layout_of;

use crate::condition_values::{alternatives_of, failing_values, is_typed_clause, meeting_values};
use crate::mapped_controls::{
    MappedControl, TableRow, children_of, children_of_mut, enclosing_conditions, mapped_panel_controls, table_row,
};

const PROPERTY_PREFIX: &str = "property.";
const RECORDED_BASE_STATE: &str = "object=camera";
const MARKED_LABEL: &str = "\u{1}traced row";

fn components_of(control: &PropertyControl) -> &'static [&'static str] {
    match control {
        PropertyControl::Toggle => &["Toggle"],
        PropertyControl::Number { .. } | PropertyControl::Vector { .. } => &["NumberField", "Slider", "ColourSwatch"],
        PropertyControl::Slider { .. } => &["Slider", "NumberField"],
        PropertyControl::Choice { expanded: true, .. } | PropertyControl::ChoiceGrid { .. } => {
            &["ChoiceRow", "ChoiceMenu"]
        }
        PropertyControl::Choice { .. } | PropertyControl::IdPointer { .. } | PropertyControl::IconView { .. } => {
            &["ChoiceMenu", "ChoiceRow", "TextField"]
        }
        PropertyControl::Colour { .. } => &["ColourSwatch", "NumberField"],
        PropertyControl::Text => &["TextField", "ChoiceMenu"],
        PropertyControl::Search { .. } => &["SearchMenu", "TextField", "ChoiceMenu"],
    }
}

fn shown_path(row: &TableRow) -> String {
    let owner = row.field(7);

    match property_definition(owner) {
        Some(definition) => definition.path.clone(),
        None => unescaped_field(row.key().strip_prefix(PROPERTY_PREFIX).unwrap_or(row.key())),
    }
}

fn is_the_row(found: &PanelRow, row: &TableRow, panel_title: &str) -> bool {
    let label_matches =
        |label: &str, expected: &str| label == expected || (label.is_empty() && expected == panel_title);

    match (row.kind(), found) {
        ("property", PanelRow::Property { field, label, control, enabled, .. }) => {
            field.path() == shown_path(row)
                && label_matches(label, &unescaped_field(row.field(8)))
                && *enabled == row.field(11).is_empty()
                && holds_table_shape(control, row.field(9))
        }
        ("operator", PanelRow::Operator { operation, label, enabled, .. }) => {
            let arrives = !row.field(9).is_empty() || operation.template().and_then(PanelTemplate::arrival).is_some();

            operation.control_id() == row.key()
                && label_matches(label, &unescaped_field(row.field(7)))
                && *enabled != arrives
        }
        (
            "choices",
            PanelRow::Property {
                field,
                label,
                control: PropertyControl::Choice { options, expanded: false },
                enabled,
                ..
            },
        ) => {
            field.path().is_empty()
                && label_matches(label, &unescaped_field(row.field(6)))
                && options.first().map(|option| option.identifier.as_str())
                    == Some(unescaped_field(row.field(9)).as_str())
                && *enabled == row.field(8).is_empty()
        }
        ("submenu", PanelRow::Operator { operation: PressedOperation::Menu { menu }, .. }) => menu == row.key(),
        ("contents", PanelRow::Operator { operation: PressedOperation::MenuContents { menu }, .. }) => {
            menu == row.key()
        }
        ("list", PanelRow::Operator { operation: PressedOperation::List(site), .. }) => site.list == row.key(),
        _ => false,
    }
}

fn holds_table_shape(control: &PropertyControl, shape: &str) -> bool {
    match shape {
        "expanded" => {
            matches!(control, PropertyControl::Choice { expanded: true, .. } | PropertyControl::ChoiceGrid { .. })
        }
        "search" => matches!(control, PropertyControl::Search { .. }),
        "choice" => {
            !matches!(control, PropertyControl::Choice { expanded: true, .. } | PropertyControl::ChoiceGrid { .. })
        }
        _ => true,
    }
}

fn component_holds(found: &PanelRow, component: &str) -> bool {
    match found {
        PanelRow::Property { control, .. } => component.is_empty() || components_of(control).contains(&component),
        PanelRow::Operator { .. } => {
            component.is_empty() || matches!(component, "Button" | "IconButton" | "MenuButton" | "ChoiceMenu")
        }
        _ => false,
    }
}

fn presentation_failure(mapped: &MappedControl) -> Option<String> {
    let place = format!("{}@{}", mapped.owner_file, mapped.owner_key);
    let Some(row) = table_row(&mapped.owner_file, &mapped.owner_key) else {
        return Some(format!("{}: {place} is not a table row", mapped.control));
    };
    let Some(panel) = panels_of_tab(&row.tab).iter().find(|found| found.id == row.panel) else {
        return Some(format!("{}: tab {} builds no panel {}", mapped.control, row.tab, row.panel));
    };

    let section = if row.is_header() { &panel.header } else { &panel.body };
    let wanted = |found: &PanelRow| is_the_row(found, &row, &panel.title);
    if enclosing_conditions(section, &wanted).is_none() {
        return Some(format!("{}: {} builds no {} row for {place}", mapped.control, row.panel, row.kind()));
    }

    let drawn = row.drawn_condition();
    let Some(built) = drawn_row(section, &wanted, drawn, drawn.is_none()) else {
        return Some(format!("{}: {place} is not shown when {}", mapped.control, drawn.unwrap_or_default()));
    };

    (!component_holds(built, &mapped.component))
        .then(|| format!("{}: {place} is not drawn by {}", mapped.control, mapped.component))
}

fn is_drawn_condition(found: &PanelRow, drawn: Option<&str>) -> bool {
    matches!((found, drawn), (PanelRow::Shown { condition, .. }, Some(drawn)) if condition.source() == drawn)
}

fn drawn_row<'rows>(
    rows: &'rows [PanelRow],
    wanted: &dyn Fn(&PanelRow) -> bool,
    drawn: Option<&str>,
    held: bool,
) -> Option<&'rows PanelRow> {
    for found in rows {
        if held && wanted(found) {
            return Some(found);
        }

        let holds = held || is_drawn_condition(found, drawn);

        if let Some(inner) = drawn_row(children_of(found), wanted, drawn, holds) {
            return Some(inner);
        }
    }

    None
}

fn marked_drawn_row(rows: &mut [PanelRow], wanted: &dyn Fn(&PanelRow) -> bool, drawn: &str, held: bool) -> bool {
    for found in rows.iter_mut() {
        if held && wanted(found) {
            return relabelled(found);
        }

        let holds = held || is_drawn_condition(found, Some(drawn));

        if marked_drawn_row(children_of_mut(found), wanted, drawn, holds) {
            return true;
        }
    }

    false
}

fn relabelled(found: &mut PanelRow) -> bool {
    match found {
        PanelRow::Property { label, .. } | PanelRow::Operator { label, .. } => {
            *label = MARKED_LABEL.to_owned();

            true
        }
        _ => false,
    }
}

fn is_marked(found: &PanelRow) -> bool {
    matches!(found, PanelRow::Property { label, .. } | PanelRow::Operator { label, .. } if label == MARKED_LABEL)
}

fn find_row<'rows>(rows: &'rows [PanelRow], wanted: &dyn Fn(&PanelRow) -> bool) -> Option<&'rows PanelRow> {
    for row in rows {
        if wanted(row) {
            return Some(row);
        }

        if let Some(found) = find_row(children_of(row), wanted) {
            return Some(found);
        }
    }

    None
}

#[test]
fn every_mapped_properties_control_is_a_row_of_its_panel_with_the_reference_label_component_state_and_condition() {
    let mapped = mapped_panel_controls();
    let failures: Vec<String> = mapped.iter().filter_map(presentation_failure).collect();

    assert!(!mapped.is_empty(), "the Properties control mapping names panel rows");
    assert!(
        failures.is_empty(),
        "{} of {} mapped Properties controls are not built as mapped:\n{}",
        failures.len(),
        mapped.len(),
        failures.join("\n")
    );
}

fn condition_failure(mapped: &MappedControl) -> Option<String> {
    let row = table_row(&mapped.owner_file, &mapped.owner_key)?;
    let drawn = row.drawn_condition()?;
    let condition = Condition::from(drawn);
    let states = PanelStateContext::of_recorded(RECORDED_BASE_STATE, &[], &[], None);
    let alternatives = alternatives_of(drawn);
    let values = meeting_values(&alternatives[0])?;

    if !is_condition_met(&condition, &values, &states) {
        return Some(format!("{}: `{drawn}` does not hold for the values that meet it", mapped.control));
    }
    if alternatives.len() != 1 {
        return None;
    }

    let (failed, values) = (0..alternatives[0].len())
        .find_map(|index| failing_values(&alternatives[0], index).map(|values| (index, values)))?;

    is_condition_met(&condition, &values, &states)
        .then(|| format!("{}: `{drawn}` still holds when `{}` fails", mapped.control, alternatives[0][failed].source))
}

#[test]
fn every_traced_row_condition_holds_for_the_values_that_meet_it_and_fails_for_another() {
    let mapped = mapped_panel_controls();
    let failures: Vec<String> = mapped.iter().filter_map(condition_failure).collect();

    assert!(failures.is_empty(), "{} traced conditions read wrongly:\n{}", failures.len(), failures.join("\n"));
}

enum Presence {
    Decided,
    Undecided,
    Wrong(String),
}

fn layout_holds(panels: &[PanelLayout], wanted: &dyn Fn(&PanelRow) -> bool) -> bool {
    panels.iter().any(|panel| {
        find_row(&panel.header, wanted).is_some()
            || find_row(&panel.body, wanted).is_some()
            || layout_holds(&panel.children, wanted)
    })
}

fn built_holds(
    row: &TableRow,
    drawn: &str,
    values: &HashMap<String, ShownValue>,
    states: &PanelStateContext,
) -> Option<bool> {
    let mut panels = panels_of_tab(&row.tab).to_vec();
    let panel = panels.iter_mut().find(|found| found.id == row.panel)?;
    let title = panel.title.clone();
    let section = if row.is_header() { &mut panel.header } else { &mut panel.body };
    let wanted = |found: &PanelRow| is_the_row(found, row, &title);
    if !marked_drawn_row(section, &wanted, drawn, false) {
        return None;
    }

    let layout = region_layout_of(&panels, &HashMap::new(), &HashMap::new(), values, states);

    Some(layout_holds(&layout.panels, &is_marked))
}

fn conditioned_presence(mapped: &MappedControl) -> Presence {
    let Some(row) = table_row(&mapped.owner_file, &mapped.owner_key) else { return Presence::Undecided };
    let Some(drawn) = row.drawn_condition() else { return Presence::Undecided };

    let alternatives = alternatives_of(drawn);
    if alternatives.len() != 1 || !alternatives[0].iter().any(is_typed_clause) {
        return Presence::Undecided;
    }

    let states = PanelStateContext::of_recorded(RECORDED_BASE_STATE, &[], &[], None);
    let Some(meeting) = meeting_values(&alternatives[0]) else { return Presence::Undecided };
    if built_holds(&row, drawn, &meeting, &states) != Some(true) {
        return Presence::Undecided;
    }

    let typed = alternatives[0].iter().position(is_typed_clause).unwrap_or_default();
    let Some(failing) = failing_values(&alternatives[0], typed) else { return Presence::Undecided };

    match built_holds(&row, drawn, &failing, &states) {
        Some(false) => Presence::Decided,
        _ => Presence::Wrong(format!(
            "{}: the tree holds the row when `{}` fails, as the reference hides it",
            mapped.control, alternatives[0][typed].source
        )),
    }
}

#[test]
fn a_row_the_reference_hides_by_a_typed_condition_is_not_in_the_built_tree() {
    let mut decided = 0;
    let mut failures = Vec::new();

    for mapped in mapped_panel_controls() {
        match conditioned_presence(&mapped) {
            Presence::Decided => decided += 1,
            Presence::Undecided => {}
            Presence::Wrong(failure) => failures.push(failure),
        }
    }

    assert!(decided > 0, "a mapped row is drawn under a typed condition");
    assert!(
        failures.is_empty(),
        "{} typed conditions leave a hidden row in the tree:\n{}",
        failures.len(),
        failures.join("\n")
    );
}
