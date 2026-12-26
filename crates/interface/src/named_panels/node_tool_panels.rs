use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::rigging::node_tree::data::NodeTreeData;
use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::named_panels::named_panel::NamingSpace;
use crate::operations::node_tool_registration::registration_errors;

const TREE_ROOT: &str = "GeometryNodeTree.";
const IS_TOOL: &str = "NodeTree.is_tool";
const TYPE_FLAGS: [(&str, &str); 4] = [
    ("is_type_mesh", "MESH"),
    ("is_type_curve", "CURVES"),
    ("is_type_grease_pencil", "GREASEPENCIL"),
    ("is_type_pointcloud", "POINTCLOUD"),
];
const MODE_FLAGS: [(&str, &str); 4] =
    [("is_mode_object", "OBJECT"), ("is_mode_edit", "EDIT"), ("is_mode_sculpt", "SCULPT"), ("is_mode_paint", "PAINT")];

fn shown_tree(engine: &dyn SnapshotReads, space: NamingSpace) -> Option<&NodeTreeData> {
    let NamingSpace::Nodes { root, .. } = space else { return None };
    let root = root?;

    engine.node_trees().into_iter().find(|tree| tree.id.0 == root)
}

fn tree_reads(tree: &NodeTreeData) -> Vec<(String, ShownValue)> {
    let flags = |names: [(&str, &str); 4], chosen: &[String]| {
        names.map(|(property, flag)| {
            (format!("{TREE_ROOT}{property}"), ShownValue::Flag(chosen.iter().any(|found| found == flag)))
        })
    };
    let mut reads = vec![
        (IS_TOOL.to_owned(), ShownValue::Flag(tree.is_tool)),
        (format!("{TREE_ROOT}use_wait_for_click"), ShownValue::Flag(tree.use_wait_for_click)),
        (format!("{TREE_ROOT}node_tool_idname"), ShownValue::Text(tree.node_tool_idname.clone())),
    ];

    reads.extend(flags(TYPE_FLAGS, &tree.tool_types));
    reads.extend(flags(MODE_FLAGS, &tree.tool_modes));

    reads
}

pub fn node_tool_reads(engine: &dyn SnapshotReads, space: NamingSpace) -> Vec<(String, ShownValue)> {
    shown_tree(engine, space).map(tree_reads).unwrap_or_default()
}

pub fn node_tool_errors(engine: &dyn SnapshotReads, space: NamingSpace) -> Vec<String> {
    shown_tree(engine, space).map(|tree| registration_errors(tree, &engine.node_trees())).unwrap_or_default()
}

fn tree_setting(path: &str, shown: &ShownValue) -> Option<(String, PropertyValue)> {
    let property = path.strip_prefix(TREE_ROOT)?;
    let setting = match shown {
        ShownValue::Flag(flag) => PropertyValue::Boolean(*flag),
        ShownValue::Text(text) => PropertyValue::Text(text.clone()),
        _ => return None,
    };

    Some((property.to_owned(), setting))
}

pub fn node_tool_plan(
    engine: &dyn SnapshotReads,
    space: NamingSpace,
    path: &str,
    shown: &ShownValue,
) -> Option<PressPlan> {
    let tree = shown_tree(engine, space)?.id.0;
    let (property, setting) = tree_setting(path, shown)?;

    Some(PressPlan::of_action(NodeAction::SetNodeTreeProperty { tree, property, setting }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::node_tree::data::NodeTreeType;
    use melyth_action_values::rigging::node_tree::id::NodeTreeId;

    #[test]
    fn the_flags_follow_the_types_and_modes_of_the_tool() {
        let mut tree = NodeTreeData::new(NodeTreeId(1), "Tool", NodeTreeType::Geometry);

        tree.tool_types = vec!["CURVES".to_owned()];
        tree.tool_modes = vec!["EDIT".to_owned()];

        let reads = tree_reads(&tree);
        let on: Vec<&str> =
            reads.iter().filter(|(_, shown)| *shown == ShownValue::Flag(true)).map(|(path, _)| path.as_str()).collect();

        assert_eq!(on, ["GeometryNodeTree.is_type_curve", "GeometryNodeTree.is_mode_edit"]);
    }

    #[test]
    fn a_field_names_the_property_of_the_tree() {
        assert_eq!(
            tree_setting("GeometryNodeTree.node_tool_idname", &ShownValue::Text("geometry.rim".to_owned())),
            Some(("node_tool_idname".to_owned(), PropertyValue::Text("geometry.rim".to_owned())))
        );
        assert_eq!(tree_setting("Object.name", &ShownValue::Flag(true)), None);
    }
}
