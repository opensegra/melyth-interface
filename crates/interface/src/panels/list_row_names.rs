use melyth_action_values::document::scene_data::{STEREO_LEFT_NAME, STEREO_RIGHT_NAME};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::bone_collection_rows::BONE_COLLECTIONS;
use crate::panels::properties_content::ListRowOperator;
use crate::panels::stroke_layer_rows::LAYER_TREE_LIST;
use crate::region::gltf_variant_rows::{GLTF_SLOT_VARIANTS, GLTF_VARIANTS};
use crate::region::keying_set_rows::KEYING_SETS;
use crate::region::melyth_region_lists::{
    ATTRIBUTES, COLOR_ATTRIBUTES, MATERIAL_SLOTS, PARTICLE_SYSTEMS, SELECTION_SETS, SHAPE_KEYS, UV_LAYERS,
    VERTEX_GROUPS,
};
use crate::region::scene_list_rows::{LINE_SETS, RENDER_VIEWS};

pub const ROW_NAME_PREFIX: &str = "list_row_name.";
pub const REPOSITORIES: &str = "repos";
const ASSET_TAGS: &str = "tags";
const RENAMED_LISTS: [&str; 17] = [
    LAYER_TREE_LIST,
    BONE_COLLECTIONS,
    VERTEX_GROUPS,
    UV_LAYERS,
    COLOR_ATTRIBUTES,
    ATTRIBUTES,
    SHAPE_KEYS,
    SELECTION_SETS,
    PARTICLE_SYSTEMS,
    MATERIAL_SLOTS,
    RENDER_VIEWS,
    LINE_SETS,
    KEYING_SETS,
    ASSET_TAGS,
    REPOSITORIES,
    GLTF_VARIANTS,
    GLTF_SLOT_VARIANTS,
];

pub fn row_name_path(row: &ListRowOperator) -> String {
    format!("{ROW_NAME_PREFIX}{}.{}", row.list, row.index)
}

pub fn named_row(path: &str) -> Option<ListRowOperator> {
    ListRowOperator::of_rest(path.strip_prefix(ROW_NAME_PREFIX)?)
}

fn has_a_fixed_name(list: &str, name: &str) -> bool {
    list == RENDER_VIEWS && (name == STEREO_LEFT_NAME || name == STEREO_RIGHT_NAME)
}

pub fn renamed_row_target(target: &HitTarget) -> Option<HitTarget> {
    let HitAction::RunOperator { operation: PressedOperation::ListRow(row) } = &target.action else { return None };
    let name = target.tooltip.as_ref().filter(|name| !name.is_empty())?;

    if !RENAMED_LISTS.contains(&row.list.as_str()) || has_a_fixed_name(&row.list, name) {
        return None;
    }

    Some(HitTarget {
        action: HitAction::SetProperty {
            field: PanelField::of(row_name_path(row)),
            control: PropertyControl::Text,
            current: ShownValue::Text(name.clone()),
            element: None,
        },
        ..target.clone()
    })
}

pub fn keeps_the_row_name(path: &str, current: &ShownValue, text: &str) -> bool {
    path.starts_with(ROW_NAME_PREFIX)
        && (text.is_empty() || matches!(current, ShownValue::Text(name) if name.as_str() == text))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target(list: &str, name: &str) -> HitTarget {
        HitTarget {
            tooltip: Some(name.to_owned()),
            action: HitAction::RunOperator {
                operation: PressedOperation::ListRow(ListRowOperator { list: list.to_owned(), index: 2 }),
            },
            enabled: true,
            ..HitTarget::default()
        }
    }

    #[test]
    fn a_named_row_becomes_a_text_field_with_its_name() {
        let Some(field) = renamed_row_target(&target(VERTEX_GROUPS, "Arm")) else { panic!("the row can be renamed") };
        let HitAction::SetProperty { field, current, .. } = field.action else { panic!("a rename sets a name") };

        assert_eq!(current, ShownValue::Text("Arm".to_owned()));
        assert_eq!(named_row(field.path()), Some(ListRowOperator { list: VERTEX_GROUPS.to_owned(), index: 2 }));
    }

    #[test]
    fn the_two_eyes_and_unlisted_rows_keep_their_names() {
        assert!(renamed_row_target(&target(RENDER_VIEWS, STEREO_LEFT_NAME)).is_none());
        assert!(renamed_row_target(&target(RENDER_VIEWS, "Center")).is_some());
        assert!(renamed_row_target(&target("exporters", "Scene")).is_none());
    }

    #[test]
    fn an_empty_or_unchanged_name_is_not_written() {
        let current = ShownValue::Text("Arm".to_owned());

        assert!(keeps_the_row_name("list_row_name.vertex_groups.0", &current, "Arm"));
        assert!(keeps_the_row_name("list_row_name.vertex_groups.0", &current, ""));
        assert!(!keeps_the_row_name("list_row_name.vertex_groups.0", &current, "Leg"));
        assert!(!keeps_the_row_name("objects[\"Cube\"].name", &current, "Arm"));
    }
}
