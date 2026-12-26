use melyth_engine_session::part_lists::{BoneCollectionRow, BoneCollectionTree};

use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use crate::panels::tree_rows::{
    BLANK_ICON, HIDE_ICON, boxed_rows, disclosure, flat_row, icon_label, icon_toggle, indented, name_button,
};
use crate::region::path_key_quoting::quoted;

pub const BONE_COLLECTIONS: &str = "bone_collections";

const LEAST_TREE_ROWS: usize = 3;
const ACTIVE_BONE_ICON: &str = "LAYER_ACTIVE";
const SELECTED_BONES_ICON: &str = "LAYER_USED";
const SOLO_ICON: &str = "SOLO_OFF";

pub fn armature_root(armature_name: &str) -> String {
    format!("armatures[\"{}\"]", quoted(armature_name))
}

pub fn bone_collection_root(armature_name: &str, collection: &str) -> String {
    format!("{}.collections_all[\"{}\"]", armature_root(armature_name), quoted(collection))
}

fn bones_icon(row: &BoneCollectionRow) -> &'static str {
    if row.holds_active_bone {
        ACTIVE_BONE_ICON
    } else if row.holds_selected_bones {
        SELECTED_BONES_ICON
    } else {
        BLANK_ICON
    }
}

fn collection_row(tree: &BoneCollectionTree, index: usize, row: &BoneCollectionRow) -> PanelRow {
    let root = bone_collection_root(&tree.armature_name, &row.name);
    let look = RowLook { dimmed: !row.is_editable, ..RowLook::PLAIN.pressed(tree.active_row == Some(index)) };
    let shows_visibility = !tree.is_solo_active && row.are_ancestors_visible;
    let shown = flat_row(vec![
        if row.has_children { disclosure(&root, row.is_expanded) } else { icon_label(BLANK_ICON) },
        name_button(BONE_COLLECTIONS, index, (&row.name, None), look),
        icon_label(bones_icon(row)),
        icon_toggle(format!("{root}.is_visible"), "Visible", HIDE_ICON, shows_visibility),
        icon_toggle(format!("{root}.is_solo"), "Solo", SOLO_ICON, true),
    ]);

    indented(shown, row.depth)
}

pub fn bone_collection_node(tree: Option<&BoneCollectionTree>) -> PanelRow {
    let rows = tree
        .map(|tree| tree.rows.iter().enumerate().map(|(index, row)| collection_row(tree, index, row)).collect())
        .unwrap_or_default();

    boxed_rows(rows, LEAST_TREE_ROWS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(name: &str, depth: usize) -> BoneCollectionRow {
        BoneCollectionRow {
            name: name.to_owned(),
            depth,
            has_children: depth == 0,
            is_expanded: true,
            is_visible: true,
            are_ancestors_visible: true,
            is_solo: false,
            is_editable: true,
            holds_active_bone: depth == 1,
            holds_selected_bones: true,
        }
    }

    fn drawn(is_solo_active: bool) -> String {
        let tree = BoneCollectionTree {
            armature_name: "Rig".to_owned(),
            rows: vec![row("Body", 0), row("Arm \"L\"", 1)],
            active_row: Some(1),
            is_solo_active,
        };

        format!("{:?}", bone_collection_node(Some(&tree)))
    }

    #[test]
    fn a_child_collection_is_indented_and_marks_its_bones() {
        let drawn = drawn(false);

        assert!(drawn.contains("Indented { levels: 1"));
        assert_eq!(drawn.matches(ACTIVE_BONE_ICON).count(), 1);
        assert_eq!(drawn.matches(SELECTED_BONES_ICON).count(), 1);
        assert_eq!(drawn.matches("Inactive").count(), 0);
    }

    #[test]
    fn the_eyes_are_dimmed_while_a_collection_is_solo() {
        assert_eq!(drawn(true).matches("Inactive").count(), 2);
    }

    #[test]
    fn a_collection_path_quotes_its_name() {
        assert_eq!(bone_collection_root("Rig", "Arm \"L\""), "armatures[\"Rig\"].collections_all[\"Arm \\\"L\\\"\"]");
    }
}
