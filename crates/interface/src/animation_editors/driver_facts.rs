use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::drivers::driver::{
    Driver, DriverRotationMode, DriverTarget, DriverTransformChannel, DriverVariable, DriverVariableKind,
};
use melyth_action_values::rigging::drivers::driver_source::DriverSource;
use melyth_engine_session::driver_reading::DriverReading;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::animation_editors::editor_field_path::DriverTargetSetting;
use crate::animation_editors::melyth_animation_editors_engine::serde_name_of;
use crate::animation_editors::melyth_animation_editors_sidebar::title_of;
use crate::animation_editors::sidebar_facts::{DriverFacts, DriverTargetFacts, DriverVariableFacts};

pub const NO_OBJECT: &str = "none";
pub const BONE_PREFIX: &str = "bone:";

const NO_OWNER_LABEL: &str = "None";
const SINGLE_PROPERTY: &str = "single_property";
const TRANSFORM_CHANNEL: &str = "transform_channel";
const ROTATION_DIFFERENCE: &str = "rotation_difference";
const DISTANCE: &str = "distance";
const CONTEXT_PROPERTY: &str = "context_property";
const ROTATION_CHANNEL_PREFIX: &str = "rotation_";

fn option_of(identifier: String, label: String) -> ChoiceOption {
    ChoiceOption { identifier, label, icon: None, tooltip: None, arrives: None }
}

fn is_rotation_channel(channel: DriverTransformChannel) -> bool {
    matches!(
        channel,
        DriverTransformChannel::RotationX
            | DriverTransformChannel::RotationY
            | DriverTransformChannel::RotationZ
            | DriverTransformChannel::RotationW
    )
}

fn reads_angle(variable: &DriverVariable) -> bool {
    match variable.kind {
        DriverVariableKind::RotationDifference => true,
        DriverVariableKind::TransformChannel => variable.targets.first().is_some_and(|target| {
            is_rotation_channel(target.channel) && target.rotation_mode != DriverRotationMode::Quaternion
        }),
        _ => false,
    }
}

fn shown_number(number: f32) -> String {
    format!("{number:.3}")
}

fn shown_variable_number(variable: &DriverVariable, number: f32) -> String {
    if reads_angle(variable) {
        format!("{number:.3} ({:4.1}\u{b0})", number.to_degrees())
    } else {
        shown_number(number)
    }
}

fn block_kind_options(target: &DriverTarget) -> (String, Vec<ChoiceOption>) {
    let mut options: Vec<ChoiceOption> = DataBlockKind::EVERY
        .iter()
        .map(|kind| {
            let identifier = serde_name_of(kind);
            let label = title_of(&identifier);

            option_of(identifier, label)
        })
        .collect();

    options.sort_by(|first, second| first.label.cmp(&second.label));

    if let Some(kind) = target.shown_block_kind() {
        return (serde_name_of(&kind), options);
    }

    let keyless = match target.owner {
        Some(DriverSource::Animated(AnimatedOwner::Speaker(_))) => "speaker",
        _ => "shape_keys",
    };

    options.push(option_of(keyless.to_owned(), title_of(keyless)));

    (keyless.to_owned(), options)
}

fn owner_options(engine: &dyn SnapshotReads, target: &DriverTarget) -> (String, Vec<ChoiceOption>) {
    let mut options = vec![option_of(NO_OBJECT.to_owned(), NO_OWNER_LABEL.to_owned())];

    let Some(kind) = target.shown_block_kind() else {
        let shown = target
            .owner
            .and_then(DriverSource::animated)
            .and_then(|owner| engine.animated_owner_path(owner))
            .unwrap_or_default();

        options.push(option_of(shown.clone(), shown.clone()));

        return (shown, options);
    };

    options.extend(engine.data_block_rows(kind).into_iter().map(|row| option_of(row.id.to_string(), row.name)));

    let chosen = target.owner.and_then(DriverSource::key).map(|key| key.id.to_string());

    (chosen.unwrap_or_else(|| NO_OBJECT.to_owned()), options)
}

fn bone_options(engine: &dyn SnapshotReads, target: &DriverTarget) -> Vec<ChoiceOption> {
    let Some(armature) = target.owner.and_then(DriverSource::object).and_then(|part| engine.armature_of(part)) else {
        return Vec::new();
    };
    let named = |name: &str| option_of(format!("{BONE_PREFIX}{name}"), name.to_owned());
    let mut options = vec![option_of(NO_OBJECT.to_owned(), NO_OWNER_LABEL.to_owned())];

    options.extend(armature.bones.iter().map(|bone| named(&bone.name)));

    if !target.bone_target.is_empty() && armature.bone_named(&target.bone_target).is_none() {
        options.push(named(&target.bone_target));
    }

    options
}

fn target_facts_of(engine: &dyn SnapshotReads, target: &DriverTarget) -> DriverTargetFacts {
    let (block_kind, block_kinds) = block_kind_options(target);
    let (owner, owners) = owner_options(engine, target);
    let bone = if target.bone_target.is_empty() {
        NO_OBJECT.to_owned()
    } else {
        format!("{BONE_PREFIX}{}", target.bone_target)
    };

    DriverTargetFacts {
        block_kind,
        block_kinds,
        owner,
        owners,
        bone,
        bones: bone_options(engine, target),
        path: target.path.clone(),
        channel: serde_name_of(&target.channel),
        rotation_mode: serde_name_of(&target.rotation_mode),
        space: serde_name_of(&target.space),
        context: serde_name_of(&target.context),
        fallback: target.fallback,
    }
}

pub fn driver_facts_of(engine: &dyn SnapshotReads, driver: &Driver, reading: Option<&DriverReading>) -> DriverFacts {
    let read = reading.filter(|found| found.variables.len() == driver.variables.len());
    let variables = driver
        .variables
        .iter()
        .enumerate()
        .map(|(index, variable)| DriverVariableFacts {
            name: variable.name.clone(),
            kind: serde_name_of(&variable.kind),
            shown_number: read.map(|found| shown_variable_number(variable, found.variables[index])),
            targets: variable.targets.iter().map(|target| target_facts_of(engine, target)).collect(),
        })
        .collect();

    DriverFacts {
        kind: serde_name_of(&driver.kind),
        expression: driver.expression.clone(),
        use_self: driver.use_self,
        issue: driver.issue.map(|issue| issue.message().to_owned()),
        shown_number: reading.map(|found| shown_number(found.value)),
        variables,
    }
}

pub fn target_settings(kind: &str, facts: &DriverTargetFacts) -> Vec<(DriverTargetSetting, &'static str)> {
    let object = (DriverTargetSetting::Owner, "Object");
    let bone = (!facts.bones.is_empty()).then_some((DriverTargetSetting::Bone, "Bone"));
    let space = (DriverTargetSetting::Space, "Space");
    let fallback = facts.fallback.map(|_| (DriverTargetSetting::Fallback, "Fallback"));
    let use_fallback = (DriverTargetSetting::UseFallback, "Use Fallback");

    match kind {
        SINGLE_PROPERTY => [
            (DriverTargetSetting::BlockKind, "ID Type"),
            (DriverTargetSetting::Owner, "Data-Block"),
            (DriverTargetSetting::Path, "Path"),
            use_fallback,
        ]
        .into_iter()
        .chain(fallback)
        .collect(),
        CONTEXT_PROPERTY => {
            [(DriverTargetSetting::Context, "Context"), (DriverTargetSetting::Path, "Path"), use_fallback]
                .into_iter()
                .chain(fallback)
                .collect()
        }
        TRANSFORM_CHANNEL => {
            let mode = facts
                .channel
                .starts_with(ROTATION_CHANNEL_PREFIX)
                .then_some((DriverTargetSetting::RotationMode, "Mode"));

            [object]
                .into_iter()
                .chain(bone)
                .chain([(DriverTargetSetting::Channel, "Type")])
                .chain(mode)
                .chain([space])
                .collect()
        }
        DISTANCE => [object].into_iter().chain(bone).chain([space]).collect(),
        ROTATION_DIFFERENCE => [object].into_iter().chain(bone).collect(),
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_of(kind: &str, facts: &DriverTargetFacts) -> Vec<DriverTargetSetting> {
        target_settings(kind, facts).into_iter().map(|(setting, _)| setting).collect()
    }

    #[test]
    fn the_bone_shows_only_for_an_armature_and_the_mode_only_for_a_rotation() {
        let moved = DriverTargetFacts { channel: "location_x".to_owned(), ..DriverTargetFacts::default() };
        let turned = DriverTargetFacts {
            channel: "rotation_x".to_owned(),
            bones: vec![option_of(NO_OBJECT.to_owned(), NO_OWNER_LABEL.to_owned())],
            ..DriverTargetFacts::default()
        };

        assert_eq!(
            settings_of(TRANSFORM_CHANNEL, &moved),
            [DriverTargetSetting::Owner, DriverTargetSetting::Channel, DriverTargetSetting::Space]
        );
        assert_eq!(
            settings_of(TRANSFORM_CHANNEL, &turned),
            [
                DriverTargetSetting::Owner,
                DriverTargetSetting::Bone,
                DriverTargetSetting::Channel,
                DriverTargetSetting::RotationMode,
                DriverTargetSetting::Space,
            ]
        );
    }

    #[test]
    fn a_context_property_names_its_context_instead_of_a_data_block() {
        let facts = DriverTargetFacts { fallback: Some(1.0), ..DriverTargetFacts::default() };

        assert_eq!(
            settings_of(CONTEXT_PROPERTY, &facts),
            [
                DriverTargetSetting::Context,
                DriverTargetSetting::Path,
                DriverTargetSetting::UseFallback,
                DriverTargetSetting::Fallback,
            ]
        );
    }

    #[test]
    fn an_angle_is_shown_in_degrees_too() {
        let mut variable = DriverVariable::single_property("var");

        assert_eq!(shown_variable_number(&variable, 1.5), "1.500");

        variable.kind = DriverVariableKind::RotationDifference;

        assert_eq!(shown_variable_number(&variable, std::f32::consts::FRAC_PI_2), "1.571 (90.0\u{b0})");
    }
}
