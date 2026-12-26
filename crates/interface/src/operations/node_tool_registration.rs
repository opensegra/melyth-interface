use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::node_tree::data::{NodeTreeData, NodeTreeType};

const MOST_IDENTIFIER_BYTES: usize = 60;
const BUILT_IN_OPERATOR: &str = "Operator is already registered";

fn is_registered(tree: &NodeTreeData) -> bool {
    tree.is_tool && tree.tree_type == NodeTreeType::Geometry && !tree.node_tool_idname.is_empty()
}

fn identifier_error(identifier: &str) -> Option<String> {
    let bytes = identifier.as_bytes();
    let last = bytes.len().saturating_sub(1);
    let misplaced = bytes.iter().enumerate().position(|(place, byte)| match byte {
        b'a'..=b'z' | b'0'..=b'9' | b'_' => false,
        b'.' => place == 0 || place == last,
        _ => true,
    });

    if let Some(place) = misplaced {
        return Some(format!("Invalid character at position {place}"));
    }
    if bytes.len() > MOST_IDENTIFIER_BYTES {
        return Some(format!("Identifier too long, maximum length is {MOST_IDENTIFIER_BYTES}"));
    }

    let dots = bytes.iter().filter(|byte| **byte == b'.').count();

    (dots != 1).then(|| "Must contain 1 '.' character".to_owned())
}

pub fn registration_errors(tree: &NodeTreeData, trees: &[&NodeTreeData]) -> Vec<String> {
    if !is_registered(tree) {
        return Vec::new();
    }
    if let Some(error) = identifier_error(&tree.node_tool_idname) {
        return vec![error];
    }

    let duplicates = trees
        .iter()
        .filter(|other| other.id != tree.id && is_registered(other) && other.node_tool_idname == tree.node_tool_idname)
        .count();
    let built_in = OperatorId::from_idname(&tree.node_tool_idname).map(|_| BUILT_IN_OPERATOR.to_owned());

    built_in.into_iter().chain((duplicates > 0).then(|| format!("Duplicates: {duplicates}"))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::node_tree::id::NodeTreeId;

    fn tool(id: u64, identifier: &str) -> NodeTreeData {
        let mut tree = NodeTreeData::new(NodeTreeId(id), "Tool", NodeTreeType::Geometry);

        tree.is_tool = true;
        tree.node_tool_idname = identifier.to_owned();

        tree
    }

    #[test]
    fn an_identifier_holds_lower_case_words_around_one_dot() {
        assert_eq!(identifier_error("geometry.bevel_rim"), None);
        assert_eq!(identifier_error("geometry.Bevel").as_deref(), Some("Invalid character at position 9"));
        assert_eq!(identifier_error(".bevel").as_deref(), Some("Invalid character at position 0"));
        assert_eq!(identifier_error("bevel.").as_deref(), Some("Invalid character at position 5"));
        assert_eq!(identifier_error("bevel").as_deref(), Some("Must contain 1 '.' character"));
        assert_eq!(
            identifier_error(&format!("geometry.{}", "a".repeat(60))).as_deref(),
            Some("Identifier too long, maximum length is 60")
        );
    }

    #[test]
    fn a_tool_names_its_duplicates_and_the_operator_it_would_hide() {
        let (first, second, taken) = (tool(1, "geometry.rim"), tool(2, "geometry.rim"), tool(3, "mesh.subdivide"));
        let trees = [&first, &second, &taken];

        assert_eq!(registration_errors(&first, &trees), ["Duplicates: 1"]);
        assert_eq!(registration_errors(&taken, &trees), [BUILT_IN_OPERATOR]);
    }

    #[test]
    fn a_group_that_is_no_tool_reports_nothing() {
        let mut group = tool(1, "Bad Name");

        group.is_tool = false;

        assert!(registration_errors(&group, &[&group]).is_empty());
    }
}
