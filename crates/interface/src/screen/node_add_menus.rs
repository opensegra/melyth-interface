use melyth_action_values::rigging::node_tree::id::NodeTreeId;
use melyth_action_values::rigging::node_tree_data::ShaderOwner;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_action_values::scripting::texture::node::group_id::TextureNodeGroupId;
use melyth_actions::node_operations::node_add_menus::{NodeAddEntry, NodeAddMenus, NodeAddPlace};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use crate::operations::new_node::NewNode;
use crate::operations::node_editor_operator::NodeEditorOperator;
use crate::popup::menu_list_spec::MenuRow;
use crate::view_state::node_editor_place::NodeEditorPlace;

const ADD_CONTENTS: &str = "_node_add_all";
const SWAP_CONTENTS: &str = "_node_swap_all";
const SWAP_MENU_SUFFIX: &str = ".swap";
const NEW_GROUP_ICON: &str = "ADD";
const DEEPEST_MENU: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NodeMenuUse {
    Add,
    Swap,
}

impl NodeMenuUse {
    fn of_contents(key: &str) -> Option<NodeMenuUse> {
        if key.ends_with(ADD_CONTENTS) {
            return Some(NodeMenuUse::Add);
        }

        key.ends_with(SWAP_CONTENTS).then_some(NodeMenuUse::Swap)
    }

    fn operator(self, node: NewNode) -> NodeEditorOperator {
        match self {
            NodeMenuUse::Add => NodeEditorOperator::AddNew { node, location: None },
            NodeMenuUse::Swap => NodeEditorOperator::SwapFor { node },
        }
    }

    fn menu_key(self, menu: &str) -> String {
        match self {
            NodeMenuUse::Add => menu.to_owned(),
            NodeMenuUse::Swap => format!("{menu}{SWAP_MENU_SUFFIX}"),
        }
    }
}

fn shader_owner_of(engine: &dyn SnapshotReads, place: &NodeEditorPlace) -> ShaderOwner {
    let edits_a_light =
        || engine.node_editor_object().is_some_and(|object| matches!(object.kind, ObjectKind::Light { .. }));

    match place.shader_kind {
        ShaderTreeKind::World => ShaderOwner::World,
        ShaderTreeKind::LineStyle => ShaderOwner::LineStyle,
        ShaderTreeKind::Object if edits_a_light() => ShaderOwner::Light,
        ShaderTreeKind::Object => ShaderOwner::Material,
    }
}

pub fn node_add_place_of(engine: &dyn SnapshotReads, place: &NodeEditorPlace) -> Option<NodeAddPlace> {
    if place.kind == NodeEditorKind::TextureNodes {
        return Some(NodeAddPlace::Texture { group: place.tree().map(TextureNodeGroupId) });
    }

    Some(NodeAddPlace::Tree { tree: NodeTreeId(place.tree()?), shader_owner: shader_owner_of(engine, place) })
}

pub fn holds_node_menus(rows: &[MenuRow]) -> bool {
    rows.iter().any(|row| NodeMenuUse::of_contents(&row.key).is_some() || holds_node_menus(&row.submenu))
}

fn node_row(title: &str, node: NewNode, used: NodeMenuUse) -> MenuRow {
    let icon = (node == NewNode::EmptyGroup).then(|| NEW_GROUP_ICON.to_owned());
    let operator = used.operator(node);

    MenuRow {
        key: format!("{}.{title}", operator.operator_id()),
        label: title.to_owned(),
        icon,
        operation: Some(ChoiceMenuOperation::Session(PressedOperation::NodeEditor(operator))),
        ..MenuRow::default()
    }
}

fn row_of_entry(menus: &NodeAddMenus, entry: &NodeAddEntry, used: NodeMenuUse, depth: usize) -> Option<MenuRow> {
    let row = match entry {
        NodeAddEntry::Separator => return None,
        NodeAddEntry::Menu { title, menu } => {
            let submenu = rows_of_menu(menus, menu, used, depth + 1);

            if submenu.is_empty() {
                return None;
            }

            MenuRow { key: used.menu_key(menu), label: title.clone(), submenu, ..MenuRow::default() }
        }
        NodeAddEntry::Label { title } => {
            MenuRow { label: title.clone(), heading: true, enabled: false, ..MenuRow::default() }
        }
        NodeAddEntry::Planned { title, arrives } => {
            MenuRow { label: title.clone(), arrives: Some(arrives.clone()), enabled: false, ..MenuRow::default() }
        }
        NodeAddEntry::Node { title, idname, settings } => {
            node_row(title, NewNode::Node { idname: idname.clone(), settings: settings.clone() }, used)
        }
        NodeAddEntry::Zone { title, input_idname, output_idname, adds_geometry_link } => {
            let zone = NewNode::Zone {
                input_idname: input_idname.clone(),
                output_idname: output_idname.clone(),
                adds_geometry_link: *adds_geometry_link,
            };

            node_row(title, zone, used)
        }
        NodeAddEntry::EmptyGroup { title } => node_row(title, NewNode::EmptyGroup, used),
        NodeAddEntry::TypedBundle { title } => node_row(title, NewNode::TypedBundle, used),
        NodeAddEntry::Group { title, tree } => node_row(title, NewNode::Group { group: *tree }, used),
        NodeAddEntry::Asset { title, key } => node_row(title, NewNode::Asset { asset: key.clone() }, used),
    };

    Some(row)
}

fn rows_of_menu(menus: &NodeAddMenus, menu: &str, used: NodeMenuUse, depth: usize) -> Vec<MenuRow> {
    let Some(found) = menus.menus.get(menu).filter(|_| depth < DEEPEST_MENU) else { return Vec::new() };

    let mut rows: Vec<MenuRow> = Vec::new();
    let mut starts_group = false;

    for entry in &found.items {
        starts_group |= matches!(entry, NodeAddEntry::Separator) && !rows.is_empty();

        if let Some(row) = row_of_entry(menus, entry, used, depth) {
            rows.push(MenuRow { starts_group: std::mem::take(&mut starts_group), ..row });
        }
    }

    rows
}

pub fn place_node_menus(rows: &mut Vec<MenuRow>, menus: Option<&NodeAddMenus>) {
    let mut placed = false;

    for mut row in std::mem::take(rows) {
        let Some(used) = NodeMenuUse::of_contents(&row.key) else {
            if holds_node_menus(&row.submenu) {
                place_node_menus(&mut row.submenu, menus);
            }

            rows.push(row);

            continue;
        };

        if std::mem::replace(&mut placed, true) {
            continue;
        }

        let mut listed = menus.map(|menus| rows_of_menu(menus, &menus.root, used, 0)).unwrap_or_default();

        if let Some(first) = listed.first_mut() {
            first.starts_group = row.starts_group;
        }

        rows.extend(listed);
    }
}

pub fn searched_node_menu(menus: &NodeAddMenus, key: &str) -> Option<(String, Vec<MenuRow>)> {
    let (menu, used) = match key.strip_suffix(SWAP_MENU_SUFFIX) {
        Some(menu) => (menu, NodeMenuUse::Swap),
        None => (key, NodeMenuUse::Add),
    };
    let found = menus.menus.get(menu)?;

    Some((found.label.clone(), rows_of_menu(menus, menu, used, 0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_actions::node_operations::node_add_menus::NodeAddMenu;
    use std::collections::BTreeMap;

    const ROOT: &str = "NODE_MT_shader_node_add_all";

    fn menus() -> NodeAddMenus {
        let node = |title: &str| NodeAddEntry::Node {
            title: title.to_owned(),
            idname: "ShaderNodeMix".to_owned(),
            settings: Vec::new(),
        };
        let root = vec![
            NodeAddEntry::Menu { title: "Color".to_owned(), menu: "color".to_owned() },
            NodeAddEntry::Separator,
            NodeAddEntry::Menu { title: "Empty".to_owned(), menu: "empty".to_owned() },
            node("Mix"),
        ];

        NodeAddMenus {
            root: ROOT.to_owned(),
            menus: BTreeMap::from([
                (ROOT.to_owned(), NodeAddMenu { label: String::new(), items: root }),
                ("color".to_owned(), NodeAddMenu { label: "Color".to_owned(), items: vec![node("Mix Color")] }),
                ("empty".to_owned(), NodeAddMenu { label: "Empty".to_owned(), items: Vec::new() }),
            ]),
        }
    }

    fn contents(suffix: &str) -> Vec<MenuRow> {
        ["geometry", "compositor", "shader", "texture"]
            .iter()
            .map(|tree| MenuRow { key: format!("NODE_MT_{tree}{suffix}"), ..MenuRow::default() })
            .collect()
    }

    #[test]
    fn the_four_untitled_menus_become_the_shown_tree_s_rows() {
        let mut rows = contents(ADD_CONTENTS);

        place_node_menus(&mut rows, Some(&menus()));

        assert_eq!(rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), ["Color", "Mix"]);
        assert!(rows[1].starts_group);
        assert!(matches!(
            &rows[1].operation,
            Some(ChoiceMenuOperation::Session(PressedOperation::NodeEditor(NodeEditorOperator::AddNew {
                location: None,
                ..
            })))
        ));
    }

    #[test]
    fn a_nested_swap_menu_swaps_and_can_be_searched() {
        let mut rows = vec![MenuRow { submenu: contents(SWAP_CONTENTS), ..MenuRow::default() }];

        place_node_menus(&mut rows, Some(&menus()));

        let color = &rows[0].submenu[0];
        let Some((title, found)) = searched_node_menu(&menus(), &color.key) else { panic!("no menu {}", color.key) };

        assert_eq!(title, "Color");
        assert!(matches!(
            &found[0].operation,
            Some(ChoiceMenuOperation::Session(PressedOperation::NodeEditor(NodeEditorOperator::SwapFor { .. })))
        ));
    }

    #[test]
    fn without_a_tree_the_rows_go() {
        let mut rows = contents(ADD_CONTENTS);

        place_node_menus(&mut rows, None);

        assert!(rows.is_empty());
    }
}
