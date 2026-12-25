use std::collections::{BTreeSet, HashMap};

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_command::AnimationEditorCommand;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use melyth_interface::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use melyth_interface::animation_editors::sidebar_facts::{
    DriverFacts, DriverTargetFacts, DriverVariableFacts, FieldRow, FieldShown, ModifierCard,
};
use melyth_interface::animation_editors::sidebar_layout::sidebar_content_of;
use melyth_interface::animation_editors::sidebar_tables::SidebarTables;
use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::app_windows::form_table::form_of_table;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};

const SIDEBAR_FORM: &str = include_str!("../../../data/interface/forms/editor_animation_sidebar.tsv");

fn table_panel_ids() -> Vec<String> {
    SIDEBAR_FORM
        .lines()
        .filter_map(|line| line.strip_prefix("panel\t"))
        .filter_map(|rest| rest.split('\t').next())
        .map(str::to_owned)
        .collect()
}

fn shown_labels(rows: &[PanelRow], found: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Property { label, .. } | PanelRow::Operator { label, .. } => found.push(label.clone()),
            PanelRow::Label { text, .. } => found.push(text.clone()),
            PanelRow::Row { children, .. } | PanelRow::Column { children, .. } | PanelRow::Boxed { children } => {
                shown_labels(children, found)
            }
            _ => {}
        }
    }
}

fn labels_of(panel: &PanelLayout) -> Vec<String> {
    let mut found = Vec::new();

    shown_labels(&panel.body, &mut found);

    found
}

fn drivers_snapshot() -> AnimationEditorsSnapshot {
    let mut snapshot = AnimationEditorsSnapshot::default();
    let target = DriverTargetFacts { owner: "1".to_owned(), path: "location".to_owned(), ..Default::default() };

    snapshot.sidebar.driven_property = Some("Location".to_owned());
    snapshot.sidebar.driver = Some(DriverFacts {
        kind: "scripted".to_owned(),
        expression: "var".to_owned(),
        shown_number: Some("2.000".to_owned()),
        variables: vec![DriverVariableFacts {
            name: "var".to_owned(),
            kind: "single_property".to_owned(),
            shown_number: Some("1.000".to_owned()),
            targets: vec![target],
        }],
        ..Default::default()
    });
    snapshot.sidebar.curve_modifiers = vec![ModifierCard {
        name: "Noise".to_owned(),
        muted: true,
        fields: vec![FieldRow {
            field: "scale".to_owned(),
            label: "Scale".to_owned(),
            element: None,
            shown: FieldShown::Number(2.0),
        }],
    }];

    snapshot
}

fn drivers_panels_on(tab: AnimationSidebarTab) -> (Vec<PanelLayout>, HashMap<String, ShownValue>) {
    let tables = SidebarTables::of_editor(AnimationEditorKind::Drivers);
    let content =
        sidebar_content_of(AnimationEditorKind::Drivers, &drivers_snapshot(), &BTreeSet::new(), &tables, Some(tab));
    let table_order = table_panel_ids();
    let shown = (&content.layout.panels).into_iter().filter(|panel| table_order.contains(&panel.id)).cloned().collect();

    (shown, content.values)
}

fn ids_of(panels: &[PanelLayout]) -> Vec<&str> {
    panels.iter().map(|panel| panel.id.as_str()).collect()
}

#[test]
fn the_drivers_sidebar_panels_come_from_the_card_table_in_its_order() {
    let (drivers, _) = drivers_panels_on(AnimationSidebarTab::Drivers);
    let (curves, _) = drivers_panels_on(AnimationSidebarTab::FCurve);
    let (modifiers, values) = drivers_panels_on(AnimationSidebarTab::Modifiers);

    assert_eq!(ids_of(&drivers), ["GRAPH_PT_driven_property", "GRAPH_PT_drivers"]);
    assert_eq!(ids_of(&curves), ["GRAPH_PT_properties", "GRAPH_PT_key_properties"]);
    assert_eq!(ids_of(&modifiers), ["GRAPH_PT_modifiers"]);
    assert_eq!(labels_of(&drivers[0]), ["Driven Property: Location"]);
    assert_eq!(
        labels_of(&drivers[1]),
        [
            "Type",
            "Driver Value: 2.000",
            "Expression",
            "Use Self",
            "Add Input Variable",
            "Name",
            "Type",
            "",
            "ID Type",
            "Data-Block",
            "Path",
            "Use Fallback",
            "Value: 1.000",
        ]
    );
    assert_eq!(labels_of(&modifiers[0]), ["Add Modifier", "", "", "Noise", "Mute", "", "Scale"]);
    assert_eq!(values.get("animation_editor.curve_modifier.0.muted"), Some(&ShownValue::Flag(true)));
    assert_eq!(values.get("animation_editor.curve_modifier.0.kind.scale"), Some(&ShownValue::Real(2.0)));
}

#[test]
fn a_graph_sidebar_without_an_active_curve_shows_the_table_notes() {
    let tables = SidebarTables::of_editor(AnimationEditorKind::Graph);
    let snapshot = AnimationEditorsSnapshot::default();
    let content = sidebar_content_of(
        AnimationEditorKind::Graph,
        &snapshot,
        &BTreeSet::new(),
        &tables,
        Some(AnimationSidebarTab::FCurve),
    );
    let curve = (&content.layout.panels)
        .into_iter()
        .find(|panel| panel.id == "GRAPH_PT_properties")
        .unwrap_or_else(|| panic!("no curve panel"));

    assert_eq!(labels_of(curve), ["No active F-Curve. Click a channel to make it active."]);
}

fn table_control(table: &str, texts: &[(&str, &str)], operations: Vec<(&str, PressedOperation)>) -> PanelRow {
    let layout = form_of_table(table, &AppWindowSnapshot::of_texts(texts, operations));

    layout.panels.first().and_then(|panel| panel.body.first()).cloned().unwrap_or_else(|| panic!("no control"))
}

#[test]
fn the_canvas_controls_come_from_their_tables() {
    let popover = include_str!("../../../data/interface/forms/canvas_popover_toggle.tsv");
    let action = include_str!("../../../data/interface/forms/canvas_icon_action.tsv");
    let shown = |enabled: &str| {
        let texts = [("path", "a.b"), ("label", "Only Selected"), ("tooltip", "Tip"), ("enabled", enabled)];

        table_control(popover, &texts, Vec::new())
    };

    let PanelRow::Tooltip { text, children } = shown("1") else { panic!("a tooltip row") };

    assert_eq!(text, "Tip");
    assert!(matches!(&children[..], [PanelRow::Property { label, enabled: true, .. }] if label == "Only Selected"));

    let PanelRow::Tooltip { children, .. } = shown("") else { panic!("a tooltip row") };

    assert!(matches!(&children[..], [PanelRow::Property { enabled: false, .. }]));

    let operation = AnimationEditorCommand::PushDown { channel: "Cube".to_owned() };
    let pressed = vec![("operation", PressedOperation::Animation(operation.clone()))];
    let row = table_control(action, &[("icon", "NLA_PUSHDOWN"), ("tooltip", "Push")], pressed);
    let PanelRow::Tooltip { children, .. } = row else { panic!("a tooltip row") };

    assert!(matches!(
        &children[..],
        [PanelRow::Operator { operation: PressedOperation::Animation(pressed), icon: Some(icon), .. }]
            if *pressed == operation && icon == "NLA_PUSHDOWN"
    ));
}
