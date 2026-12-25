use crate::panels::node_view_rows::node_view_socket_path;
use crate::panels::node_view_rows::{
    NodeViewPath, node_view_link_path, node_view_path_of, nothing_linked, remove_link_choice,
};
use crate::panels::properties_content::SurfaceSocketContent;
use crate::panels::properties_content::{NodeViewContent, PropertiesContent};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::driver::node_socket::SocketValue;
use melyth_action_values::rigging::node_tree::data::NodeTreeData;
use melyth_action_values::rigging::node_tree::data::TreeNode;
use melyth_actions::node_operations::operations::{NodeOperation, SocketRef, SocketSide};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_actions::actions_nodes::NodeAction;
use melyth_nodes::node_tools_groups::input_node_links::LinkMenu;
use melyth_actions::operator_ids::Action;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_element_core::node_editing::engine_new_node_tree::NodeLinkMenuReads;
use std::collections::HashMap;
use std::sync::LazyLock;

pub const ACTIVE_OUTPUT: &str = "is_active_output";

pub const CHOICE_SEPARATOR: char = '|';

pub const REMOVE_TITLE: &str = "Remove";

pub const SOCKET_LIMIT: f64 = 1.0e6;

pub const SOCKET_STEP: f64 = 0.1;

pub const SOCKET_PRECISION: u8 = 3;

pub const WORLD_OWNER: &str = "world";

pub const MATERIAL_OWNER: &str = "material";

pub struct NodeViewOwner {
    pub owner: &'static str,
    pub output: &'static str,
    pub inputs: &'static [&'static str],
}

pub const NODE_VIEW_OWNERS: [NodeViewOwner; 2] = [
    NodeViewOwner { owner: WORLD_OWNER, output: "ShaderNodeOutputWorld", inputs: &["Surface", "Volume"] },
    NodeViewOwner {
        owner: MATERIAL_OWNER,
        output: "ShaderNodeOutputMaterial",
        inputs: &["Surface", "Volume", "Displacement", "Thickness"],
    },
];

pub fn output_node_of<'tree>(tree: &'tree NodeTreeData, output_idname: &str) -> Option<&'tree TreeNode> {
    let outputs = || tree.nodes.iter().filter(|node| node.idname == output_idname);

    outputs()
        .find(|node| node.property(ACTIVE_OUTPUT) == Some(&SocketValue::Boolean(true)))
        .or_else(|| outputs().next())
}

pub fn linked_node_of<'tree>(
    tree: &'tree NodeTreeData,
    output: &TreeNode,
    input: &str,
) -> Option<(&'tree TreeNode, &'tree str)> {
    let link = tree.links.iter().find(|link| link.to_node == output.identifier && link.to_socket == input)?;
    let node = tree.nodes.iter().find(|node| node.identifier == link.from_node)?;

    Some((node, link.from_socket.as_str()))
}

pub fn socket_rows_of(
    tree: &NodeTreeData,
    node: &TreeNode,
    view: (&str, &str),
    content: &mut PropertiesContent,
) -> Vec<SurfaceSocketContent> {
    let linked = |identifier: &str| {
        tree.links.iter().any(|link| link.to_node == node.identifier && link.to_socket == identifier)
    };
    let mut sockets = Vec::new();

    for socket in node.inputs.iter().filter(|socket| socket.available && !socket.hidden && !linked(&socket.identifier))
    {
        let Some((control, shown)) = socket_control_of(&socket.default_value) else { continue };

        content.local_values.push((node_view_socket_path(view.0, view.1, &socket.identifier), shown));
        sockets.push(SurfaceSocketContent {
            identifier: socket.identifier.clone(),
            name: socket.name.clone(),
            control,
        });
    }

    sockets
}

pub fn socket_control_of(socket_value: &SocketValue) -> Option<(PropertyControl, ShownValue)> {
    match socket_value {
        SocketValue::Rgba(colour) => Some((
            PropertyControl::Colour { has_alpha: false },
            ShownValue::Reals(colour.iter().map(|channel| f64::from(*channel)).collect()),
        )),
        SocketValue::Float(number) => Some((
            PropertyControl::Number {
                minimum: 0.0,
                maximum: SOCKET_LIMIT,
                step: SOCKET_STEP,
                precision: SOCKET_PRECISION,
                unit: None,
                soft_range: None,
            },
            ShownValue::Real(f64::from(*number)),
        )),
        _ => None,
    }
}

pub fn link_choice_identifier(idname: &str, output: &str, group: Option<u64>) -> String {
    let group_text = group.map(|id| id.to_string()).unwrap_or_default();

    format!("{idname}{CHOICE_SEPARATOR}{output}{CHOICE_SEPARATOR}{group_text}")
}

pub fn link_options_of(menu: &LinkMenu, linked: bool) -> Vec<ChoiceOption> {
    let mut options: Vec<ChoiceOption> = menu
        .columns
        .iter()
        .flat_map(|column| column.items.iter())
        .map(|listed_link| ChoiceOption {
            identifier: link_choice_identifier(&listed_link.idname, &listed_link.output, listed_link.group),
            label: listed_link.title.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();

    if linked {
        options.push(ChoiceOption {
            identifier: remove_link_choice().to_owned(),
            label: REMOVE_TITLE.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        });
    }

    options
}

pub fn link_edit_request(tree: u64, output_node: i32, input: &str, chosen: &str) -> Action {
    let to = SocketRef { node: output_node, socket: input.to_owned() };
    let operation = match chosen.split(CHOICE_SEPARATOR).collect::<Vec<&str>>().as_slice() {
        [idname, output, group] => NodeOperation::LinkToInput {
            to,
            idname: (*idname).to_owned(),
            output: (*output).to_owned(),
            group: group.parse::<u64>().ok(),
        },
        _ => NodeOperation::RemoveInputNodes { to },
    };

    Action::Node(NodeAction::EditNodes { tree, operation, gesture: None })
}

pub fn socket_edit_request(
    tree: u64,
    node: i32,
    identifier: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    let setting = match shown {
        ShownValue::Reals(channels) if channels.len() >= 3 => {
            let alpha = channels.get(3).copied().unwrap_or(1.0);

            SocketValue::Rgba([channels[0] as f32, channels[1] as f32, channels[2] as f32, alpha as f32])
        }
        ShownValue::Real(number) => SocketValue::Float(*number as f32),
        _ => return None,
    };

    Some(Action::Node(NodeAction::EditNodes {
        tree,
        operation: NodeOperation::SetSocketValue {
            socket: SocketRef { node, socket: identifier.to_owned() },
            side: SocketSide::Input,
            setting,
        },
        gesture,
    }))
}

pub fn tree_of<'engine>(
    engine: &'engine EngineSnapshot,
    owner: &str,
    part: Option<PartId>,
) -> Option<&'engine NodeTreeData> {
    let project = engine.project();
    let tree = match owner {
        WORLD_OWNER => project.scene_world()?.node_tree,
        MATERIAL_OWNER => {
            let found = project.parts().iter().find(|candidate| Some(candidate.id) == part)?;
            let material = found.material_slots.get(found.active_material_index)?.material?;

            project.materials().by_id(material)?.node_tree
        }
        _ => return None,
    };

    project.node_tree(tree)
}

pub fn add_node_views(engine: &EngineSnapshot, part: Option<PartId>, content: &mut PropertiesContent) {
    for view_owner in &NODE_VIEW_OWNERS {
        let Some(tree) = tree_of(engine, view_owner.owner, part) else { continue };
        let Some(output) = output_node_of(tree, view_owner.output) else { continue };

        for input in view_owner.inputs {
            let Ok(menu) = engine.node_input_link_menu(tree.id.0, output.identifier, input) else { continue };

            let linked = linked_node_of(tree, output, input);
            let options = link_options_of(&menu, linked.is_some());
            let shown = match linked {
                Some((node, socket)) => {
                    let identifier = link_choice_identifier(&node.idname, socket, None);

                    if options.iter().any(|option| option.identifier == identifier) {
                        identifier
                    } else {
                        node.name.clone()
                    }
                }
                None => nothing_linked().to_owned(),
            };
            let sockets = linked
                .map(|(node, _)| socket_rows_of(tree, node, (view_owner.owner, input), content))
                .unwrap_or_default();

            content.local_values.push((node_view_link_path(view_owner.owner, input), ShownValue::Choice(shown)));
            content.node_views.push(NodeViewContent {
                owner: view_owner.owner.to_owned(),
                input: (*input).to_owned(),
                options,
                sockets,
            });
        }
    }
}

pub fn node_view_request(
    engine: &EngineSnapshot,
    part: Option<PartId>,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    static OWNER_MAP: LazyLock<HashMap<&'static str, usize>> =
        LazyLock::new(|| NODE_VIEW_OWNERS.iter().enumerate().map(|(index, found)| (found.owner, index)).collect());

    let parsed = node_view_path_of(path)?;
    let (NodeViewPath::Link { owner, input } | NodeViewPath::Socket { owner, input, .. }) = parsed;
    let view_owner = OWNER_MAP.get(owner).map(|&index| &NODE_VIEW_OWNERS[index])?;
    let tree = tree_of(engine, owner, part)?;
    let output = output_node_of(tree, view_owner.output)?;

    match parsed {
        NodeViewPath::Link { .. } => {
            let ShownValue::Choice(chosen) = shown else { return None };

            Some(link_edit_request(tree.id.0, output.identifier, input, chosen))
        }
        NodeViewPath::Socket { socket, .. } => {
            let (node, _) = linked_node_of(tree, output, input)?;

            socket_edit_request(tree.id.0, node.identifier, socket, shown, gesture)
        }
    }
}
