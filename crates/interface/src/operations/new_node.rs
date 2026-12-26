use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::node_operations::operations::NodeSetting;

#[derive(Clone, Debug, PartialEq)]
pub enum NewNode {
    Node { idname: String, settings: Vec<NodeSetting> },
    Zone { input_idname: String, output_idname: String, adds_geometry_link: bool },
    EmptyGroup,
    TypedBundle,
    Group { group: u64 },
    Asset { asset: String },
}

impl NewNode {
    pub fn add_operator(&self) -> OperatorId {
        match self {
            NewNode::Node { .. } => OperatorId::NODE_ADD_NODE,
            NewNode::Zone { .. } => OperatorId::NODE_ADD_ZONE,
            NewNode::EmptyGroup => OperatorId::NODE_ADD_EMPTY_GROUP,
            NewNode::TypedBundle => OperatorId::NODE_ADD_TYPED_BUNDLE,
            NewNode::Group { .. } => OperatorId::NODE_ADD_GROUP,
            NewNode::Asset { .. } => OperatorId::NODE_ADD_GROUP_ASSET,
        }
    }

    pub fn swap_operator(&self) -> OperatorId {
        match self {
            NewNode::Node { .. } | NewNode::Group { .. } => OperatorId::NODE_SWAP_NODE,
            NewNode::Zone { .. } => OperatorId::NODE_SWAP_ZONE,
            NewNode::EmptyGroup => OperatorId::NODE_SWAP_EMPTY_GROUP,
            NewNode::TypedBundle => OperatorId::NODE_SWAP_TYPED_BUNDLE,
            NewNode::Asset { .. } => OperatorId::NODE_SWAP_GROUP_ASSET,
        }
    }

    pub fn words(&self) -> Vec<String> {
        match self {
            NewNode::Node { idname, .. } => vec![idname.clone()],
            NewNode::Zone { input_idname, output_idname, .. } => vec![input_idname.clone(), output_idname.clone()],
            NewNode::EmptyGroup | NewNode::TypedBundle => Vec::new(),
            NewNode::Group { group } => vec![group.to_string()],
            NewNode::Asset { asset } => vec![asset.clone()],
        }
    }
}
