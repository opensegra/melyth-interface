use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_document_tools::model::other::Project;
use melyth_interface_draw::point_rect::PointRect;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::screen::operator_enum_menu::OperatorEnumMenu;
use crate::screen::operator_enum_menu_rows::OPERATOR_ENUM_MENUS;

const ALL_COLLECTIONS_LABEL: &str = "All Collections";
const SCENE_COLLECTION_MENUS: [OperatorId; 3] = [
    OperatorId::COLLECTION_OBJECTS_ADD_ACTIVE,
    OperatorId::COLLECTION_OBJECTS_REMOVE,
    OperatorId::COLLECTION_OBJECTS_REMOVE_ACTIVE,
];

#[derive(Clone, Debug, PartialEq)]
pub struct OperatorEnumItem {
    pub choice: OperatorChoice,
    pub label: String,
    pub starts_group: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenedEnumMenu {
    pub operator: OperatorId,
    pub title: &'static str,
    pub items: Vec<OperatorEnumItem>,
}

pub fn operator_enum_menu_of(operator: OperatorId) -> Option<&'static OperatorEnumMenu> {
    let index = OPERATOR_ENUM_MENUS.binary_search_by_key(&operator, |menu| menu.operator).ok()?;

    Some(&OPERATOR_ENUM_MENUS[index])
}

pub fn opens_enum_menu(operator: OperatorId, choice: &OperatorChoice, project: &Project) -> Option<OpenedEnumMenu> {
    let menu = operator_enum_menu_of(operator)?;

    if !choice.is_empty() {
        return None;
    }

    let items = match menu.dynamic {
        true => scene_enum_items(menu.operator, project)?,
        false => fixed_enum_items(menu),
    };

    (!items.is_empty()).then_some(OpenedEnumMenu { operator: menu.operator, title: menu.title, items })
}

pub fn opens_enum_menu_over(
    snapshot: &EngineSnapshot,
    operator: OperatorId,
    choice: &OperatorChoice,
) -> Option<OpenedEnumMenu> {
    opens_enum_menu(operator, choice, snapshot.project())
}

fn fixed_enum_items(menu: &OperatorEnumMenu) -> Vec<OperatorEnumItem> {
    menu.items
        .iter()
        .map(|(identifier, label)| OperatorEnumItem {
            choice: OperatorChoice::parse_choice(identifier),
            label: (*label).to_owned(),
            starts_group: false,
        })
        .collect()
}

fn scene_enum_items(operator: OperatorId, project: &Project) -> Option<Vec<OperatorEnumItem>> {
    if !SCENE_COLLECTION_MENUS.contains(&operator) {
        return None;
    }

    let Some(active) = project.selection().active else { return Some(Vec::new()) };

    let holding = project.collections_holding_by_name(active);
    let mut items = Vec::with_capacity(holding.len() + 1);

    if holding.len() >= 2 {
        items.push(OperatorEnumItem {
            choice: OperatorChoice::of_word(ChoiceWord::All),
            label: ALL_COLLECTIONS_LABEL.to_owned(),
            starts_group: false,
        });
    }

    for (index, collection) in holding.iter().enumerate() {
        items.push(OperatorEnumItem {
            choice: OperatorChoice::of_parts(vec![ChoicePart::Number {
                word: ChoiceWord::CollectionIndex,
                number: index as f64,
            }]),
            label: collection.name.clone(),
            starts_group: index == 0 && holding.len() >= 2,
        });
    }

    Some(items)
}

pub fn operator_enum_popup_spec(menu: &OpenedEnumMenu, below: PointRect, confine: PointRect) -> PopupSpec {
    let rows = menu
        .items
        .iter()
        .map(|enum_item| MenuRow {
            key: format!("{}.{}", menu.operator.idname(), enum_item.choice.text()),
            label: enum_item.label.clone(),
            starts_group: enum_item.starts_group,
            operation: Some(ChoiceMenuOperation::Session(PressedOperation::Operator {
                operator: menu.operator,
                choice: enum_item.choice.clone(),
            })),
            ..MenuRow::default()
        })
        .collect();

    PopupSpec {
        anchor: spec_rect(below),
        confine: spec_rect(confine),
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(menu.title.to_owned()),
            rows,
            ..MenuListSpec::default()
        }),
    }
}

fn spec_rect(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::rigging::collection::{Collection, CollectionId};
    use melyth_document_tools::model::project_assembly::ProjectAssembly;

    fn start_project() -> Project {
        Project::default()
    }

    #[test]
    fn the_rows_are_sorted_so_an_operator_is_found_by_binary_search() {
        assert!(OPERATOR_ENUM_MENUS.windows(2).all(|pair| pair[0].operator < pair[1].operator));
    }

    #[test]
    fn select_similar_in_armature_edit_mode_opens_the_reference_s_ten_types() {
        let menu = opens_enum_menu(OperatorId::ARMATURE_SELECT_SIMILAR, &OperatorChoice::NONE, &start_project());

        assert_eq!(menu.as_ref().map(|menu| menu.title), Some("Select Similar"));
        assert_eq!(menu.as_ref().map(|menu| menu.items.len()), Some(10));
        assert_eq!(menu.and_then(|menu| menu.items.first().map(|enum_item| enum_item.label.clone())), Some("Children".to_owned()));
    }

    #[test]
    fn a_row_that_sets_the_value_runs_the_operator_without_a_menu() {
        let chosen = OperatorChoice::parse_choice("length");

        assert_eq!(opens_enum_menu(OperatorId::ARMATURE_SELECT_SIMILAR, &chosen, &start_project()), None);
    }

    #[test]
    fn each_popup_row_runs_the_operator_with_its_value() {
        let Some(menu) = opens_enum_menu(OperatorId::GREASE_PENCIL_DISSOLVE, &OperatorChoice::NONE, &start_project())
        else {
            panic!("grease_pencil.dissolve opens a menu in the reference");
        };

        let unit = PointRect { x: 0.0, y: 0.0, width: 100.0, height: 100.0 };
        let spec = operator_enum_popup_spec(&menu, unit, unit);
        let PopupContent::MenuList(list) = spec.content else { panic!("an operator menu is a menu list") };

        assert_eq!(list.rows.len(), menu.items.len());
        assert_eq!(
            list.rows.first().and_then(|row| row.operation.clone()),
            Some(ChoiceMenuOperation::Session(PressedOperation::Operator {
                operator: OperatorId::GREASE_PENCIL_DISSOLVE,
                choice: menu.items[0].choice.clone(),
            }))
        );
    }

    #[test]
    fn remove_from_collection_lists_the_active_object_s_collections_by_name() {
        let startup = Project::startup();
        let Some(cube) = startup.selection().active else { panic!("the start scene has an active cube") };

        let mut assembly = ProjectAssembly::starting_from(startup);

        assembly.collections_mut().push(Collection {
            id: CollectionId(9001),
            name: "apple".to_owned(),
            objects: vec![cube],
            ..Collection::default()
        });

        let project = assembly.finish();
        let menu = opens_enum_menu(OperatorId::COLLECTION_OBJECTS_REMOVE, &OperatorChoice::NONE, &project);
        let labels: Vec<String> =
            menu.iter().flat_map(|menu| menu.items.iter().map(|enum_item| enum_item.label.clone())).collect();

        assert_eq!(
            labels,
            ["All Collections", "apple", "Collection"],
            "two or more collections add All Collections first, then each by name (object_collection.cc:59-110)"
        );
        assert_eq!(
            menu.map(|menu| menu.items[1].choice.text()),
            Some("collection_index_0".to_owned()),
            "the value is the index among the collections that hold the active object"
        );
    }

    #[test]
    fn the_start_scene_s_cube_is_removed_from_its_one_collection_through_a_menu() {
        let menu = opens_enum_menu(OperatorId::COLLECTION_OBJECTS_REMOVE, &OperatorChoice::NONE, &Project::startup());
        let labels: Vec<String> =
            menu.iter().flat_map(|menu| menu.items.iter().map(|enum_item| enum_item.label.clone())).collect();

        assert_eq!(labels, ["Collection"], "Ctrl Alt G opens the menu and registers nothing until a choice");
    }

    #[test]
    fn a_scene_menu_with_no_active_object_opens_nothing() {
        assert_eq!(opens_enum_menu(OperatorId::COLLECTION_OBJECTS_ADD_ACTIVE, &OperatorChoice::NONE, &start_project()), None);
    }
}
