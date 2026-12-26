use melyth_action_values::operator_connection::OperatorId;

const BUNDLED_PREFIX: &str = "essentials.";
const LOCAL_PREFIX: &str = "local.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeGroupModifier {
    BundledAsset { key: String },
    ObjectGroup { tree: u64, name: String },
    StripGroup { tree: u64, name: String },
}

impl NodeGroupModifier {
    pub fn control_id(&self) -> String {
        let object = OperatorId::OBJECT_MODIFIER_ADD_NODE_GROUP.idname();

        match self {
            NodeGroupModifier::BundledAsset { key } => format!("{object}.{BUNDLED_PREFIX}{key}"),
            NodeGroupModifier::ObjectGroup { name, .. } => format!("{object}.{LOCAL_PREFIX}{name}"),
            NodeGroupModifier::StripGroup { name, .. } => {
                let strip = OperatorId::SEQUENCER_STRIP_MODIFIER_ADD_NODE_GROUP.idname();

                format!("{strip}.{LOCAL_PREFIX}{name}")
            }
        }
    }

    pub fn of_recorded_choice(choice: &str) -> Option<NodeGroupModifier> {
        let key = choice.strip_prefix(BUNDLED_PREFIX)?;

        Some(NodeGroupModifier::BundledAsset { key: key.to_owned() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_recorded_row_and_a_listed_asset_name_the_same_modifier() {
        let key = "nodes/geometry_nodes_essentials.melyth/nodetree/array";
        let listed = NodeGroupModifier::BundledAsset { key: key.to_owned() };

        assert_eq!(NodeGroupModifier::of_recorded_choice(&format!("essentials.{key}")), Some(listed.clone()));
        assert_eq!(listed.control_id(), format!("object.modifier_add_node_group.essentials.{key}"));
        assert_eq!(NodeGroupModifier::of_recorded_choice("local.Scatter"), None);
    }
}
