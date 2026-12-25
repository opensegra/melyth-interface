use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::operator_names::node_editor_operator_words::node_editor_operator_words;
use melyth_interface::node_editor::consolidated_item_operators::{
    ACTIVE_INTERFACE_OPERATOR_IDS, INTERFACE_NEW_OPERATOR_IDS, ITEM_OPERATOR_ALIASES, ZONE_OPERATOR_ALIASES,
    aliased_item_operator_ids, parse_aliased_active_interface_edit, parse_aliased_interface_edit,
    parse_aliased_item_edit, parse_aliased_zone_operator_id, published_node_operator_ids,
};
use melyth_interface::operations::node_editor_operator::{InterfaceEdit, NodeEditorOperator, NodeItemEdit};

#[test]
fn every_published_node_operator_id_carries_words_the_shell_can_show() {
    let worded = node_editor_operator_words();

    for id in published_node_operator_ids() {
        assert!(worded.iter().any(|words| words.id == id), "{id} is published with no words");
    }
}

#[test]
fn the_words_table_publishes_nothing_the_node_editor_cannot_run() {
    let published = published_node_operator_ids();

    for words in node_editor_operator_words() {
        assert!(published.contains(&words.id), "{} carries words but nothing publishes it", words.id);
    }
}

#[test]
fn the_published_ids_are_every_item_family_every_zone_and_every_interface_item() {
    let published = published_node_operator_ids();

    assert_eq!(
        published.len(),
        ITEM_OPERATOR_ALIASES.len() * 4
            + ZONE_OPERATOR_ALIASES.len()
            + INTERFACE_NEW_OPERATOR_IDS.len()
            + ACTIVE_INTERFACE_OPERATOR_IDS.len()
    );
    assert!(published.contains(&"node.simulation_zone_item_move.down".to_owned()));
    assert!(published.contains(&OperatorId::NODE_ADD_CLOSURE_ZONE.idname().to_owned()));
    assert!(published.contains(&OperatorId::NODE_INTERFACE_ITEM_DUPLICATE.idname().to_owned()));
}

#[test]
fn every_published_item_id_resolves_to_one_list_edit() {
    for id in aliased_item_operator_ids() {
        let aliased = parse_aliased_item_edit(&id).unwrap_or_else(|| panic!("{id} did not resolve"));

        assert!(!aliased.list.is_empty());
        assert!(matches!(
            aliased.edit,
            NodeItemEdit::Add | NodeItemEdit::Remove { .. } | NodeItemEdit::MoveUp | NodeItemEdit::MoveDown
        ));
    }
}

#[test]
fn every_published_zone_id_resolves_to_a_zone_add_the_region_parses() {
    for id in ZONE_OPERATOR_ALIASES.map(|(reference, _)| reference) {
        let melyth = parse_aliased_zone_operator_id(id).unwrap_or_else(|| panic!("{id} did not resolve"));

        assert!(melyth.starts_with("node.add_zone."), "{melyth} is not a zone add");
    }
}

#[test]
fn the_three_new_interface_items_resolve_without_an_active_item() {
    for id in INTERFACE_NEW_OPERATOR_IDS {
        assert!(parse_aliased_interface_edit(id).is_some(), "{id} did not resolve");
    }
}

#[test]
fn removing_and_duplicating_an_interface_item_name_the_active_item() {
    assert_eq!(
        parse_aliased_active_interface_edit(OperatorId::NODE_INTERFACE_ITEM_REMOVE.idname(), "Socket_2"),
        Some(InterfaceEdit::Remove { identifier: "Socket_2".to_owned() })
    );
    assert_eq!(
        parse_aliased_active_interface_edit(OperatorId::NODE_INTERFACE_ITEM_DUPLICATE.idname(), "Socket_2"),
        Some(InterfaceEdit::Duplicate { identifier: "Socket_2".to_owned() })
    );
}

#[test]
fn the_three_panel_toggles_name_the_active_item_and_round_trip_as_region_words() {
    let edits = [
        (
            OperatorId::NODE_INTERFACE_ITEM_MAKE_PANEL_TOGGLE.idname(),
            InterfaceEdit::MakePanelToggle { identifier: "Socket_2".to_owned() },
        ),
        (
            OperatorId::NODE_INTERFACE_ITEM_NEW_PANEL_TOGGLE.idname(),
            InterfaceEdit::NewPanelToggle { identifier: "panel_1".to_owned() },
        ),
        (
            OperatorId::NODE_INTERFACE_ITEM_UNLINK_PANEL_TOGGLE.idname(),
            InterfaceEdit::UnlinkPanelToggle { identifier: "panel_1".to_owned() },
        ),
    ];

    for (id, expected) in edits {
        let identifier = match &expected {
            InterfaceEdit::MakePanelToggle { identifier }
            | InterfaceEdit::NewPanelToggle { identifier }
            | InterfaceEdit::UnlinkPanelToggle { identifier } => identifier.clone(),
            _ => String::new(),
        };

        assert_eq!(parse_aliased_active_interface_edit(id, &identifier), Some(expected.clone()));

        let operator = NodeEditorOperator::EditInterface { edit: expected.clone() };

        assert_eq!(NodeEditorOperator::parse(&operator.operator_id()), Some(operator));
    }
}

#[test]
fn an_id_the_node_editor_does_not_publish_resolves_to_nothing() {
    assert!(parse_aliased_active_interface_edit(OperatorId::NODE_INTERFACE_ITEM_NEW.idname(), "Socket_2").is_none());
    assert!(parse_aliased_item_edit(OperatorId::NODE_BAKE_NODE_ITEM_MOVE.idname()).is_none());
    assert!(parse_aliased_zone_operator_id("node.add_zone.geometrynodebake").is_none());
}
