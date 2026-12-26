use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::node_operations::NodeOperation;
use melyth_actions::node_operations::operations::standard_zone_offset;
use melyth_actions::press_plan::PressPlan;
use melyth_actions::production::production_action::ProductionAction;

use crate::operations::new_node::NewNode;

#[derive(Clone, Copy, Debug)]
pub struct TexturePlace {
    pub texture: u64,
    pub group: Option<u64>,
}

fn edit_plan(tree: u64, operation: NodeOperation) -> PressPlan {
    PressPlan::of_action(NodeAction::EditNodes { tree, operation, gesture: None })
}

pub fn new_node_plan(tree: u64, node: &NewNode, location: [f32; 2]) -> PressPlan {
    let operation = match node.clone() {
        NewNode::Node { idname, settings } => {
            NodeOperation::AddNode { idname, location, settings, visible_output: None }
        }
        NewNode::Zone { input_idname, output_idname, adds_geometry_link } => NodeOperation::AddZone {
            input_idname,
            output_idname,
            location,
            offset: standard_zone_offset(),
            add_default_geometry_link: adds_geometry_link,
        },
        NewNode::EmptyGroup => NodeOperation::AddEmptyGroup { location },
        NewNode::TypedBundle => NodeOperation::AddTypedBundle { location },
        NewNode::Group { group } => NodeOperation::AddGroupNode { group, location, show_datablock: true },
        NewNode::Asset { asset } => {
            return PressPlan::of_action(NodeAction::AddNodeGroupAsset { tree, asset, location });
        }
    };

    edit_plan(tree, operation)
}

pub fn swapped_node_plan(tree: u64, node: &NewNode) -> PressPlan {
    let operation = match node.clone() {
        NewNode::Node { idname, settings } => NodeOperation::Swap { idname, settings, visible_output: None },
        NewNode::Zone { input_idname, output_idname, adds_geometry_link } => NodeOperation::SwapZone {
            input_idname,
            output_idname,
            offset: standard_zone_offset(),
            add_default_geometry_link: adds_geometry_link,
        },
        NewNode::EmptyGroup => NodeOperation::SwapEmptyGroup,
        NewNode::TypedBundle => NodeOperation::SwapTypedBundle,
        NewNode::Group { group } => NodeOperation::SwapGroupNode { group },
        NewNode::Asset { asset } => return PressPlan::of_action(NodeAction::SwapNodeGroupAsset { tree, asset }),
    };

    edit_plan(tree, operation)
}

fn texture_group_action(
    place: TexturePlace,
    node_group: Option<u64>,
    location: Option<[f32; 2]>,
    swapped: Vec<u32>,
) -> ProductionAction {
    ProductionAction::TextureNodeGroupAdd { texture: place.texture, node_group, location, swapped, group: place.group }
}

pub fn new_texture_node_action(place: TexturePlace, node: &NewNode, location: [f32; 2]) -> Option<ProductionAction> {
    match node {
        NewNode::Node { idname, .. } => Some(ProductionAction::TextureNodeAdd {
            texture: place.texture,
            node_type: idname.clone(),
            location: Some(location),
            group: place.group,
        }),
        NewNode::EmptyGroup => Some(texture_group_action(place, None, Some(location), Vec::new())),
        NewNode::Group { group } => Some(texture_group_action(place, Some(*group), Some(location), Vec::new())),
        NewNode::Zone { .. } | NewNode::TypedBundle | NewNode::Asset { .. } => None,
    }
}

pub fn swapped_texture_node_action(place: TexturePlace, node: &NewNode, swapped: Vec<u32>) -> Option<ProductionAction> {
    match node {
        NewNode::Node { idname, .. } => Some(ProductionAction::TextureNodeSwap {
            texture: place.texture,
            nodes: swapped,
            node_type: idname.clone(),
            group: place.group,
        }),
        NewNode::EmptyGroup => Some(texture_group_action(place, None, None, swapped)),
        NewNode::Group { group } => Some(texture_group_action(place, Some(*group), None, swapped)),
        NewNode::Zone { .. } | NewNode::TypedBundle | NewNode::Asset { .. } => None,
    }
}
