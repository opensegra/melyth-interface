use std::collections::{BTreeSet, HashMap};

use melyth_interface::node_editor::group_snapshot::{GroupSnapshot, InterfaceEntry};
use melyth_interface::node_editor::node_editor_snapshot::ReferenceChoices;
use melyth_interface::node_editor::sidebar_template_rows::{GROUP_SOCKETS_PANEL, TemplateRows};
use melyth_interface::panels::panel_row::PanelRow;

fn operator_labels(rows: &[PanelRow], found: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Operator { label, icon, .. } => {
                found.push(format!("{label}|{}", icon.as_deref().unwrap_or_default()));
            }
            other => operator_labels(other.child_rows(), found),
        }
    }
}

fn socket(identifier: &str, name: &str, is_input: bool) -> InterfaceEntry {
    InterfaceEntry { identifier: identifier.to_owned(), name: name.to_owned(), is_input, ..InterfaceEntry::default() }
}

#[test]
fn the_group_sockets_panel_takes_its_rows_and_order_from_the_node_sidebar_table() {
    let group = GroupSnapshot {
        interface: vec![socket("Socket_0", "Geometry", true), socket("Socket_1", "Result", false)],
        active_item: Some("Socket_1".to_owned()),
        ..GroupSnapshot::default()
    };
    let mut values = HashMap::new();
    let closed = BTreeSet::from([GROUP_SOCKETS_PANEL.to_owned()]);
    let panel = TemplateRows { values: &mut values }
        .group_sockets_panel(&group, &ReferenceChoices::default(), &closed)
        .unwrap_or_else(|| panic!("the table has the group sockets panel"));
    let mut labels = Vec::new();

    operator_labels(&panel.body, &mut labels);

    assert_eq!(panel.id, GROUP_SOCKETS_PANEL);
    assert_eq!(panel.title, "Group Sockets");
    assert!(panel.closed, "the closed set reaches the table's panel");
    assert_eq!(
        labels,
        [
            "Geometry  ›|RADIOBUT_OFF",
            "Result  ‹|RADIOBUT_ON",
            "Input|ADD",
            "Output|ADD",
            "Panel|ADD",
            "Remove|REMOVE",
            "Duplicate|DUPLICATE",
        ]
    );
}

#[test]
fn the_group_sockets_panel_without_an_active_item_has_no_remove_row() {
    let group = GroupSnapshot { interface: vec![socket("Socket_0", "Geometry", true)], ..GroupSnapshot::default() };
    let mut values = HashMap::new();
    let panel = TemplateRows { values: &mut values }
        .group_sockets_panel(&group, &ReferenceChoices::default(), &BTreeSet::new())
        .unwrap_or_else(|| panic!("the table has the group sockets panel"));
    let mut labels = Vec::new();

    operator_labels(&panel.body, &mut labels);

    assert_eq!(labels, ["Geometry  ›|RADIOBUT_OFF", "Input|ADD", "Output|ADD", "Panel|ADD"]);
}
