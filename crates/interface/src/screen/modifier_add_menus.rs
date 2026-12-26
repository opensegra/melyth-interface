use std::collections::BTreeSet;

use melyth_action_values::asset_catalog::library_choices::BundledModifier;
use melyth_action_values::modifiers::grease_pencil_types::GREASE_PENCIL_MODIFIER_TYPES;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::rigging::node_tree::data::{NodeTreeData, NodeTreeType};
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::node_group_modifier::NodeGroupModifier;
use crate::popup::menu_list_spec::MenuRow;
use crate::screen::operator_enum_menus::{opens_enum_menu_over, operator_enum_rows};
use crate::screen::stroke_layer_menus::text_operation;

const OBJECT_MENU: &str = "OBJECT_MT_modifier_add";
const STRIP_MENU: &str = "SEQUENCER_MT_modifier_add";
const STRIP_CATALOGS_ROW: &str = "SEQUENCER_MT_modifier_add_root_catalogs";
const OBJECT_CATALOG_MENU: &str = "OBJECT_MT_add_modifier_catalog_assets";
const OBJECT_UNASSIGNED_MENU: &str = "OBJECT_MT_add_modifier_unassigned_assets";
const STRIP_UNASSIGNED_MENU: &str = "SEQUENCER_MT_add_modifier_unassigned_assets";
const GEOMETRY_NODES_ROW: &str = "object.modifier_add.nodes";
const UNASSIGNED_TITLE: &str = "Unassigned";
const UNASSIGNED_ICON: &str = "FILE_HIDDEN";
const NON_ASSETS_HEADING: &str = "Non-Assets";
const CATALOG_WITH_RECORDED_ASSETS: &str = "Generate";
const CATEGORY_MENUS: [(&str, &str); 6] = [
    ("OBJECT_MT_modifier_add_edit", "Edit"),
    ("OBJECT_MT_modifier_add_generate", "Generate"),
    ("OBJECT_MT_modifier_add_deform", "Deform"),
    ("OBJECT_MT_modifier_add_normals", "Normals"),
    ("OBJECT_MT_modifier_add_physics", "Physics"),
    ("OBJECT_MT_modifier_add_color", "Color"),
];
const GREASE_PENCIL_CATEGORIES: [(&str, &[&str]); 4] = [
    (
        "OBJECT_MT_modifier_add_edit",
        &[
            "GREASE_PENCIL_TEXTURE",
            "GREASE_PENCIL_TIME",
            "GREASE_PENCIL_VERTEX_WEIGHT_PROXIMITY",
            "GREASE_PENCIL_VERTEX_WEIGHT_ANGLE",
        ],
    ),
    (
        "OBJECT_MT_modifier_add_generate",
        &[
            "GREASE_PENCIL_ARRAY",
            "GREASE_PENCIL_BUILD",
            "GREASE_PENCIL_DASH",
            "GREASE_PENCIL_ENVELOPE",
            "GREASE_PENCIL_LENGTH",
            "LINEART",
            "GREASE_PENCIL_MIRROR",
            "GREASE_PENCIL_MULTIPLY",
            "GREASE_PENCIL_OUTLINE",
            "GREASE_PENCIL_SIMPLIFY",
            "GREASE_PENCIL_SUBDIV",
        ],
    ),
    (
        "OBJECT_MT_modifier_add_deform",
        &[
            "GREASE_PENCIL_ARMATURE",
            "GREASE_PENCIL_HOOK",
            "GREASE_PENCIL_LATTICE",
            "GREASE_PENCIL_NOISE",
            "GREASE_PENCIL_OFFSET",
            "GREASE_PENCIL_SHRINKWRAP",
            "GREASE_PENCIL_SMOOTH",
            "GREASE_PENCIL_THICKNESS",
        ],
    ),
    ("OBJECT_MT_modifier_add_color", &["GREASE_PENCIL_COLOR", "GREASE_PENCIL_OPACITY", "GREASE_PENCIL_TINT"]),
];

fn catalog_of_menu(menu: &str) -> Option<&'static str> {
    CATEGORY_MENUS.iter().find(|(listed, _)| *listed == menu).map(|(_, catalog)| *catalog)
}

fn is_modifier_menu(menu: &str) -> bool {
    menu == OBJECT_MENU || menu == STRIP_MENU || catalog_of_menu(menu).is_some()
}

fn recorded_catalogs(kind: ObjectType) -> &'static [&'static str] {
    match kind {
        ObjectType::Mesh => &["Edit", "Generate", "Deform", "Normals", "Physics"],
        ObjectType::Curve | ObjectType::Text => &["Edit", "Generate", "Deform", "Physics"],
        ObjectType::Volume => &["Generate", "Deform"],
        ObjectType::GreasePencil => &["Generate"],
        _ => &[],
    }
}

fn runs_geometry_nodes(kind: ObjectType) -> bool {
    matches!(
        kind,
        ObjectType::Empty
            | ObjectType::Mesh
            | ObjectType::Curve
            | ObjectType::HairCurves
            | ObjectType::Text
            | ObjectType::Volume
            | ObjectType::PointCloud
            | ObjectType::GreasePencil
    )
}

fn separated(mut rows: Vec<MenuRow>) -> Vec<MenuRow> {
    if let Some(first) = rows.first_mut() {
        first.starts_group = true;
    }

    rows
}

fn submenu_row(key: String, label: &str, submenu: Vec<MenuRow>) -> MenuRow {
    MenuRow { key, label: label.to_owned(), enabled: !submenu.is_empty(), submenu, ..MenuRow::default() }
}

fn group_row(label: &str, group: NodeGroupModifier) -> MenuRow {
    MenuRow {
        key: group.control_id(),
        label: label.to_owned(),
        operation: Some(ChoiceMenuOperation::Session(PressedOperation::NodeGroupModifier(group))),
        ..MenuRow::default()
    }
}

fn unassigned_rows(menu: &str, mut groups: Vec<(String, NodeGroupModifier)>) -> Vec<MenuRow> {
    if groups.is_empty() {
        return Vec::new();
    }

    groups.sort_by(|first, second| first.0.cmp(&second.0));

    let heading = MenuRow { label: NON_ASSETS_HEADING.to_owned(), heading: true, enabled: false, ..MenuRow::default() };
    let listed =
        std::iter::once(heading).chain(groups.into_iter().map(|(name, group)| group_row(&name, group))).collect();
    let unassigned = submenu_row(menu.to_owned(), UNASSIGNED_TITLE, listed);

    separated(vec![MenuRow { icon: Some(UNASSIGNED_ICON.to_owned()), ..unassigned }])
}

fn grease_pencil_row(type_identifier: &str) -> Option<MenuRow> {
    let info = GREASE_PENCIL_MODIFIER_TYPES.iter().find(|info| info.type_identifier == type_identifier)?;
    let choice = type_identifier.to_ascii_lowercase();

    Some(MenuRow {
        key: format!("{}.{choice}", OperatorId::OBJECT_MODIFIER_ADD.idname()),
        label: info.name.to_owned(),
        icon: Some(info.icon.to_owned()),
        operation: text_operation(OperatorId::OBJECT_MODIFIER_ADD, &choice),
        ..MenuRow::default()
    })
}

fn grease_pencil_rows(menu: &str) -> Vec<MenuRow> {
    GREASE_PENCIL_CATEGORIES
        .iter()
        .filter(|(listed, _)| *listed == menu)
        .flat_map(|(_, kinds)| kinds.iter().filter_map(|kind| grease_pencil_row(kind)))
        .collect()
}

fn is_local_group(tree: &NodeTreeData, tree_type: NodeTreeType) -> bool {
    tree.tree_type == tree_type && !tree.embedded && tree.asset_source.is_none()
}

struct ObjectModifiers {
    kind: ObjectType,
    assets: Vec<BundledModifier>,
    groups: Vec<(String, NodeGroupModifier)>,
}

impl ObjectModifiers {
    fn of(engine: &dyn SnapshotReads) -> Option<ObjectModifiers> {
        let kind = engine.active_object_type()?;
        let mut assets = engine.asset_libraries().bundled_modifiers;
        let groups = engine
            .node_trees()
            .into_iter()
            .filter(|tree| tree.is_modifier && is_local_group(tree, NodeTreeType::Geometry))
            .map(|tree| {
                let group = NodeGroupModifier::ObjectGroup { tree: tree.id.0, name: tree.name.clone() };

                (tree.name.clone(), group)
            })
            .collect();

        assets.sort_by(|first, second| first.name.cmp(&second.name));

        Some(ObjectModifiers { kind, assets, groups })
    }

    fn catalog_rows(&self, catalog: &str) -> Vec<MenuRow> {
        let prefix = format!("{catalog}/");
        let held = self
            .assets
            .iter()
            .filter(|asset| asset.catalog == catalog)
            .map(|asset| group_row(&asset.name, NodeGroupModifier::BundledAsset { key: asset.key.clone() }));
        let children: BTreeSet<&str> = self
            .assets
            .iter()
            .filter_map(|asset| asset.catalog.strip_prefix(prefix.as_str()))
            .filter_map(|rest| rest.split('/').next())
            .collect();
        let nested = children.into_iter().map(|child| self.catalog_submenu(&format!("{prefix}{child}"), child));

        held.chain(nested).collect()
    }

    fn catalog_submenu(&self, catalog: &str, title: &str) -> MenuRow {
        submenu_row(format!("{OBJECT_CATALOG_MENU}.{catalog}"), title, self.catalog_rows(catalog))
    }

    fn root_rows(&self) -> Vec<MenuRow> {
        if !runs_geometry_nodes(self.kind) {
            return Vec::new();
        }

        let recorded = recorded_catalogs(self.kind);
        let roots: BTreeSet<&str> = self
            .assets
            .iter()
            .filter_map(|asset| asset.catalog.split('/').next())
            .filter(|root| !root.is_empty() && !recorded.contains(root))
            .collect();
        let catalogs = roots.into_iter().map(|root| self.catalog_submenu(root, root)).collect();
        let mut rows = separated(catalogs);

        rows.extend(unassigned_rows(OBJECT_UNASSIGNED_MENU, self.groups.clone()));

        rows
    }

    fn fill_category(&self, menu: &str, rows: &mut Vec<MenuRow>) {
        if self.kind == ObjectType::GreasePencil {
            *rows = grease_pencil_rows(menu);
        }

        let Some(catalog) = catalog_of_menu(menu).filter(|catalog| *catalog != CATALOG_WITH_RECORDED_ASSETS) else {
            return;
        };

        let added = self.catalog_rows(catalog);

        rows.extend(if rows.is_empty() { added } else { separated(added) });
    }

    fn fill_menu(&self, rows: &mut Vec<MenuRow>) {
        if self.kind == ObjectType::GreasePencil {
            rows.retain(|row| catalog_of_menu(&row.key).is_none());

            let categories = GREASE_PENCIL_CATEGORIES.iter().map(|(menu, _)| {
                submenu_row((*menu).to_owned(), catalog_of_menu(menu).unwrap_or_default(), Vec::new())
            });

            rows.splice(0..0, categories);
        }

        for row in rows.iter_mut().filter(|row| catalog_of_menu(&row.key).is_some()) {
            let menu = row.key.clone();

            self.fill_category(&menu, &mut row.submenu);

            row.enabled = !row.submenu.is_empty();
        }

        let place = rows.iter().position(|row| row.key == GEOMETRY_NODES_ROW).unwrap_or(rows.len());

        if let Some(nodes) = rows.get_mut(place) {
            nodes.starts_group = place > 0;
        }

        rows.splice(place..place, self.root_rows());
    }
}

fn strip_groups(trees: &[&NodeTreeData]) -> Vec<(String, NodeGroupModifier)> {
    trees
        .iter()
        .filter(|tree| tree.is_strip_modifier == Some(true) && is_local_group(tree, NodeTreeType::Compositor))
        .map(|tree| {
            let group = NodeGroupModifier::StripGroup { tree: tree.id.0, name: tree.name.clone() };

            (tree.name.clone(), group)
        })
        .collect()
}

fn fill_strip_menu(rows: &mut Vec<MenuRow>, engine: &dyn SnapshotReads) {
    let replaced = [OperatorId::SEQUENCER_STRIP_MODIFIER_ADD.idname(), STRIP_CATALOGS_ROW];

    rows.retain(|row| !replaced.contains(&row.key.as_str()));

    let kinds = opens_enum_menu_over(engine, OperatorId::SEQUENCER_STRIP_MODIFIER_ADD, &OperatorChoice::NONE);
    let Some(kinds) = kinds else { return };
    let mut added = operator_enum_rows(&kinds);

    if !rows.is_empty() {
        added = separated(added);
    }

    rows.extend(added);
    rows.extend(unassigned_rows(STRIP_UNASSIGNED_MENU, strip_groups(&engine.node_trees())));
}

fn fill_modifier_menu(menu: &str, rows: &mut Vec<MenuRow>, engine: &dyn SnapshotReads) {
    if menu == STRIP_MENU {
        return fill_strip_menu(rows, engine);
    }

    let Some(modifiers) = ObjectModifiers::of(engine) else { return };

    if menu == OBJECT_MENU {
        modifiers.fill_menu(rows);
    } else {
        modifiers.fill_category(menu, rows);
    }
}

pub fn place_modifier_rows(menu: Option<&str>, rows: &mut Vec<MenuRow>, engine: &dyn SnapshotReads) {
    if let Some(menu) = menu.filter(|menu| is_modifier_menu(menu)) {
        return fill_modifier_menu(menu, rows, engine);
    }

    for row in rows {
        let key = row.key.clone();

        place_modifier_rows(Some(&key), &mut row.submenu, engine);

        if is_modifier_menu(&key) {
            row.enabled = !row.submenu.is_empty();
            row.arrives = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::node_tree::id::NodeTreeId;

    fn asset(name: &str, catalog: &str) -> BundledModifier {
        BundledModifier { key: name.to_lowercase(), name: name.to_owned(), catalog: catalog.to_owned() }
    }

    fn modifiers(kind: ObjectType) -> ObjectModifiers {
        let assets = vec![asset("Array", "Generate"), asset("Curl", "Hair/Deformation"), asset("Smooth", "Normals")];
        let group = NodeGroupModifier::ObjectGroup { tree: 7, name: "Mine".to_owned() };

        ObjectModifiers { kind, assets, groups: vec![("Mine".to_owned(), group)] }
    }

    fn menu_rows() -> Vec<MenuRow> {
        vec![
            submenu_row("OBJECT_MT_modifier_add_generate".to_owned(), "Generate", vec![MenuRow::default()]),
            submenu_row("OBJECT_MT_modifier_add_normals".to_owned(), "Normals", Vec::new()),
            MenuRow { key: GEOMETRY_NODES_ROW.to_owned(), label: "Geometry Nodes".to_owned(), ..MenuRow::default() },
        ]
    }

    fn labels(rows: &[MenuRow]) -> Vec<&str> {
        rows.iter().map(|row| row.label.as_str()).collect()
    }

    #[test]
    fn a_mesh_lists_assets_in_their_categories_and_other_catalogs_before_geometry_nodes() {
        let mut rows = menu_rows();

        modifiers(ObjectType::Mesh).fill_menu(&mut rows);

        assert_eq!(labels(&rows), ["Generate", "Normals", "Hair", "Unassigned", "Geometry Nodes"]);
        assert_eq!(rows[0].submenu.len(), 1);
        assert_eq!(labels(&rows[1].submenu), ["Smooth"]);
        assert_eq!(labels(&rows[2].submenu), ["Deformation"]);
        assert_eq!(labels(&rows[2].submenu[0].submenu), ["Curl"]);
        assert_eq!(labels(&rows[3].submenu), [NON_ASSETS_HEADING, "Mine"]);
        assert!(rows[2].starts_group && rows[3].starts_group && rows[4].starts_group);
    }

    #[test]
    fn a_grease_pencil_object_lists_its_own_kinds() {
        let mut rows = menu_rows();

        modifiers(ObjectType::GreasePencil).fill_menu(&mut rows);

        assert_eq!(labels(&rows)[..4], ["Edit", "Generate", "Deform", "Color"]);
        assert_eq!(rows[1].submenu.len(), 11);
        assert_eq!(rows[3].submenu[1].key, "object.modifier_add.grease_pencil_opacity");
        assert!(rows[..4].iter().all(|row| row.enabled));
    }

    #[test]
    fn every_grease_pencil_kind_has_a_row() {
        let listed: usize = GREASE_PENCIL_CATEGORIES.iter().map(|(_, kinds)| kinds.len()).sum();
        let shown: usize = GREASE_PENCIL_CATEGORIES.iter().map(|(menu, _)| grease_pencil_rows(menu).len()).sum();

        assert_eq!(shown, listed);
    }

    #[test]
    fn an_object_without_geometry_nodes_lists_no_other_catalogs() {
        assert!(modifiers(ObjectType::Lattice).root_rows().is_empty());
    }

    #[test]
    fn a_strip_lists_only_the_groups_made_for_strips() {
        let tree = |id: u64, name: &str, is_strip_modifier: Option<bool>| {
            let mut tree = NodeTreeData::new(NodeTreeId(id), name, NodeTreeType::Compositor);

            tree.is_strip_modifier = is_strip_modifier;

            tree
        };
        let (glow, scene) = (tree(1, "Glow", Some(true)), tree(2, "Scene", None));
        let groups = strip_groups(&[&glow, &scene]);

        assert_eq!(groups, [("Glow".to_owned(), NodeGroupModifier::StripGroup { tree: 1, name: "Glow".to_owned() })]);
    }
}
