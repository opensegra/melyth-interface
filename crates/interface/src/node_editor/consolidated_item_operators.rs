use crate::operations::node_editor_operator::{InterfaceEdit, NodeItemEdit};
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::names::name_words::words_after;

pub const ITEM_OPERATOR_ALIASES: [(&str, &str, &str); 22] = [
    ("node.bake_node", "GeometryNodeBake", "bake_items"),
    ("node.capture_attribute", "GeometryNodeCaptureAttribute", "capture_items"),
    ("node.closure_input", "NodeClosureOutput", "input_items"),
    ("node.closure_output", "NodeClosureOutput", "output_items"),
    ("node.closure_to_list", "GeometryNodeClosureToList", "list_items"),
    ("node.combine_bundle", "NodeCombineBundle", "bundle_items"),
    ("node.enum_definition", "GeometryNodeMenuSwitch", "enum_items"),
    ("node.evaluate_closure_input", "NodeEvaluateClosure", "input_items"),
    ("node.evaluate_closure_output", "NodeEvaluateClosure", "output_items"),
    ("node.field_to_grid", "GeometryNodeFieldToGrid", "grid_items"),
    ("node.field_to_list", "GeometryNodeFieldToList", "list_items"),
    ("node.file_output", "CompositorNodeOutputFile", "file_output_items"),
    ("node.foreach_geometry_element_zone_generation", "GeometryNodeForeachGeometryElementOutput", "generation_items"),
    ("node.foreach_geometry_element_zone_input", "GeometryNodeForeachGeometryElementOutput", "input_items"),
    ("node.foreach_geometry_element_zone_main", "GeometryNodeForeachGeometryElementOutput", "main_items"),
    ("node.format_string", "FunctionNodeFormatString", "format_items"),
    ("node.geometry_nodes_viewer", "GeometryNodeViewer", "viewer_items"),
    ("node.index_switch", "GeometryNodeIndexSwitch", "index_switch_items"),
    ("node.repeat_zone", "GeometryNodeRepeatOutput", "repeat_items"),
    ("node.sample_attribute_items", "ShaderNodeRaycast", "sample_attribute_items"),
    ("node.separate_bundle", "NodeSeparateBundle", "bundle_items"),
    ("node.simulation_zone", "GeometryNodeSimulationOutput", "state_items"),
];

pub const ZONE_OPERATOR_ALIASES: [(&str, &str); 4] = [
    (OperatorId::NODE_ADD_REPEAT_ZONE.idname(), "node.add_zone.geometrynoderepeatinput"),
    (OperatorId::NODE_ADD_SIMULATION_ZONE.idname(), "node.add_zone.geometrynodesimulationinput"),
    (OperatorId::NODE_ADD_CLOSURE_ZONE.idname(), "node.add_zone.nodeclosureinput"),
    (
        OperatorId::NODE_ADD_FOREACH_GEOMETRY_ELEMENT_ZONE.idname(),
        "node.add_zone.geometrynodeforeachgeometryelementinput",
    ),
];

pub const ACTIVE_INTERFACE_OPERATOR_IDS: [&str; 5] = [
    OperatorId::NODE_INTERFACE_ITEM_REMOVE.idname(),
    OperatorId::NODE_INTERFACE_ITEM_DUPLICATE.idname(),
    OperatorId::NODE_INTERFACE_ITEM_MAKE_PANEL_TOGGLE.idname(),
    OperatorId::NODE_INTERFACE_ITEM_NEW_PANEL_TOGGLE.idname(),
    OperatorId::NODE_INTERFACE_ITEM_UNLINK_PANEL_TOGGLE.idname(),
];

pub fn parse_aliased_zone_operator_id(operator_id: &str) -> Option<&'static str> {
    ZONE_OPERATOR_ALIASES.iter().find(|(reference, _)| *reference == operator_id).map(|(_, melyth)| *melyth)
}

pub fn aliased_zone_operator_ids() -> Vec<&'static str> {
    ZONE_OPERATOR_ALIASES.iter().map(|(reference, _)| *reference).collect()
}

pub fn parse_aliased_active_interface_edit(operator_id: &str, active: &str) -> Option<InterfaceEdit> {
    active_interface_edit_of(OperatorId::from_idname(operator_id)?, active)
}

pub fn active_interface_edit_of(operator: OperatorId, active: &str) -> Option<InterfaceEdit> {
    let identifier = active.to_owned();

    match operator {
        OperatorId::NODE_INTERFACE_ITEM_REMOVE => Some(InterfaceEdit::Remove { identifier }),
        OperatorId::NODE_INTERFACE_ITEM_DUPLICATE => Some(InterfaceEdit::Duplicate { identifier }),
        OperatorId::NODE_INTERFACE_ITEM_MAKE_PANEL_TOGGLE => Some(InterfaceEdit::MakePanelToggle { identifier }),
        OperatorId::NODE_INTERFACE_ITEM_NEW_PANEL_TOGGLE => Some(InterfaceEdit::NewPanelToggle { identifier }),
        OperatorId::NODE_INTERFACE_ITEM_UNLINK_PANEL_TOGGLE => Some(InterfaceEdit::UnlinkPanelToggle { identifier }),
        _ => None,
    }
}

pub const INTERFACE_NEW_OPERATOR_IDS: [&str; 3] =
    ["node.interface_item_new.input", "node.interface_item_new.output", "node.interface_item_new.panel"];

pub fn parse_aliased_interface_edit(operator_id: &str) -> Option<InterfaceEdit> {
    match operator_id {
        "node.interface_item_new.input" => Some(InterfaceEdit::AddSocket { is_input: true, panel: None }),
        "node.interface_item_new.output" => Some(InterfaceEdit::AddSocket { is_input: false, panel: None }),
        "node.interface_item_new.panel" => Some(InterfaceEdit::AddPanel),
        _ => None,
    }
}

#[derive(Clone, Debug)]
pub struct AliasedItemEdit {
    pub owner_idname: &'static str,
    pub list: &'static str,
    pub edit: NodeItemEdit,
}

pub fn parse_aliased_item_edit(operator_id: &str) -> Option<AliasedItemEdit> {
    let (owner_idname, list, tail) = ITEM_OPERATOR_ALIASES.iter().find_map(|(family, owner, list)| {
        let rest = operator_id.strip_prefix(family)?;
        let tail = words_after(rest, &["", "item"], '_')?;

        Some((*owner, *list, tail))
    })?;

    let edit = match tail {
        "add" => NodeItemEdit::Add,
        "remove" => NodeItemEdit::Remove { index: None },
        "move.up" => NodeItemEdit::MoveUp,
        "move.down" => NodeItemEdit::MoveDown,
        _ => return None,
    };

    Some(AliasedItemEdit { owner_idname, list, edit })
}

pub fn aliased_item_operator_ids() -> Vec<String> {
    ITEM_OPERATOR_ALIASES
        .iter()
        .flat_map(|(family, _, _)| {
            ["add", "remove", "move.up", "move.down"].map(|tail| format!("{family}_item_{tail}"))
        })
        .collect()
}

pub fn published_node_operator_ids() -> Vec<String> {
    let fixed = aliased_zone_operator_ids()
        .into_iter()
        .chain(INTERFACE_NEW_OPERATOR_IDS)
        .chain(ACTIVE_INTERFACE_OPERATOR_IDS)
        .map(str::to_owned);

    aliased_item_operator_ids().into_iter().chain(fixed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_offers_add_remove_and_both_moves() {
        assert_eq!(aliased_item_operator_ids().len(), ITEM_OPERATOR_ALIASES.len() * 4);
    }

    #[test]
    fn a_bake_item_add_edits_the_bake_list_of_the_bake_node() {
        let aliased =
            parse_aliased_item_edit(OperatorId::NODE_BAKE_NODE_ITEM_ADD.idname()).expect("the bake add alias");

        assert_eq!(aliased.owner_idname, "GeometryNodeBake");
        assert_eq!(aliased.list, "bake_items");
        assert_eq!(aliased.edit, NodeItemEdit::Add);
    }

    #[test]
    fn the_two_closure_lists_of_one_node_stay_apart() {
        let input = parse_aliased_item_edit(OperatorId::NODE_CLOSURE_INPUT_ITEM_REMOVE.idname())
            .expect("the closure input alias");
        let output = parse_aliased_item_edit(OperatorId::NODE_CLOSURE_OUTPUT_ITEM_REMOVE.idname())
            .expect("the closure output alias");

        assert_eq!(input.owner_idname, output.owner_idname);
        assert_eq!(input.list, "input_items");
        assert_eq!(output.list, "output_items");
    }

    #[test]
    fn a_move_without_a_direction_is_refused() {
        assert!(parse_aliased_item_edit(OperatorId::NODE_BAKE_NODE_ITEM_MOVE.idname()).is_none());
        assert!(parse_aliased_item_edit("node.bake_node_item_move.up").is_some());
    }

    #[test]
    fn each_zone_alias_names_a_zone_add() {
        for (reference, melyth) in ZONE_OPERATOR_ALIASES {
            assert_eq!(parse_aliased_zone_operator_id(reference), Some(melyth));
            assert!(melyth.starts_with("node.add_zone."), "{melyth} is not a zone add");
        }
    }

    #[test]
    fn an_unaliased_id_is_left_alone() {
        assert!(parse_aliased_zone_operator_id("node.add_node.geometrynodebake").is_none());
    }

    #[test]
    fn the_three_new_interface_items_add_a_socket_or_a_panel() {
        assert_eq!(
            parse_aliased_interface_edit("node.interface_item_new.input"),
            Some(InterfaceEdit::AddSocket { is_input: true, panel: None })
        );
        assert_eq!(
            parse_aliased_interface_edit("node.interface_item_new.output"),
            Some(InterfaceEdit::AddSocket { is_input: false, panel: None })
        );
        assert_eq!(parse_aliased_interface_edit("node.interface_item_new.panel"), Some(InterfaceEdit::AddPanel));
        assert!(parse_aliased_interface_edit(OperatorId::NODE_INTERFACE_ITEM_NEW.idname()).is_none());
    }

    #[test]
    fn every_aliased_id_parses_back() {
        for id in aliased_item_operator_ids() {
            assert!(parse_aliased_item_edit(&id).is_some(), "{id} did not parse");
        }
    }
}
