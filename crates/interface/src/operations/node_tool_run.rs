use melyth_action_values::rigging::node_tree::data::NodeTreeData;

const TOOL_IDENTIFIER_PREFIX: &str = "geometry.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeToolRun {
    pub tree: u64,
    pub identifier: String,
    pub waits_for_click: bool,
}

impl NodeToolRun {
    pub fn of_tree(tree: &NodeTreeData) -> NodeToolRun {
        let identifier = match tree.node_tool_idname.is_empty() {
            true => identifier_of_name(&tree.name),
            false => tree.node_tool_idname.clone(),
        };

        NodeToolRun { tree: tree.id.0, identifier, waits_for_click: tree.use_wait_for_click }
    }
}

fn identifier_of_name(name: &str) -> String {
    let mut identifier = TOOL_IDENTIFIER_PREFIX.to_owned();

    for letter in name.to_ascii_lowercase().chars() {
        if letter.is_ascii_alphanumeric() || letter == '_' {
            identifier.push(letter);
        } else if !identifier.ends_with('_') {
            identifier.push('_');
        }
    }

    identifier
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tool_without_an_identifier_is_named_after_its_group() {
        assert_eq!(identifier_of_name("Snap  To Grid.001"), "geometry.snap_to_grid_001");
    }
}
