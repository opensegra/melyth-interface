use melyth_actions::actions_script::gltf_material_variant_action::GltfMaterialVariantAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::part_lists::NamedRows;
use melyth_engine_session::scene_facts::{GltfVariantRows, SceneFacts};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

pub const GLTF_VARIANTS: &str = "gltf_variants";
pub const GLTF_SLOT_VARIANTS: &str = "gltf_slot_variants";
pub const GLTF_VARIANTS_PREFERENCE: &str = "AddonPreferences.KHR_materials_variants_ui";
pub const GLTF_ADD_ON_ROOT: &str = "Preferences.addons.io_scene_gltf2";
const VARIANT_PATHS: &str = "scene.gltf2_";
const HAS_VARIANTS: &str = "scene.gltf2_has_variants";
const SLOT_HAS_VARIANTS: &str = "scene.gltf2_slot_has_variants";
const SLOT_VARIANT: &str = "scene.gltf2_slot_variant";

pub fn gltf_variant_lists_of(scene: &SceneFacts) -> Vec<(&'static str, NamedRows)> {
    let shown = &scene.gltf_variants;

    std::iter::once((GLTF_VARIANTS, shown.variants.clone()))
        .chain(shown.slot_variants.iter().map(|rows| (GLTF_SLOT_VARIANTS, rows.clone())))
        .collect()
}

pub fn gltf_variant_row_request(list: &str, index: usize) -> Option<Action> {
    let selected = match list {
        GLTF_VARIANTS => GltfMaterialVariantAction::GltfSelectVariant { index },
        GLTF_SLOT_VARIANTS => GltfMaterialVariantAction::GltfSelectSlotVariant { part: None, index },
        _ => return None,
    };

    Some(Action::GltfMaterialVariant(selected))
}

fn renamed_variant(shown: &GltfVariantRows, list: &str, index: usize) -> Option<usize> {
    match list {
        GLTF_VARIANTS => Some(index),
        GLTF_SLOT_VARIANTS => {
            let named = shown.slot_variants.as_ref()?.names.get(index)?;

            shown.variants.names.iter().position(|variant| variant == named)
        }
        _ => None,
    }
}

pub fn gltf_variant_rename(engine: &dyn SnapshotReads, list: &str, index: usize, name: &str) -> Option<Action> {
    if list != GLTF_VARIANTS && list != GLTF_SLOT_VARIANTS {
        return None;
    }

    let index = renamed_variant(&engine.scene_facts()?.gltf_variants, list, index)?;

    Some(Action::GltfMaterialVariant(GltfMaterialVariantAction::GltfRenameVariant { index, name: name.to_owned() }))
}

fn variant_property(shown: &GltfVariantRows, path: &str) -> Option<LiveProperty> {
    let flag = |held: bool| settable_row(ShownValue::Flag(held), PropertyControl::Toggle);

    match path {
        HAS_VARIANTS => Some(flag(!shown.variants.names.is_empty())),
        SLOT_HAS_VARIANTS => Some(flag(shown.slot_variants.is_some())),
        SLOT_VARIANT => {
            let selected = shown.slot_variants.as_ref().and_then(|rows| rows.names.get(rows.active?).cloned());
            let options = shown
                .variants
                .names
                .iter()
                .map(|name| ChoiceOption {
                    identifier: name.clone(),
                    label: name.clone(),
                    icon: None,
                    tooltip: None,
                    arrives: None,
                })
                .collect();

            Some(settable_row(ShownValue::Choice(selected.unwrap_or_default()), PropertyControl::Search { options }))
        }
        _ => None,
    }
}

pub fn gltf_variant_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if !path.starts_with(VARIANT_PATHS) {
        return None;
    }

    variant_property(&engine.scene_facts()?.gltf_variants, path)
}

pub fn gltf_variant_request(path: &str, shown: &ShownValue) -> Option<Action> {
    if path != SLOT_VARIANT {
        return None;
    }

    let (ShownValue::Choice(name) | ShownValue::Text(name)) = shown else { return None };

    Some(Action::GltfMaterialVariant(GltfMaterialVariantAction::GltfMaterialToVariant {
        part: None,
        variant: Some(name.clone()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> GltfVariantRows {
        let rows = |names: &[&str], active| NamedRows {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            active: Some(active),
        };

        GltfVariantRows {
            variants: rows(&["Day", "Dusk", "Night"], 0),
            slot_variants: Some(rows(&["Night", "Day"], 1)),
        }
    }

    #[test]
    fn a_slot_row_renames_the_variant_it_names() {
        assert_eq!(renamed_variant(&shown(), GLTF_VARIANTS, 1), Some(1));
        assert_eq!(renamed_variant(&shown(), GLTF_SLOT_VARIANTS, 0), Some(2));
        assert_eq!(renamed_variant(&shown(), GLTF_SLOT_VARIANTS, 5), None);
        assert_eq!(renamed_variant(&shown(), "material_slots", 0), None);
    }

    #[test]
    fn the_variant_field_shows_the_selected_row_and_offers_every_variant() {
        let Some(field) = variant_property(&shown(), SLOT_VARIANT) else { panic!("the field is read") };
        let Some(PropertyControl::Search { options }) = field.control else { panic!("the field searches") };

        assert_eq!(field.value, ShownValue::Choice("Day".to_owned()));
        assert_eq!(options.len(), 3);
    }

    #[test]
    fn a_scene_without_variants_says_so() {
        let none = GltfVariantRows::default();
        let value_of = |path: &str| variant_property(&none, path).map(|property| property.value);

        assert_eq!(value_of(HAS_VARIANTS), Some(ShownValue::Flag(false)));
        assert_eq!(value_of(SLOT_HAS_VARIANTS), Some(ShownValue::Flag(false)));
    }
}
