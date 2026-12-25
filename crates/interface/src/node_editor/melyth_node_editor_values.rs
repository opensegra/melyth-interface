use crate::node_editor::melyth_node_editor_aliased_operators::item_list_edit;
use crate::node_editor::melyth_node_editor_outcome::reference_id;
use crate::node_editor::node_value_path::{NodeValuePath, SocketSideWord};
use crate::operations::node_editor_operator::PathTool;
use crate::operations::node_editor_operator::{NodeEditorOperator, OwnedSocketEnd};
use crate::view_state::node_editor_place::NodeEditorPlace;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::driver::node_socket::SocketValue;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_actions::node_operations::operations::InterfacePanelSetting;
use melyth_actions::node_operations::operations::InterfaceSocketSetting;
use melyth_actions::node_operations::{
    CopiedLabelSource, NodeOperation, NodeRelation, NodeSelectAction, NodeSelectMode, NodeSelection, RerouteReach,
    SocketRef,
};
use melyth_actions::node_operations::{InterfaceOperation, ItemListEdit, SocketSide};
use melyth_connection_values::node_select_mode::SelectMode;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;

pub const WRANGLER_ALIGN_MARGIN: f32 = 50.0;

pub const WRANGLER_MERGE_MODE: &str = "MIX";

pub fn socket_ref(end: &OwnedSocketEnd) -> SocketRef {
    SocketRef { node: end.node, socket: end.socket.clone() }
}

pub fn select_mode_of(mode: SelectMode) -> NodeSelectMode {
    match mode {
        SelectMode::Set => NodeSelectMode::Set,
        SelectMode::Extend => NodeSelectMode::Extend,
        SelectMode::Subtract => NodeSelectMode::Subtract,
    }
}

pub fn select_action_of(action: SelectAllAction) -> NodeSelectAction {
    match action {
        SelectAllAction::Select => NodeSelectAction::Select,
        SelectAllAction::Deselect => NodeSelectAction::Deselect,
        SelectAllAction::Invert => NodeSelectAction::Invert,
        SelectAllAction::Toggle => NodeSelectAction::Toggle,
    }
}

pub fn clicked_node(node: i32) -> NodeSelection {
    NodeSelection::Click { node: Some(node), extend: false, deselect_all: true, clear_viewer: false }
}

pub fn selection_of(operator: &NodeEditorOperator) -> Option<NodeSelection> {
    let selection = match operator {
        NodeEditorOperator::SelectClick { node, extend, deselect_all } => {
            NodeSelection::Click { node: *node, extend: *extend, deselect_all: *deselect_all, clear_viewer: false }
        }
        NodeEditorOperator::SelectBox { corners, mode } => {
            NodeSelection::Box { corners: *corners, mode: select_mode_of(*mode) }
        }
        NodeEditorOperator::SelectLasso { points, mode } => {
            NodeSelection::Lasso { points: points.clone(), mode: select_mode_of(*mode) }
        }
        NodeEditorOperator::SelectCircle { center, radius, mode } => {
            NodeSelection::Circle { center: *center, radius: *radius, mode: select_mode_of(*mode) }
        }
        NodeEditorOperator::SelectAll { action } => NodeSelection::All { action: select_action_of(*action) },
        NodeEditorOperator::SelectLinked { to: true } => NodeSelection::LinkedTo,
        NodeEditorOperator::SelectLinked { to: false } => NodeSelection::LinkedFrom,
        NodeEditorOperator::SelectGrouped { by, extend } => NodeSelection::Grouped { by: by.clone(), extend: *extend },
        NodeEditorOperator::SelectSameType { next: true } => NodeSelection::Next,
        NodeEditorOperator::SelectSameType { next: false } => NodeSelection::Previous,
        NodeEditorOperator::FindNode { node } => NodeSelection::Find { node: *node },
        NodeEditorOperator::ClearViewer => {
            NodeSelection::Click { node: None, extend: false, deselect_all: false, clear_viewer: true }
        }
        _ => return None,
    };

    Some(selection)
}

pub fn wrangler_operation(row: &str) -> Option<NodeOperation> {
    let (id, rest) = match row.split_once('.') {
        Some(("node", rest)) => match rest.split_once('.') {
            Some((name, parameters)) => (name, parameters),
            None => (rest, ""),
        },
        _ => return None,
    };

    let operation = match (id, rest) {
        ("nw_detach_outputs", _) => NodeOperation::DetachOutputs,
        ("nw_clear_label", _) => NodeOperation::ClearSelectedLabels,
        ("nw_copy_settings", _) => NodeOperation::CopySettingsToSelected,
        ("nw_center_nodes", _) => NodeOperation::CenterSelected,
        ("nw_swap_links", _) => NodeOperation::SwapLinks,
        ("nw_reset_nodes", _) => NodeOperation::ResetSelectedNodes,
        ("nw_del_unused", _) => NodeOperation::DeleteUnusedNodes { delete_muted: true, delete_frames: true },
        ("nw_link_out", _) => NodeOperation::LinkActiveToTreeOutput,
        ("nw_align_nodes", _) => NodeOperation::AlignSelected { margin_points: WRANGLER_ALIGN_MARGIN },
        ("nw_copy_label", "from_active") => NodeOperation::CopySelectedLabels { source: CopiedLabelSource::FromActive },
        ("nw_copy_label", "from_node") => NodeOperation::CopySelectedLabels { source: CopiedLabelSource::FromNode },
        ("nw_copy_label", "from_socket") => NodeOperation::CopySelectedLabels { source: CopiedLabelSource::FromSocket },
        ("nw_add_reroutes", "all") => NodeOperation::AddReroutesToOutputs { reach: RerouteReach::All },
        ("nw_add_reroutes", "linked") => NodeOperation::AddReroutesToOutputs { reach: RerouteReach::Linked },
        ("nw_add_reroutes", "loose") => NodeOperation::AddReroutesToOutputs { reach: RerouteReach::Loose },
        ("nw_select_parent_child", "parent") => NodeOperation::SelectHierarchy { relation: NodeRelation::Parent },
        ("nw_select_parent_child", "child") => NodeOperation::SelectHierarchy { relation: NodeRelation::Child },
        ("nw_batch_change", _) => NodeOperation::BatchChangeSelected { blend_type: None, operation: None },
        ("nw_merge_nodes", parameters) => {
            let (kind, mode) = match parameters.split_once('.') {
                Some((kind, mode)) => (kind, mode.to_uppercase()),
                None => (parameters, WRANGLER_MERGE_MODE.to_owned()),
            };
            let merge_type = match kind {
                "alphaover" => "alpha_over",
                "" => "auto",
                other => other,
            };

            NodeOperation::MergeSelected { mode, merge_type: named_variant(merge_type)? }
        }
        ("nw_link_active_to_selected", parameters) => NodeOperation::LinkActiveToSelected {
            replace: parameters.contains("replace") && !parameters.contains("no_replace"),
            match_node_name: parameters.contains("use_node_name") && !parameters.contains("no_use_node_name"),
            match_output_names: parameters.contains("use_outputs_names")
                && !parameters.contains("no_use_outputs_names"),
        },
        ("nw_add_texture", _) => NodeOperation::AddTextureSetup { add_mapping: true },
        _ => return None,
    };

    Some(operation)
}

pub fn padded_numbers(shown: &ShownValue, count: usize, padding: f64) -> Option<Vec<f64>> {
    let ShownValue::Reals(numbers) = shown else { return None };

    let mut padded: Vec<f64> = numbers.iter().copied().take(count).collect();

    padded.resize(count, padding);

    Some(padded)
}

pub fn real_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Real(number) => Some(*number),
        ShownValue::Whole(number) => Some(*number as f64),
        _ => None,
    }
}

pub fn four_of(numbers: &[f64]) -> [f32; 4] {
    let component = |index: usize| numbers.get(index).copied().unwrap_or(0.0) as f32;

    [component(0), component(1), component(2), component(3)]
}

pub fn three_of(numbers: &[f64]) -> [f32; 3] {
    let component = |index: usize| numbers.get(index).copied().unwrap_or(0.0) as f32;

    [component(0), component(1), component(2)]
}

pub fn property_value_of(kind: &str, shown: &ShownValue) -> Option<PropertyValue> {
    let setting = match (kind, shown) {
        ("text", ShownValue::Text(text)) => PropertyValue::Text(text.clone()),
        ("boolean", ShownValue::Flag(flag)) => PropertyValue::Boolean(*flag),
        ("float", ShownValue::Real(number)) => PropertyValue::Float(*number),
        ("float", ShownValue::Whole(number)) => PropertyValue::Float(*number as f64),
        ("choice", ShownValue::Choice(choice)) => PropertyValue::Choice(choice.clone()),
        _ => return None,
    };

    Some(setting)
}

pub fn scene_value_of(shown: &ShownValue) -> Option<PropertyValue> {
    let setting = match shown {
        ShownValue::Choice(choice) => PropertyValue::Choice(choice.clone()),
        ShownValue::Flag(flag) => PropertyValue::Boolean(*flag),
        ShownValue::Real(number) => PropertyValue::Float(*number),
        ShownValue::Whole(number) => PropertyValue::Int(*number),
        ShownValue::Text(text) => PropertyValue::Text(text.clone()),
        _ => return None,
    };

    Some(setting)
}

pub fn named_text(shown: &ShownValue) -> Option<String> {
    match shown {
        ShownValue::Text(text) | ShownValue::Choice(text) => Some(text.clone()),
        _ => None,
    }
}

pub fn panel_setting_of(property: &str, shown: &ShownValue) -> Option<InterfacePanelSetting> {
    let setting = match (property, shown) {
        ("name", ShownValue::Text(name)) => InterfacePanelSetting::Name(name.clone()),
        ("description", ShownValue::Text(description)) => InterfacePanelSetting::Description(description.clone()),
        ("default_closed", ShownValue::Flag(closed)) => InterfacePanelSetting::DefaultClosed(*closed),
        _ => return None,
    };

    Some(setting)
}

pub fn plain_edit_of(operator: &NodeEditorOperator, place: &NodeEditorPlace) -> Option<NodeOperation> {
    let operation = match operator {
        NodeEditorOperator::TransformLocations { center, angle_radians, scale } => {
            NodeOperation::TransformLocations { center: *center, angle: *angle_radians, scale: *scale }
        }
        NodeEditorOperator::Resize { node, width } => NodeOperation::Resize { node: *node, width: *width },
        NodeEditorOperator::Unlink { to } => NodeOperation::Unlink { to: socket_ref(to) },
        NodeEditorOperator::PathEdit { tool: PathTool::CutLinks, points } => {
            NodeOperation::CutLinks { path: points.clone() }
        }
        NodeEditorOperator::PathEdit { tool: PathTool::MuteLinks, points } => {
            NodeOperation::MuteLinks { path: points.clone() }
        }
        NodeEditorOperator::PathEdit { tool: PathTool::AddReroute, points } => {
            NodeOperation::AddReroute { points: points.clone() }
        }
        NodeEditorOperator::MakeLinks { replace } => NodeOperation::MakeLinks { replace: *replace },
        NodeEditorOperator::DetachLinks => NodeOperation::DetachLinks,
        NodeEditorOperator::Delete => NodeOperation::Delete,
        NodeEditorOperator::DeleteReconnect => NodeOperation::DeleteReconnect,
        NodeEditorOperator::CopyNodes => NodeOperation::Copy,
        NodeEditorOperator::Paste { location } => NodeOperation::Paste { location: Some(*location) },
        NodeEditorOperator::Duplicate { linked, keep_inputs } => {
            NodeOperation::DuplicateNodes { linked: *linked, keep_inputs: *keep_inputs }
        }
        NodeEditorOperator::Join => NodeOperation::Join,
        NodeEditorOperator::Detach => NodeOperation::Detach,
        NodeEditorOperator::ParentSet => NodeOperation::ParentSet,
        NodeEditorOperator::JoinGroupInputs => NodeOperation::JoinGroupInputs,
        NodeEditorOperator::MakeGroup => NodeOperation::MakeGroup,
        NodeEditorOperator::InsertIntoGroup => NodeOperation::InsertIntoGroup,
        NodeEditorOperator::Ungroup => NodeOperation::Ungroup,
        NodeEditorOperator::InlineShaderNodes => NodeOperation::InlineShaderNodes,
        NodeEditorOperator::SeparateFromGroup { copy } => {
            let parent = place.path.len().checked_sub(2).and_then(|index| place.path.get(index))?;

            NodeOperation::SeparateFromGroup { copy: *copy, parent: *parent }
        }
        NodeEditorOperator::MuteToggle => NodeOperation::Mute,
        NodeEditorOperator::CollapseSelected => NodeOperation::Collapse,
        NodeEditorOperator::OptionsToggle => NodeOperation::ToggleOptions,
        NodeEditorOperator::HideSocketToggle => NodeOperation::ToggleUnusedSockets,
        NodeEditorOperator::PreviewToggle => NodeOperation::TogglePreview,
        NodeEditorOperator::ToggleViewer { node } => NodeOperation::ToggleViewer { node: *node },
        NodeEditorOperator::SocketsSync { node } => NodeOperation::SocketsSync { node: Some(*node) },
        NodeEditorOperator::LinkViewer { node } => NodeOperation::LinkViewer { node: *node, socket: None },
        NodeEditorOperator::ActivateViewer { node } => NodeOperation::ActivateViewer { node: *node },
        NodeEditorOperator::SetViewerShortcut { index } => NodeOperation::SetViewerShortcut { index: *index },
        NodeEditorOperator::UseViewerShortcut { index } => NodeOperation::UseViewerShortcut { index: *index },
        NodeEditorOperator::DeactivateViewer => NodeOperation::DeactivateViewer,
        NodeEditorOperator::AttachToFrame { frame } => NodeOperation::AttachToFrame { frame: *frame },
        NodeEditorOperator::CopyNodeColor => NodeOperation::CopyNodeColor,
        NodeEditorOperator::SetViewerRegion { region } => NodeOperation::SetViewerRegion { region: *region },
        NodeEditorOperator::ClearViewerRegion => NodeOperation::ClearViewerRegion,
        NodeEditorOperator::WrangleNodes { row } => wrangler_operation(row)?,
        NodeEditorOperator::LazyConnect { from, to } => NodeOperation::LazyConnect { from: *from, to: *to },
        NodeEditorOperator::LazyMix { from, to } => NodeOperation::LazyMix { from: *from, to: *to },
        NodeEditorOperator::ChangeMixFactor { factor } => NodeOperation::ChangeMixFactor { factor: *factor },
        NodeEditorOperator::AddCryptomatteLayer => NodeOperation::AddCryptomatteLayer,
        NodeEditorOperator::RemoveCryptomatteLayer => NodeOperation::RemoveCryptomatteLayer,
        NodeEditorOperator::PinGizmo { socket, is_input, pinned } => NodeOperation::PinGizmo {
            socket: socket_ref(socket),
            side: if *is_input { SocketSide::Input } else { SocketSide::Output },
            pinned: *pinned,
        },
        NodeEditorOperator::SetPanelOpen { node, panel, open } => {
            NodeOperation::SetPanelOpen { node: *node, panel: panel.clone(), open: *open }
        }
        NodeEditorOperator::EditItems { node, list, edit } => {
            NodeOperation::EditItems { node: *node, list: list.clone(), edit: item_list_edit(edit) }
        }
        _ => return None,
    };

    Some(operation)
}

pub fn socket_value_of(kind: &str, shown: &ShownValue) -> Option<SocketValue> {
    let setting = match (kind, shown) {
        ("float", _) => SocketValue::Float(real_of(shown)? as f32),
        ("int", ShownValue::Whole(number)) => SocketValue::Int(i32::try_from(*number).ok()?),
        ("int", ShownValue::Real(number)) => SocketValue::Int(number.round() as i32),
        ("boolean", ShownValue::Flag(flag)) => SocketValue::Boolean(*flag),
        ("vector", _) => SocketValue::Vector(four_of(&padded_numbers(shown, 4, 0.0)?)),
        ("rotation", _) => SocketValue::Rotation(three_of(&padded_numbers(shown, 3, 0.0)?)),
        ("int_vector", _) => {
            let numbers = padded_numbers(shown, 3, 0.0)?;

            SocketValue::IntVector([numbers[0].round() as i32, numbers[1].round() as i32, numbers[2].round() as i32])
        }
        ("rgba", _) => SocketValue::Rgba(four_of(&padded_numbers(shown, 4, 1.0)?)),
        ("string", ShownValue::Text(text)) => SocketValue::String(text.clone()),
        ("menu", ShownValue::Choice(choice)) => SocketValue::Menu(choice.clone()),
        ("object", _) => SocketValue::Object(reference_id(shown).map(PartId)),
        ("collection", _) => SocketValue::Collection(reference_id(shown).map(CollectionId)),
        ("data_block", _) => SocketValue::DataBlock(reference_id(shown)),
        _ => return None,
    };

    Some(setting)
}

pub fn socket_setting_of(kind: &str, property: &str, shown: &ShownValue) -> Option<InterfaceSocketSetting> {
    let setting = match (property, shown) {
        ("name", ShownValue::Text(name)) => InterfaceSocketSetting::Name(name.clone()),
        ("description", ShownValue::Text(description)) => InterfaceSocketSetting::Description(description.clone()),
        ("socket_type", ShownValue::Choice(choice)) => InterfaceSocketSetting::SocketType(named_variant(choice)?),
        ("default_value", _) => InterfaceSocketSetting::DefaultValue(socket_value_of(kind, shown)?),
        ("min_value", _) => InterfaceSocketSetting::MinValue(Some(real_of(shown)? as f32)),
        ("max_value", _) => InterfaceSocketSetting::MaxValue(Some(real_of(shown)? as f32)),
        ("hide_value", ShownValue::Flag(flag)) => InterfaceSocketSetting::HideValue(*flag),
        ("hide_in_modifier", ShownValue::Flag(flag)) => InterfaceSocketSetting::HideInModifier(*flag),
        ("default_input", ShownValue::Choice(choice)) => InterfaceSocketSetting::DefaultInput(named_variant(choice)?),
        ("structure_type", ShownValue::Choice(choice)) => InterfaceSocketSetting::StructureType(named_variant(choice)?),
        ("attribute_domain", _) => InterfaceSocketSetting::AttributeDomain(named_text(shown)?),
        ("default_attribute_name", ShownValue::Text(name)) => {
            InterfaceSocketSetting::DefaultAttributeName(name.clone())
        }
        _ => return None,
    };

    Some(setting)
}

pub fn node_operation(parsed: &NodeValuePath, shown: &ShownValue) -> Option<NodeOperation> {
    match (parsed, shown) {
        (NodeValuePath::Name { node }, ShownValue::Text(name)) => {
            Some(NodeOperation::Rename { node: *node, name: name.clone() })
        }
        (NodeValuePath::Label { node }, ShownValue::Text(label)) => {
            Some(NodeOperation::SetLabel { node: *node, label: label.clone() })
        }
        (NodeValuePath::UseCustomColour { node }, ShownValue::Flag(false)) => {
            Some(NodeOperation::SetColor { node: *node, color: None })
        }
        (NodeValuePath::CustomColour { node }, ShownValue::Reals(numbers)) => {
            Some(NodeOperation::SetColor { node: *node, color: Some(three_of(numbers)) })
        }
        (NodeValuePath::Property { node, kind, name }, _) => {
            Some(NodeOperation::SetProperty { node: *node, name: name.clone(), setting: socket_value_of(kind, shown)? })
        }
        (NodeValuePath::Socket { node, side, kind, socket }, _) => Some(NodeOperation::SetSocketValue {
            socket: SocketRef { node: *node, socket: socket.clone() },
            side: if *side == SocketSideWord::Input { SocketSide::Input } else { SocketSide::Output },
            setting: socket_value_of(kind, shown)?,
        }),
        (NodeValuePath::ItemSetting { node, kind, list, property }, _) => Some(NodeOperation::EditItems {
            node: *node,
            list: list.clone(),
            edit: ItemListEdit::Set { property: property.clone(), setting: socket_value_of(kind, shown)? },
        }),
        _ => None,
    }
}

pub fn interface_setting_of(parsed: &NodeValuePath, shown: &ShownValue) -> Option<InterfaceOperation> {
    let NodeValuePath::Interface { is_panel, kind, property, identifier } = parsed else { return None };

    if *is_panel {
        let panel: i32 = identifier.rsplit('_').next().and_then(|number| number.parse().ok()).unwrap_or(0);

        return Some(InterfaceOperation::SetPanel { identifier: panel, setting: panel_setting_of(property, shown)? });
    }

    Some(InterfaceOperation::SetSocket {
        identifier: identifier.clone(),
        setting: socket_setting_of(kind, property, shown)?,
    })
}
