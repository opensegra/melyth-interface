use melyth_action_values::rigging::node_tree::data::{NodeTreeData, NodeTreeType};
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::node_tool_run::NodeToolRun;
use crate::popup::menu_list_spec::MenuRow;
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::chrome_readings::chrome_mode_of;

const NO_ASSETS_HEADING: &str = "Non-Assets";

fn tool_type_of(kind: ObjectType) -> Option<&'static str> {
    match kind {
        ObjectType::Mesh => Some("MESH"),
        ObjectType::HairCurves => Some("CURVES"),
        ObjectType::PointCloud => Some("POINTCLOUD"),
        ObjectType::GreasePencil => Some("GREASEPENCIL"),
        _ => None,
    }
}

fn tool_mode_of(mode: ChromeMode) -> Option<&'static str> {
    match mode {
        ChromeMode::Object => Some("OBJECT"),
        ChromeMode::Edit => Some("EDIT"),
        ChromeMode::Sculpt | ChromeMode::SculptCurves | ChromeMode::SculptGreasePencil => Some("SCULPT"),
        ChromeMode::WeightPaint
        | ChromeMode::VertexPaint
        | ChromeMode::TexturePaint
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => Some("PAINT"),
        ChromeMode::Pose | ChromeMode::ParticleEdit => None,
    }
}

fn is_node_tool(tree: &NodeTreeData) -> bool {
    tree.is_tool && tree.tree_type == NodeTreeType::Geometry && !tree.embedded
}

fn runs_on(tree: &NodeTreeData, kind: &str, mode: &str) -> bool {
    tree.tool_types.iter().any(|named| named == kind) && tree.tool_modes.iter().any(|named| named == mode)
}

pub fn offers_node_tools(engine: &dyn SnapshotReads) -> bool {
    engine.active_part().is_some() && engine.node_trees().into_iter().any(is_node_tool)
}

fn tool_rows_of(trees: &[&NodeTreeData], kind: &str, mode: &str) -> Vec<MenuRow> {
    let mut rows: Vec<MenuRow> = trees
        .iter()
        .filter(|tree| is_node_tool(tree) && runs_on(tree, kind, mode))
        .map(|tree| {
            let tool = NodeToolRun::of_tree(tree);

            MenuRow {
                key: tool.identifier.clone(),
                label: tree.name.clone(),
                operation: Some(ChoiceMenuOperation::Session(PressedOperation::NodeTool(tool))),
                ..MenuRow::default()
            }
        })
        .collect();

    if !rows.is_empty() {
        let heading =
            MenuRow { label: NO_ASSETS_HEADING.to_owned(), heading: true, enabled: false, ..MenuRow::default() };

        rows.insert(0, heading);
    }

    rows
}

pub fn node_tool_rows(engine: &dyn SnapshotReads) -> Vec<MenuRow> {
    let kind = engine.active_object_type().and_then(tool_type_of);
    let Some((kind, mode)) = kind.zip(tool_mode_of(chrome_mode_of(engine))) else { return Vec::new() };

    tool_rows_of(&engine.node_trees(), kind, mode)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::node_tree::id::NodeTreeId;

    fn tool(id: u64, name: &str, mode: &str) -> NodeTreeData {
        let mut tree = NodeTreeData::new(NodeTreeId(id), name, NodeTreeType::Geometry);

        tree.is_tool = true;
        tree.tool_types = vec!["MESH".to_owned()];
        tree.tool_modes = vec![mode.to_owned()];

        tree
    }

    #[test]
    fn the_menu_lists_only_the_tools_of_the_mode_and_the_object() {
        let (bevel, scatter) = (tool(1, "Bevel Rim", "EDIT"), tool(2, "Scatter", "OBJECT"));
        let rows = tool_rows_of(&[&bevel, &scatter], "MESH", "EDIT");
        let labels: Vec<&str> = rows.iter().map(|row| row.label.as_str()).collect();

        assert_eq!(labels, [NO_ASSETS_HEADING, "Bevel Rim"]);
        assert_eq!(rows[1].key, "geometry.bevel_rim");
        assert!(tool_rows_of(&[&bevel, &scatter], "CURVES", "EDIT").is_empty());
    }

    #[test]
    fn a_group_that_is_no_tool_is_not_listed() {
        let mut group = tool(1, "Bevel Rim", "EDIT");

        group.is_tool = false;

        assert!(tool_rows_of(&[&group], "MESH", "EDIT").is_empty());
    }
}
