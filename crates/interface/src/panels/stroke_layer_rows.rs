use melyth_action_values::grease_pencil::grease_pencil_choices::GroupColorTag;
use melyth_engine_session::part_lists::{StrokeLayerLists, StrokeMaskRow, StrokeTreeNodeKind, StrokeTreeRow};

use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use crate::panels::tree_rows::{
    BLANK_ICON, HIDE_ICON, boxed_rows, disclosure, flat_row, icon_label, icon_toggle, indented, name_button,
};
use crate::region::path_key_quoting::quoted;

pub const LAYER_TREE_LIST: &str = "stroke_layer_tree";
pub const MASK_LAYERS_LIST: &str = "mask_layers";
pub const MASK_PATH_PREFIX: &str = "stroke_layer_mask.";
pub const MASK_HIDE: &str = "hide";
pub const MASK_INVERT: &str = "invert";

const LEAST_TREE_ROWS: usize = 6;
const LAYER_ICON: &str = "OUTLINER_DATA_GP_LAYER";
const GROUP_ICON: &str = "GREASEPENCIL_LAYER_GROUP";
const GROUP_COLOR_ICONS: [(GroupColorTag, &str); 8] = [
    (GroupColorTag::Color01, "LAYERGROUP_COLOR_01"),
    (GroupColorTag::Color02, "LAYERGROUP_COLOR_02"),
    (GroupColorTag::Color03, "LAYERGROUP_COLOR_03"),
    (GroupColorTag::Color04, "LAYERGROUP_COLOR_04"),
    (GroupColorTag::Color05, "LAYERGROUP_COLOR_05"),
    (GroupColorTag::Color06, "LAYERGROUP_COLOR_06"),
    (GroupColorTag::Color07, "LAYERGROUP_COLOR_07"),
    (GroupColorTag::Color08, "LAYERGROUP_COLOR_08"),
];
const MASKS_ICON: &str = "CLIPUV_HLT";
const ONION_ICON: &str = "ONIONSKIN_OFF";
const LOCK_ICON: &str = "UNLOCKED";
const INVERT_ICON: &str = "SELECT_INTERSECT";

pub fn stroke_data_root(data_name: &str) -> String {
    format!("grease_pencils[\"{}\"]", quoted(data_name))
}

pub fn tree_node_root(data_name: &str, row: &StrokeTreeRow) -> String {
    let collection = match row.kind {
        StrokeTreeNodeKind::Layer => "layers",
        StrokeTreeNodeKind::Group(_) => "layer_groups",
    };

    format!("{}.{collection}[\"{}\"]", stroke_data_root(data_name), quoted(&row.name))
}

fn icon_of(kind: StrokeTreeNodeKind) -> &'static str {
    match kind {
        StrokeTreeNodeKind::Layer => LAYER_ICON,
        StrokeTreeNodeKind::Group(tag) => {
            GROUP_COLOR_ICONS.iter().find(|(found, _)| *found == tag).map_or(GROUP_ICON, |(_, icon)| *icon)
        }
    }
}

fn tree_row(lists: &StrokeLayerLists, index: usize, row: &StrokeTreeRow) -> PanelRow {
    let root = tree_node_root(&lists.data_name, row);
    let disclosure = match row.kind {
        StrokeTreeNodeKind::Layer => icon_label(BLANK_ICON),
        StrokeTreeNodeKind::Group(_) => disclosure(&root, row.is_expanded),
    };
    let look = RowLook { dimmed: !row.is_editable, ..RowLook::PLAIN.pressed(lists.active_row == Some(index)) };
    let shown = flat_row(vec![
        disclosure,
        name_button(LAYER_TREE_LIST, index, (&row.name, Some(icon_of(row.kind))), look),
        icon_toggle(format!("{root}.use_masks"), "Use Masks", MASKS_ICON, row.parent.uses_masks),
        icon_toggle(format!("{root}.use_onion_skinning"), "Onion Skinning", ONION_ICON, row.parent.uses_onion_skinning),
        icon_toggle(format!("{root}.hide"), "Hide", HIDE_ICON, row.parent.is_visible),
        icon_toggle(format!("{root}.lock"), "Locked", LOCK_ICON, row.parent.is_unlocked),
    ]);

    indented(shown, row.depth)
}

pub fn layer_tree_node(lists: Option<&StrokeLayerLists>) -> PanelRow {
    let rows = lists
        .map(|lists| lists.tree.iter().enumerate().map(|(index, row)| tree_row(lists, index, row)).collect())
        .unwrap_or_default();

    boxed_rows(rows, LEAST_TREE_ROWS)
}

fn mask_row(lists: &StrokeLayerLists, index: usize, mask: &StrokeMaskRow) -> PanelRow {
    let look = RowLook::PLAIN.pressed(lists.active_mask == Some(index));

    flat_row(vec![
        name_button(MASK_LAYERS_LIST, index, (&mask.layer_name, None), look),
        icon_toggle(format!("{MASK_PATH_PREFIX}{index}.{MASK_INVERT}"), "Invert", INVERT_ICON, true),
        icon_toggle(format!("{MASK_PATH_PREFIX}{index}.{MASK_HIDE}"), "Hide", HIDE_ICON, true),
    ])
}

pub fn mask_list_node(lists: &StrokeLayerLists, least_rows: usize) -> PanelRow {
    let rows = lists.masks.iter().enumerate().map(|(index, mask)| mask_row(lists, index, mask)).collect();

    boxed_rows(rows, least_rows)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_engine_session::part_lists::StrokeTreeParent;

    fn row(name: &str, depth: usize, kind: StrokeTreeNodeKind) -> StrokeTreeRow {
        StrokeTreeRow {
            name: name.to_owned(),
            depth,
            kind,
            is_expanded: true,
            is_editable: true,
            parent: StrokeTreeParent {
                uses_masks: false,
                uses_onion_skinning: true,
                is_visible: true,
                is_unlocked: true,
            },
        }
    }

    fn lists() -> StrokeLayerLists {
        StrokeLayerLists {
            data_name: "Strokes".to_owned(),
            tree: vec![
                row("Ink", 0, StrokeTreeNodeKind::Group(GroupColorTag::Color02)),
                row("Lines \"A\"", 1, StrokeTreeNodeKind::Layer),
            ],
            active_row: Some(1),
            masks: vec![StrokeMaskRow { layer_name: "Fills".to_owned(), hidden: false, invert: true }],
            ..StrokeLayerLists::default()
        }
    }

    #[test]
    fn a_tree_row_is_indented_and_reads_its_own_node() {
        let drawn = format!("{:?}", layer_tree_node(Some(&lists())));

        assert!(drawn.contains("LAYERGROUP_COLOR_02"));
        assert!(drawn.contains("Indented { levels: 1"));
        assert_eq!(
            tree_node_root("Strokes", &lists().tree[1]),
            "grease_pencils[\"Strokes\"].layers[\"Lines \\\"A\\\"\"]"
        );
        assert_eq!(tree_node_root("Strokes", &lists().tree[0]), "grease_pencils[\"Strokes\"].layer_groups[\"Ink\"]");
    }

    #[test]
    fn a_toggle_the_parent_switches_off_is_dimmed() {
        let drawn = format!("{:?}", tree_row(&lists(), 1, &lists().tree[1]));

        assert_eq!(drawn.matches("Inactive").count(), 1);
    }

    #[test]
    fn short_lists_are_padded() {
        let PanelRow::Boxed { children } = mask_list_node(&lists(), 4) else { panic!("a list is boxed") };

        assert_eq!(children[0].child_rows().len(), 4);
    }
}
