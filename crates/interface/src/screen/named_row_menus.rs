use melyth_action_values::operator_connection::OperatorId;
use melyth_engine_session::part_lists::NamedRows;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::MenuRow;
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::region::collection_importer_rows::{IMPORTER_HANDLERS, importer_title};
use crate::screen::menu_row_states::drop_rows_of_other_states;
use crate::screen::menu_row_titles::choose_row_titles;
use crate::screen::modifier_add_menus::place_modifier_rows;
use crate::screen::node_tool_menu::node_tool_rows;
use crate::screen::stroke_layer_menus::text_operation;
use crate::viewport_chrome::melyth_header_menus::NODE_TOOLS_MENU;

const ACTIVE_MATERIAL_ICON: &str = "LAYER_ACTIVE";
const OTHER_MATERIAL_ICON: &str = "BLANK1";
const NO_MATERIALS: &str = "No Materials";
const SET_INDEX: &str = "wm.context_set_int.active_object.data";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NamedMenu {
    UvMaps { index_path: &'static str },
    ActiveMaterial,
    AssignMaterial,
    NodeTools,
    AddImporter,
}

impl NamedMenu {
    fn of_id(menu: &str) -> Option<NamedMenu> {
        match menu {
            "VIEW3D_MT_tools_projectpaint_clone" => Some(Self::UvMaps { index_path: "uv_layer_clone_index" }),
            "VIEW3D_MT_tools_projectpaint_stencil" => Some(Self::UvMaps { index_path: "uv_layer_stencil_index" }),
            "VIEW3D_MT_tools_projectpaint_uvlayer" => Some(Self::UvMaps { index_path: "uv_layers.active_index" }),
            "VIEW3D_MT_greasepencil_material_active" => Some(Self::ActiveMaterial),
            "VIEW3D_MT_grease_pencil_assign_material" => Some(Self::AssignMaterial),
            NODE_TOOLS_MENU => Some(Self::NodeTools),
            "COLLECTION_MT_importer_add" => Some(Self::AddImporter),
            _ => None,
        }
    }

    fn rows(self, engine: &dyn SnapshotReads) -> Vec<MenuRow> {
        match self {
            Self::UvMaps { index_path } => uv_map_rows(&uv_maps_of(engine), index_path),
            Self::ActiveMaterial => active_material_rows(&material_slots_of(engine)),
            Self::AssignMaterial => assign_material_rows(&material_slots_of(engine)),
            Self::NodeTools => node_tool_rows(engine),
            Self::AddImporter => importer_rows(),
        }
    }
}

fn importer_rows() -> Vec<MenuRow> {
    IMPORTER_HANDLERS
        .into_iter()
        .map(|handler| MenuRow {
            key: format!("{}.{handler}", OperatorId::COLLECTION_IMPORTER_ADD.idname()),
            label: importer_title(handler),
            operation: text_operation(OperatorId::COLLECTION_IMPORTER_ADD, handler),
            ..MenuRow::default()
        })
        .collect()
}

fn uv_maps_of(engine: &dyn SnapshotReads) -> NamedRows {
    engine
        .active_part()
        .and_then(|part| engine.part_lists(part).mesh_layers)
        .map(|layers| layers.uv_maps)
        .unwrap_or_default()
}

fn material_slots_of(engine: &dyn SnapshotReads) -> NamedRows {
    engine.node_editor_object().map(|object| object.material_slots).unwrap_or_default()
}

fn uv_map_rows(uv_maps: &NamedRows, index_path: &str) -> Vec<MenuRow> {
    uv_maps
        .names
        .iter()
        .enumerate()
        .map(|(index, name)| {
            let key = format!("{SET_INDEX}.{index_path}.value_{index}");
            let operation = PressedOperation::parsed(&key).map(ChoiceMenuOperation::Session);

            MenuRow { key, label: name.clone(), operation, ..MenuRow::default() }
        })
        .collect()
}

fn material_row(operator: OperatorId, name: &str, icon: Option<&str>) -> MenuRow {
    MenuRow {
        key: format!("{}.{name}", operator.idname()),
        label: name.to_owned(),
        icon: icon.map(str::to_owned),
        operation: text_operation(operator, name),
        ..MenuRow::default()
    }
}

fn filled_slots(slots: &NamedRows) -> impl Iterator<Item = (usize, &String)> {
    slots.names.iter().enumerate().filter(|(_, name)| !name.is_empty())
}

fn active_material_rows(slots: &NamedRows) -> Vec<MenuRow> {
    filled_slots(slots).map(|(_, name)| material_row(OperatorId::GREASE_PENCIL_SET_MATERIAL, name, None)).collect()
}

fn assign_material_rows(slots: &NamedRows) -> Vec<MenuRow> {
    if slots.names.is_empty() {
        return vec![MenuRow { label: NO_MATERIALS.to_owned(), enabled: false, ..MenuRow::default() }];
    }

    let active = slots.active.and_then(|index| slots.names.get(index));

    filled_slots(slots)
        .map(|(_, name)| {
            let icon = if active == Some(name) { ACTIVE_MATERIAL_ICON } else { OTHER_MATERIAL_ICON };

            material_row(OperatorId::GREASE_PENCIL_STROKE_MATERIAL_SET, name, Some(icon))
        })
        .collect()
}

fn fill_submenus(rows: &mut [MenuRow], rows_of: &dyn Fn(NamedMenu) -> Vec<MenuRow>) {
    for row in rows {
        match NamedMenu::of_id(&row.key) {
            Some(menu) => {
                row.submenu = rows_of(menu);
                row.enabled = !row.submenu.is_empty();
                row.arrives = None;
            }
            None => fill_submenus(&mut row.submenu, rows_of),
        }
    }
}

pub fn list_engine_rows(menu: Option<&str>, rows: &mut Vec<MenuRow>, engine: &dyn SnapshotReads) {
    drop_rows_of_other_states(rows, engine);
    choose_row_titles(menu, rows, engine);
    place_modifier_rows(menu, rows, engine);

    match menu.and_then(NamedMenu::of_id) {
        Some(named) => *rows = named.rows(engine),
        None => fill_submenus(rows, &|named| named.rows(engine)),
    }
}

pub fn list_named_rows(spec: &mut PopupSpec, engine: &dyn SnapshotReads) {
    let PopupContent::MenuList(list) = &mut spec.content else { return };

    list_engine_rows(list.searched_menu.as_deref(), &mut list.rows, engine);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(names: &[&str], active: Option<usize>) -> NamedRows {
        NamedRows { names: names.iter().map(|name| (*name).to_owned()).collect(), active }
    }

    fn labels(rows: &[MenuRow]) -> Vec<&str> {
        rows.iter().map(|row| row.label.as_str()).collect()
    }

    #[test]
    fn a_uv_map_menu_lists_the_mesh_s_own_maps_and_each_row_picks_its_place() {
        let rows = uv_map_rows(&named(&["Base", "Decal"], Some(0)), "uv_layer_clone_index");

        assert_eq!(labels(&rows), ["Base", "Decal"]);
        assert_eq!(rows[1].key, "wm.context_set_int.active_object.data.uv_layer_clone_index.value_1");
        assert!(rows.iter().all(|row| row.enabled && row.operation.is_some()));
    }

    #[test]
    fn the_importer_menu_offers_every_format() {
        let rows = importer_rows();

        assert_eq!(rows.len(), IMPORTER_HANDLERS.len());
        assert_eq!(rows[2].key, "collection.importer_add.IO_FH_obj");
        assert_eq!(rows[2].label, "Wavefront OBJ");
        assert!(rows.iter().all(|row| row.enabled && row.operation.is_some()));
    }

    #[test]
    fn the_assign_menu_marks_the_active_material_and_leaves_out_empty_slots() {
        let rows = assign_material_rows(&named(&["Ink", "", "Fill.001"], Some(2)));

        assert_eq!(labels(&rows), ["Ink", "Fill.001"]);
        assert_eq!(rows[0].icon.as_deref(), Some(OTHER_MATERIAL_ICON));
        assert_eq!(rows[1].icon.as_deref(), Some(ACTIVE_MATERIAL_ICON));
        assert_eq!(rows[1].operation, text_operation(OperatorId::GREASE_PENCIL_STROKE_MATERIAL_SET, "Fill.001"));
    }

    #[test]
    fn an_object_without_slots_says_so_only_in_the_assign_menu() {
        let rows = assign_material_rows(&NamedRows::default());

        assert_eq!(labels(&rows), [NO_MATERIALS]);
        assert!(!rows[0].enabled);
        assert!(active_material_rows(&NamedRows::default()).is_empty());
    }

    #[test]
    fn a_submenu_is_filled_inside_the_menu_that_holds_it() {
        let inner = MenuRow { key: "VIEW3D_MT_grease_pencil_assign_material".to_owned(), ..MenuRow::default() };
        let mut rows = vec![MenuRow { key: "outer".to_owned(), submenu: vec![inner], ..MenuRow::default() }];

        fill_submenus(&mut rows, &|menu| {
            assert_eq!(menu, NamedMenu::AssignMaterial);

            assign_material_rows(&named(&["Ink"], None))
        });

        assert_eq!(labels(&rows[0].submenu[0].submenu), ["Ink"]);
        assert!(rows[0].submenu[0].enabled);
    }
}
