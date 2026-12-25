use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::geometry::grid::key_curve_weights::KeyInterpolation;
use melyth_action_values::io::import::shape_key_owner::ShapeKeyOwner;
use melyth_action_values::rigging::mesh_marker_operations::{ShapeKeyOperation, ShapeKeySettings};
use melyth_action_values::rigging::shape_keys::{ShapeKey, ShapeKeys};
use melyth_actions::object::object_data_actions::object_data_action::ObjectDataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::region::live_property::LiveProperty;
use crate::region::path_key_quoting::quoted;

const SHAPE_KEYS_ROOT: &str = "shape_keys[\"";
const KEY_BLOCKS_ROOT: &str = "key_blocks[\"";
const OBJECTS_ROOT: &str = "objects[\"";
const HIGHEST_EVALUATION_TIME: f64 = 1_048_574.0;
const SHAPE_VALUE_PRECISION: u8 = 3;
const SHAPE_LIMIT: f64 = 10.0;
const INTERPOLATIONS: [(KeyInterpolation, &str, &str); 4] = [
    (KeyInterpolation::KeyLinear, "KEY_LINEAR", "Linear"),
    (KeyInterpolation::KeyCardinal, "KEY_CARDINAL", "Cardinal"),
    (KeyInterpolation::KeyCatmullRom, "KEY_CATMULL_ROM", "Catmull-Rom"),
    (KeyInterpolation::KeyBspline, "KEY_BSPLINE", "BSpline"),
];

#[derive(Clone, Debug, PartialEq)]
pub enum ShapeKeyEdit {
    Strength(f32),
    SliderMin(f32),
    SliderMax(f32),
    VertexGroup(String),
    RelativeTo(usize),
    Interpolation(KeyInterpolation),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeyRow {
    Value,
    SliderMin,
    SliderMax,
    VertexGroup,
    RelativeKey,
    Interpolation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OwnerRow {
    Relative,
    EvaluationTime,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ObjectRow {
    ShowOnlyActive,
    EditMode,
    ActiveName,
    ActiveIndex,
    Mode,
}

#[derive(Clone, Debug, PartialEq)]
enum ShapeKeyRow {
    Key { owner: String, key: String, row: KeyRow },
    Owner { owner: String, row: OwnerRow },
    Object { object: String, row: ObjectRow },
}

fn leading_name(text: &str) -> Option<(String, &str)> {
    let mut name = String::new();
    let mut letters = text.char_indices();

    while let Some((position, letter)) = letters.next() {
        match letter {
            '\\' => name.push(letters.next()?.1),
            '"' => return Some((name, text[position..].strip_prefix("\"].")?)),
            plain => name.push(plain),
        }
    }

    None
}

fn key_row_of(identifier: &str) -> Option<KeyRow> {
    match identifier {
        "value" => Some(KeyRow::Value),
        "slider_min" => Some(KeyRow::SliderMin),
        "slider_max" => Some(KeyRow::SliderMax),
        "vertex_group" => Some(KeyRow::VertexGroup),
        "relative_key" => Some(KeyRow::RelativeKey),
        "interpolation" => Some(KeyRow::Interpolation),
        _ => None,
    }
}

fn object_row_of(identifier: &str) -> Option<ObjectRow> {
    match identifier {
        "show_only_shape_key" => Some(ObjectRow::ShowOnlyActive),
        "use_shape_key_edit_mode" => Some(ObjectRow::EditMode),
        "active_shape_key" => Some(ObjectRow::ActiveName),
        "active_shape_key_index" => Some(ObjectRow::ActiveIndex),
        "mode" => Some(ObjectRow::Mode),
        _ => None,
    }
}

fn parse_shape_key_row(path: &str) -> Option<ShapeKeyRow> {
    if let Some(rest) = path.strip_prefix(OBJECTS_ROOT) {
        let (object, identifier) = leading_name(rest)?;

        return object_row_of(identifier).map(|row| ShapeKeyRow::Object { object, row });
    }

    let (owner, rest) = leading_name(path.strip_prefix(SHAPE_KEYS_ROOT)?)?;

    match rest {
        "use_relative" => Some(ShapeKeyRow::Owner { owner, row: OwnerRow::Relative }),
        "eval_time" => Some(ShapeKeyRow::Owner { owner, row: OwnerRow::EvaluationTime }),
        _ => {
            let (key, identifier) = leading_name(rest.strip_prefix(KEY_BLOCKS_ROOT)?)?;

            key_row_of(identifier).map(|row| ShapeKeyRow::Key { owner, key, row })
        }
    }
}

fn data_block_key_of(owner: ShapeKeyOwner) -> DataBlockKey {
    match owner {
        ShapeKeyOwner::Mesh(mesh) => DataBlockKey { kind: DataBlockKind::Mesh, id: mesh.0 },
        ShapeKeyOwner::Curve(curve) => DataBlockKey { kind: DataBlockKind::Curve, id: curve.0 },
        ShapeKeyOwner::Lattice(lattice) => DataBlockKey { kind: DataBlockKind::Lattice, id: lattice.0 },
    }
}

fn active_keys_named<'engine>(
    engine: &'engine EngineSnapshot,
    name: &str,
) -> Option<(PartId, ShapeKeyOwner, &'engine ShapeKeys)> {
    let part = engine.active_part()?;
    let (owner, keys) = engine.part_shape_keys(part)?;

    (engine.data_block_name(data_block_key_of(owner)).as_deref() == Some(name)).then_some((part, owner, keys))
}

fn part_named(engine: &EngineSnapshot, object: &str) -> Option<PartId> {
    engine.data_block_id(DataBlockKind::Object, object).map(PartId)
}

pub fn vertex_group_names(engine: &EngineSnapshot, part: PartId) -> Vec<String> {
    engine.part_lists(part).mesh_layers.map(|layers| layers.vertex_groups.names).unwrap_or_default()
}

pub fn shape_key_owner_roots(engine: &EngineSnapshot, part: PartId) -> Vec<(&'static str, String)> {
    let Some((owner, keys)) = engine.part_shape_keys(part) else { return Vec::new() };
    let Some(name) = engine.data_block_name(data_block_key_of(owner)) else { return Vec::new() };
    let root = format!("{SHAPE_KEYS_ROOT}{}\"]", quoted(&name));
    let active =
        keys.keys.get(keys.active).map(|key| ("ShapeKey", format!("{root}.{KEY_BLOCKS_ROOT}{}\"]", quoted(&key.name))));

    active.into_iter().chain([("Key", root)]).collect()
}

fn option_of(identifier: &str, label: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    }
}

fn searched_names<'names>(names: impl Iterator<Item = &'names String>) -> PropertyControl {
    PropertyControl::Search { options: names.map(|name| option_of(name, name)).collect() }
}

fn limit_control() -> PropertyControl {
    PropertyControl::Number {
        minimum: -SHAPE_LIMIT,
        maximum: SHAPE_LIMIT,
        step: 0.1,
        precision: SHAPE_VALUE_PRECISION,
        unit: None,
        soft_range: None,
    }
}

fn settable(shown: ShownValue, control: PropertyControl) -> LiveProperty {
    LiveProperty { value: shown, control: Some(control), settable: true, arrives: None }
}

fn read_only(shown: ShownValue) -> LiveProperty {
    LiveProperty { value: shown, control: None, settable: false, arrives: None }
}

fn key_property(keys: &ShapeKeys, key: &ShapeKey, vertex_groups: &[String], row: KeyRow) -> LiveProperty {
    match row {
        KeyRow::Value => settable(
            ShownValue::Real(f64::from(key.value)),
            PropertyControl::Slider {
                minimum: f64::from(key.slider_min),
                maximum: f64::from(key.slider_max),
                precision: SHAPE_VALUE_PRECISION,
                unit: None,
            },
        ),
        KeyRow::SliderMin => settable(ShownValue::Real(f64::from(key.slider_min)), limit_control()),
        KeyRow::SliderMax => settable(ShownValue::Real(f64::from(key.slider_max)), limit_control()),
        KeyRow::VertexGroup => {
            settable(ShownValue::Text(key.vertex_group.clone()), searched_names(vertex_groups.iter()))
        }
        KeyRow::RelativeKey => {
            let relative = keys.keys.get(key.relative_to).map(|found| found.name.clone()).unwrap_or_default();

            settable(ShownValue::Text(relative), searched_names(keys.keys.iter().map(|found| &found.name)))
        }
        KeyRow::Interpolation => {
            let current = INTERPOLATIONS
                .iter()
                .find(|(kind, ..)| *kind == key.interpolation)
                .map_or_else(String::new, |(_, identifier, _)| (*identifier).to_owned());
            let options = INTERPOLATIONS.iter().map(|(_, identifier, label)| option_of(identifier, label)).collect();

            settable(ShownValue::Choice(current), PropertyControl::Choice { options, expanded: false })
        }
    }
}

fn owner_property(keys: &ShapeKeys, row: OwnerRow) -> LiveProperty {
    match row {
        OwnerRow::Relative => settable(ShownValue::Flag(keys.relative), PropertyControl::Toggle),
        OwnerRow::EvaluationTime => settable(
            ShownValue::Real(f64::from(keys.evaluation_time)),
            PropertyControl::Number {
                minimum: 0.0,
                maximum: HIGHEST_EVALUATION_TIME,
                step: 10.0,
                precision: SHAPE_VALUE_PRECISION,
                unit: None,
                soft_range: None,
            },
        ),
    }
}

fn object_property(keys: Option<&ShapeKeys>, row: ObjectRow) -> Option<LiveProperty> {
    let active = keys.and_then(|found| found.keys.get(found.active));

    match row {
        ObjectRow::ShowOnlyActive => Some(match keys {
            Some(found) => settable(ShownValue::Flag(found.pinned), PropertyControl::Toggle),
            None => read_only(ShownValue::Flag(false)),
        }),
        ObjectRow::EditMode => Some(match keys {
            Some(found) => settable(ShownValue::Flag(found.edit_mode), PropertyControl::Toggle),
            None => read_only(ShownValue::Flag(false)),
        }),
        ObjectRow::ActiveName => {
            Some(read_only(ShownValue::Text(active.map(|key| key.name.clone()).unwrap_or_default())))
        }
        ObjectRow::ActiveIndex => {
            let index = keys.and_then(|found| i64::try_from(found.active).ok()).unwrap_or_default();

            Some(read_only(ShownValue::Whole(index)))
        }
        ObjectRow::Mode => None,
    }
}

pub fn shape_key_row_property(engine: &EngineSnapshot, path: &str) -> Option<LiveProperty> {
    match parse_shape_key_row(path)? {
        ShapeKeyRow::Object { object, row: ObjectRow::Mode } => (engine.active_part()? == part_named(engine, &object)?)
            .then(|| read_only(ShownValue::Choice(engine.mode_facts().mode.identifier().to_owned()))),
        ShapeKeyRow::Object { object, row } => {
            let part = part_named(engine, &object)?;

            object_property(engine.part_shape_keys(part).map(|(_, keys)| keys), row)
        }
        ShapeKeyRow::Owner { owner, row } => {
            active_keys_named(engine, &owner).map(|(_, _, keys)| owner_property(keys, row))
        }
        ShapeKeyRow::Key { owner, key, row } => {
            let (part, _, keys) = active_keys_named(engine, &owner)?;
            let found = keys.keys.iter().find(|found| found.name == key)?;
            let vertex_groups = if row == KeyRow::VertexGroup { vertex_group_names(engine, part) } else { Vec::new() };

            Some(key_property(keys, found, &vertex_groups, row))
        }
    }
}

pub fn changed_settings(key: &ShapeKey, edit: ShapeKeyEdit) -> ShapeKeySettings {
    let mut settings = ShapeKeySettings {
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
    };

    match edit {
        ShapeKeyEdit::Strength(strength) => settings.value = strength,
        ShapeKeyEdit::SliderMin(lowest) => settings.slider_min = lowest.min(key.slider_max),
        ShapeKeyEdit::SliderMax(highest) => settings.slider_max = highest.max(key.slider_min),
        ShapeKeyEdit::VertexGroup(group) => settings.vertex_group = group,
        ShapeKeyEdit::RelativeTo(index) => settings.relative_to = index,
        ShapeKeyEdit::Interpolation(interpolation) => settings.interpolation = interpolation,
    }

    settings
}

fn number_of(shown: &ShownValue) -> Option<f32> {
    match shown {
        ShownValue::Real(real) => Some(*real as f32),
        ShownValue::Whole(whole) => Some(*whole as f32),
        _ => None,
    }
}

fn text_of(shown: &ShownValue) -> Option<&str> {
    match shown {
        ShownValue::Choice(text) | ShownValue::Text(text) => Some(text),
        _ => None,
    }
}

fn flag_of(shown: &ShownValue) -> Option<bool> {
    match shown {
        ShownValue::Flag(flag) => Some(*flag),
        _ => None,
    }
}

fn key_edit_of(keys: &ShapeKeys, row: KeyRow, shown: &ShownValue) -> Option<ShapeKeyEdit> {
    match row {
        KeyRow::Value => number_of(shown).map(ShapeKeyEdit::Strength),
        KeyRow::SliderMin => number_of(shown).map(ShapeKeyEdit::SliderMin),
        KeyRow::SliderMax => number_of(shown).map(ShapeKeyEdit::SliderMax),
        KeyRow::VertexGroup => text_of(shown).map(|group| ShapeKeyEdit::VertexGroup(group.to_owned())),
        KeyRow::RelativeKey => {
            let wanted = text_of(shown)?;

            keys.keys.iter().position(|key| key.name == wanted).map(ShapeKeyEdit::RelativeTo)
        }
        KeyRow::Interpolation => {
            let wanted = text_of(shown)?;

            INTERPOLATIONS
                .iter()
                .find(|(_, identifier, _)| *identifier == wanted)
                .map(|(kind, ..)| ShapeKeyEdit::Interpolation(*kind))
        }
    }
}

fn key_operation(keys: &ShapeKeys, name: &str, row: KeyRow, shown: &ShownValue) -> Option<ShapeKeyOperation> {
    let index = keys.keys.iter().position(|key| key.name == name)?;
    let settings = changed_settings(&keys.keys[index], key_edit_of(keys, row, shown)?);

    Some(ShapeKeyOperation::SetKey { index, settings })
}

fn owner_operation(keys: &ShapeKeys, row: OwnerRow, shown: &ShownValue) -> Option<ShapeKeyOperation> {
    let (relative, evaluation_time) = match row {
        OwnerRow::Relative => (flag_of(shown)?, keys.evaluation_time),
        OwnerRow::EvaluationTime => (keys.relative, number_of(shown)?),
    };

    Some(ShapeKeyOperation::SetOptions { relative, evaluation_time, pinned: keys.pinned, edit_mode: keys.edit_mode })
}

fn object_operation(keys: &ShapeKeys, row: ObjectRow, shown: &ShownValue) -> Option<ShapeKeyOperation> {
    let (pinned, edit_mode) = match row {
        ObjectRow::ShowOnlyActive => (flag_of(shown)?, keys.edit_mode),
        ObjectRow::EditMode => (keys.pinned, flag_of(shown)?),
        ObjectRow::ActiveName | ObjectRow::ActiveIndex | ObjectRow::Mode => return None,
    };

    Some(ShapeKeyOperation::SetOptions {
        relative: keys.relative,
        evaluation_time: keys.evaluation_time,
        pinned,
        edit_mode,
    })
}

pub fn shape_key_row_request(engine: &EngineSnapshot, path: &str, shown: &ShownValue) -> Option<Action> {
    let (owner, operation) = match parse_shape_key_row(path)? {
        ShapeKeyRow::Object { object, row } => {
            let (owner, keys) = engine.part_shape_keys(part_named(engine, &object)?)?;

            (owner, object_operation(keys, row, shown)?)
        }
        ShapeKeyRow::Owner { owner, row } => {
            let (_, owner, keys) = active_keys_named(engine, &owner)?;

            (owner, owner_operation(keys, row, shown)?)
        }
        ShapeKeyRow::Key { owner, key, row } => {
            let (_, owner, keys) = active_keys_named(engine, &owner)?;

            (owner, key_operation(keys, &key, row, shown)?)
        }
    };

    Some(Action::ObjectData(ObjectDataAction::EditShapeKeys { owner, operation }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn face_keys() -> ShapeKeys {
        let mut keys = ShapeKeys::with_basis();

        keys.keys.extend([ShapeKey::named("Smile"), ShapeKey::named("Blink")]);
        keys.active = 1;
        keys.pinned = true;

        keys
    }

    #[test]
    fn a_path_names_its_owner_and_key_even_with_quotes_and_dots() {
        let path = format!("{SHAPE_KEYS_ROOT}{}\"].{KEY_BLOCKS_ROOT}{}\"].value", quoted("Fa\"]ce"), quoted("Key.001"));

        assert_eq!(
            parse_shape_key_row(&path),
            Some(ShapeKeyRow::Key { owner: "Fa\"]ce".to_owned(), key: "Key.001".to_owned(), row: KeyRow::Value })
        );
        assert_eq!(
            parse_shape_key_row("shape_keys[\"Cube\"].use_relative"),
            Some(ShapeKeyRow::Owner { owner: "Cube".to_owned(), row: OwnerRow::Relative })
        );
        assert_eq!(parse_shape_key_row("objects[\"Cube\"].location"), None);
        assert_eq!(parse_shape_key_row("objects[\"Cube\"].data.mode"), None);
    }

    #[test]
    fn the_value_slides_between_the_keys_own_limits() {
        let keys = face_keys();
        let key = ShapeKey { slider_min: -1.0, slider_max: 2.0, ..ShapeKey::named("Smile") };
        let shown = key_property(&keys, &key, &[], KeyRow::Value);

        assert!(shown.settable);
        assert!(matches!(
            shown.control,
            Some(PropertyControl::Slider { minimum, maximum, .. }) if (minimum, maximum) == (-1.0, 2.0)
        ));
    }

    #[test]
    fn a_row_changes_its_own_setting_and_keeps_the_others() {
        let keys = face_keys();
        let relative = key_operation(&keys, "Blink", KeyRow::RelativeKey, &ShownValue::Text("Smile".to_owned()));
        let Some(ShapeKeyOperation::SetKey { index: 2, settings }) = relative else {
            panic!("{relative:?} sets the key Blink")
        };

        assert_eq!((settings.name.as_str(), settings.relative_to, settings.value), ("Blink", 1, 1.0));
        assert_eq!(
            owner_operation(&keys, OwnerRow::Relative, &ShownValue::Flag(false)),
            Some(ShapeKeyOperation::SetOptions {
                relative: false,
                evaluation_time: keys.evaluation_time,
                pinned: true,
                edit_mode: false
            })
        );
        assert_eq!(object_operation(&keys, ObjectRow::ActiveName, &ShownValue::Text("Blink".to_owned())), None);
    }

    #[test]
    fn an_object_without_shape_keys_reads_as_having_none() {
        let name = object_property(None, ObjectRow::ActiveName).map(|found| (found.value, found.settable));

        assert_eq!(name, Some((ShownValue::Text(String::new()), false)));
    }
}
