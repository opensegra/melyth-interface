use melyth_action_values::animation_core_values::animation_channels::AnimationEditorMode;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::import::shape_key_owner::ShapeKeyOwner;
use melyth_action_values::rigging::mesh_marker_operations::{ShapeKeyOperation, ShapeKeySettings};
use melyth_action_values::rigging::shape_keys::{ShapeKey, ShapeKeys};
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::animation_editors::animation_editor_paths::NO_VERTEX_GROUP;
use crate::animation_editors::editor_property::ShapeKeyField;
use crate::animation_editors::melyth_animation_editors_engine::{number_of, text_of};
use crate::animation_editors::sidebar_facts::ShapeKeyFacts;

fn option_of(identifier: String, label: &str) -> ChoiceOption {
    ChoiceOption { identifier, label: label.to_owned(), icon: None, tooltip: None, arrives: None }
}

fn numbered_options<'names>(names: impl Iterator<Item = &'names String>) -> impl Iterator<Item = ChoiceOption> {
    names.enumerate().map(|(index, name)| option_of(index.to_string(), name))
}

fn vertex_group_names(engine: &EngineSnapshot, part: PartId) -> Vec<String> {
    engine.part_lists(part).mesh_layers.map(|layers| layers.vertex_groups.names).unwrap_or_default()
}

pub fn shows_active_key(keys: &ShapeKeys) -> bool {
    keys.relative && keys.edited_key().is_some()
}

pub fn takes_shape_values(owner: ShapeKeyOwner, keys: &ShapeKeys, editing: bool) -> bool {
    let mixes_while_editing = keys.edit_mode && owner.is_mesh();

    !keys.pinned && (!editing || mixes_while_editing)
}

pub fn shape_key_facts_of(engine: &EngineSnapshot, mode: AnimationEditorMode) -> Option<ShapeKeyFacts> {
    if mode != AnimationEditorMode::ShapeKey {
        return None;
    }

    let part = engine.active_part()?;
    let (owner, keys) = engine.part_shape_keys(part).filter(|(_, keys)| shows_active_key(keys))?;
    let active = keys.keys.get(keys.active)?;
    let groups = vertex_group_names(engine, part);
    let vertex_group = groups
        .iter()
        .position(|name| *name == active.vertex_group)
        .map_or_else(|| NO_VERTEX_GROUP.to_owned(), |index| index.to_string());
    let mut vertex_groups = vec![option_of(NO_VERTEX_GROUP.to_owned(), "None")];

    vertex_groups.extend(numbered_options(groups.iter()));

    Some(ShapeKeyFacts {
        strength: active.value,
        slider_min: active.slider_min,
        slider_max: active.slider_max,
        vertex_group,
        vertex_groups,
        relative_to: active.relative_to.to_string(),
        keys: numbered_options(keys.keys.iter().map(|key| &key.name)).collect(),
        takes_values: takes_shape_values(owner, keys, engine.edited_parts().contains(&part)),
    })
}

fn settings_of(key: &ShapeKey) -> ShapeKeySettings {
    ShapeKeySettings {
        name: key.name.clone(),
        value: key.value,
        slider_min: key.slider_min,
        slider_max: key.slider_max,
        relative_to: key.relative_to,
        vertex_group: key.vertex_group.clone(),
        muted: key.muted,
        locked: key.locked,
        position: key.position,
        interpolation: key.interpolation,
        blend: key.blend,
    }
}

pub fn edited_shape_key(
    key: &ShapeKey,
    vertex_groups: &[String],
    field: ShapeKeyField,
    shown: &ShownValue,
) -> Option<ShapeKeySettings> {
    let mut edited = settings_of(key);

    match field {
        ShapeKeyField::Strength => edited.value = number_of(shown)?,
        ShapeKeyField::SliderMin => edited.slider_min = number_of(shown)?.min(key.slider_max),
        ShapeKeyField::SliderMax => edited.slider_max = number_of(shown)?.max(key.slider_min),
        ShapeKeyField::VertexGroup => {
            edited.vertex_group = match text_of(shown)? {
                NO_VERTEX_GROUP => String::new(),
                index => vertex_groups.get(index.parse::<usize>().ok()?)?.clone(),
            }
        }
        ShapeKeyField::RelativeTo => edited.relative_to = text_of(shown)?.parse().ok()?,
    }

    Some(edited)
}

pub fn change_shape_key_plan(engine: &EngineSnapshot, field: ShapeKeyField, shown: &ShownValue) -> Option<PressPlan> {
    let part = engine.active_part()?;
    let (owner, keys) = engine.part_shape_keys(part)?;
    let index = keys.edited_key()?;
    let settings = edited_shape_key(keys.keys.get(index)?, &vertex_group_names(engine, part), field, shown)?;

    Some(PressPlan::of_action(ObjectDataAction::EditShapeKeys {
        owner,
        operation: ShapeKeyOperation::SetKey { index, settings },
    }))
}

#[cfg(test)]
mod tests {
    use melyth_action_values::document::lattice_id::LatticeId;
    use melyth_action_values::document::mesh_id::MeshId;
    use melyth_action_values::io::import::shape_key_owner::ShapeKeyOwner;
    use melyth_action_values::rigging::shape_keys::{ShapeKey, ShapeKeys};
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;

    use super::{edited_shape_key, shows_active_key, takes_shape_values};
    use crate::animation_editors::animation_editor_paths::NO_VERTEX_GROUP;
    use crate::animation_editors::editor_property::ShapeKeyField;

    const MESH: ShapeKeyOwner = ShapeKeyOwner::Mesh(MeshId(1));
    const LATTICE: ShapeKeyOwner = ShapeKeyOwner::Lattice(LatticeId(1));

    fn keys_with_one_shape() -> ShapeKeys {
        let mut keys = ShapeKeys::with_basis();

        keys.keys.push(ShapeKey::named("Smile"));
        keys.active = 1;

        keys
    }

    #[test]
    fn only_a_relative_key_past_the_basis_is_shown() {
        let keys = keys_with_one_shape();

        assert!(shows_active_key(&keys));
        assert!(!shows_active_key(&ShapeKeys { active: 0, ..keys.clone() }));
        assert!(!shows_active_key(&ShapeKeys { relative: false, ..keys }));
    }

    #[test]
    fn edit_mode_dims_the_values_unless_a_mesh_shows_its_mix() {
        let plain = keys_with_one_shape();
        let mixed = ShapeKeys { edit_mode: true, ..plain.clone() };
        let pinned = ShapeKeys { pinned: true, ..plain.clone() };

        assert!(takes_shape_values(MESH, &plain, false) && !takes_shape_values(MESH, &plain, true));
        assert!(takes_shape_values(MESH, &mixed, true) && !takes_shape_values(LATTICE, &mixed, true));
        assert!(!takes_shape_values(MESH, &pinned, false));
    }

    #[test]
    fn an_edit_changes_its_own_setting_and_keeps_the_others() {
        let key = ShapeKey { vertex_group: "Lips".to_owned(), ..ShapeKey::named("Smile") };
        let groups = ["Jaw".to_owned(), "none".to_owned()];
        let edited = |field, shown: ShownValue| {
            edited_shape_key(&key, &groups, field, &shown).unwrap_or_else(|| panic!("{shown:?} is accepted"))
        };

        let weaker = edited(ShapeKeyField::Strength, ShownValue::Real(0.25));

        assert_eq!((weaker.value, weaker.vertex_group.as_str(), weaker.name.as_str()), (0.25, "Lips", "Smile"));
        assert_eq!(edited(ShapeKeyField::SliderMin, ShownValue::Real(3.0)).slider_min, key.slider_max);
        assert_eq!(edited(ShapeKeyField::VertexGroup, ShownValue::Choice("1".to_owned())).vertex_group, "none");
        assert_eq!(edited(ShapeKeyField::VertexGroup, ShownValue::Choice(NO_VERTEX_GROUP.to_owned())).vertex_group, "");
    }
}
