use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::melyth_animation_editors_engine::action_identifier;
use crate::animation_editors::melyth_animation_editors_engine::action_options;
use crate::animation_editors::melyth_animation_editors_engine::active_curve_reference;
use crate::animation_editors::melyth_animation_editors_engine::choices_of;
use crate::animation_editors::melyth_animation_editors_engine::serde_name_of;
use crate::animation_editors::shape_key_sidebar::shape_key_facts_of;
use crate::animation_editors::sidebar_facts::{ActionRangeFacts, FieldRow, FieldShown, ModifierCard};
use crate::animation_editors::sidebar_facts::{
    ActiveCurveFacts, ActiveKeyFacts, ActiveStripFacts, AnimDataFacts, DriverChoices, DriverFacts, DriverTargetFacts,
    DriverVariableFacts, SidebarChoices, SidebarFacts, SlotFacts,
};
use melyth_action_values::animation::fcurve_modifier_choices::ModifierEditing;
use melyth_action_values::animation_core_values::animation_channels::{AnimationEditorMode, ChannelRow};
use melyth_action_values::document::id_type::IdType;
use melyth_action_values::rigging::anim_data::AnimData;
use melyth_action_values::rigging::anim_data::NlaStrip;
use melyth_action_values::rigging::anim_data::NlaStripKind;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_action_values::rigging::drivers::driver::Driver;
use melyth_action_values::rigging::drivers::driver::DriverTarget;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub const NO_OBJECT: &str = "none";

pub const KIND_TYPE_FIELD: &str = "type";

pub const VARIABLE_KINDS: [&str; 5] =
    ["single_property", "transform_channel", "rotation_difference", "distance", "context_property"];

pub const TRANSFORM_CHANNELS: [&str; 11] = [
    "location_x",
    "location_y",
    "location_z",
    "rotation_x",
    "rotation_y",
    "rotation_z",
    "rotation_w",
    "scale_x",
    "scale_y",
    "scale_z",
    "scale_average",
];

pub const TRANSFORM_SPACES: [&str; 3] = ["world_space", "transform_space", "local_space"];

pub const ROTATION_DIFFERENCE_TITLE: (&str, &str) = ("rotation_difference", "Rotational Difference");

pub fn title_of(identifier: &str) -> String {
    identifier
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
        })
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn options_of(identifiers: &[&str]) -> Vec<ChoiceOption> {
    identifiers
        .iter()
        .map(|identifier| {
            let label = if *identifier == ROTATION_DIFFERENCE_TITLE.0 {
                ROTATION_DIFFERENCE_TITLE.1.to_owned()
            } else {
                title_of(identifier)
            };
            ChoiceOption { identifier: (*identifier).to_owned(), label, icon: None, tooltip: None, arrives: None }
        })
        .collect()
}

pub fn pairs_of(pairs: &[(&str, &str)]) -> Vec<ChoiceOption> {
    pairs
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn field_rows_of(field: &str, setting: &ShownValue) -> Vec<FieldRow> {
    let label = title_of(field);
    let row = |element, shown| FieldRow { field: field.to_owned(), label: label.clone(), element, shown };

    match setting {
        ShownValue::Flag(flag) => vec![row(None, FieldShown::Flag(*flag))],
        ShownValue::Real(number) => vec![row(None, FieldShown::Number(*number))],
        ShownValue::Whole(number) => vec![row(None, FieldShown::Number(*number as f64))],
        ShownValue::Choice(current) => ModifierEditing::choices(field)
            .map(|choices| vec![row(None, FieldShown::Choice { current: current.clone(), options: pairs_of(choices) })])
            .unwrap_or_default(),
        ShownValue::Missing => vec![row(None, FieldShown::Unset)],
        ShownValue::Reals(items) => {
            items.iter().enumerate().map(|(element, entry)| row(Some(element), FieldShown::Number(*entry))).collect()
        }
        ShownValue::Flags(flags) => {
            flags.iter().enumerate().map(|(element, flag)| row(Some(element), FieldShown::Flag(*flag))).collect()
        }
        ShownValue::Text(_) => Vec::new(),
    }
}

pub fn modifier_cards_of<Modifier: FieldReflect, Kind: FieldReflect>(
    modifiers: &[Modifier],
    kind_of: impl Fn(&Modifier) -> &Kind,
) -> Vec<ModifierCard> {
    modifiers
        .iter()
        .map(|modifier| {
            let mut fields: Vec<(String, ShownValue)> = Vec::new();

            kind_of(modifier).visit_fields("", &mut |field, shown| {
                if !field.contains('.') && field != KIND_TYPE_FIELD {
                    fields.push((field.to_owned(), shown));
                }
            });
            fields.sort_by(|first, second| first.0.cmp(&second.0));

            ModifierCard {
                name: match modifier.field("name") {
                    Some(ShownValue::Choice(name) | ShownValue::Text(name)) => name,
                    _ => String::new(),
                },
                muted: modifier.field("muted") == Some(ShownValue::Flag(true)),
                fields: fields.iter().flat_map(|(field, shown)| field_rows_of(field, shown)).collect(),
            }
        })
        .collect()
}

pub fn object_identifier_of(target: &DriverTarget) -> String {
    match target.owner {
        Some(AnimatedOwner::Object(part)) => part.0.to_string(),
        _ => NO_OBJECT.to_owned(),
    }
}

pub fn action_range_of(engine: &EngineSnapshot, action_id: ActionId) -> Option<ActionRangeFacts> {
    let action = engine.action(action_id)?;
    let keyed = action.slots.iter().flat_map(|slot| slot.curves.iter()).flat_map(|curve| curve.keys.iter());
    let (first, last) =
        keyed.fold((f32::MAX, f32::MIN), |(low, high), key| (low.min(key.point[0]), high.max(key.point[0])));
    let [start, end] = action.frame_range.unwrap_or(if first <= last { [first, last] } else { [1.0, 1.0] });

    Some(ActionRangeFacts {
        name: action.name.clone(),
        manual: action.frame_range.is_some(),
        start,
        end,
        cyclic: action.cyclic,
    })
}

pub fn driver_facts_of(driver: &Driver) -> DriverFacts {
    DriverFacts {
        kind: serde_name_of(&driver.kind),
        expression: driver.expression.clone(),
        use_self: driver.use_self,
        issue: driver.issue.map(|issue| issue.message().to_owned()),
        variables: driver
            .variables
            .iter()
            .map(|variable| DriverVariableFacts {
                name: variable.name.clone(),
                kind: serde_name_of(&variable.kind),
                targets: variable
                    .targets
                    .iter()
                    .map(|target| DriverTargetFacts {
                        owner: object_identifier_of(target),
                        path: target.path.clone(),
                        channel: serde_name_of(&target.channel),
                        space: serde_name_of(&target.space),
                    })
                    .collect(),
            })
            .collect(),
    }
}

pub fn anim_data_facts_of(animation: Option<&AnimData>) -> AnimDataFacts {
    match animation {
        Some(animation) => AnimDataFacts {
            action: animation.action.map(action_identifier),
            extend: serde_name_of(&animation.extend),
            blend: serde_name_of(&animation.blend),
            influence: animation.influence,
        },
        None => AnimDataFacts {
            action: None,
            extend: serde_name_of(&AnimData::default().extend),
            blend: serde_name_of(&AnimData::default().blend),
            influence: 1.0,
        },
    }
}

pub fn slot_facts_of(engine: &EngineSnapshot, animation: &AnimData) -> Option<SlotFacts> {
    let action = engine.action(animation.action?)?;
    let slot = animation
        .slot
        .and_then(|handle| action.slots.iter().find(|slot| slot.handle == handle))
        .or(action.slots.first())?;

    Some(SlotFacts { name: slot.name.clone(), id_type: title_of(&serde_name_of(&slot.id_type).to_lowercase()) })
}

fn suitable_slots_of(engine: &EngineSnapshot, owner: AnimatedOwner, strip: &NlaStrip) -> Vec<ChoiceOption> {
    let Some(action) = strip.action.and_then(|id| engine.action(id)) else { return Vec::new() };

    action
        .slots
        .iter()
        .filter(|slot| slot.id_type == owner.id_type() || slot.id_type == IdType::Unspecified)
        .map(|slot| ChoiceOption {
            identifier: slot.handle.0.to_string(),
            label: slot.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn sidebar_choices_of(engine: &EngineSnapshot) -> SidebarChoices {
    let mut objects = vec![ChoiceOption {
        identifier: NO_OBJECT.to_owned(),
        label: "None".to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    }];

    objects.extend(engine.every_object_row().into_iter().map(|object| ChoiceOption {
        identifier: object.id.to_string(),
        label: object.name,
        icon: None,
        tooltip: None,
        arrives: None,
    }));

    SidebarChoices {
        interpolation: choices_of("Keyframe", "interpolation"),
        easing: choices_of("Keyframe", "easing"),
        handle: choices_of("Keyframe", "handle_left_type"),
        colour_mode: choices_of("FCurve", "color_mode"),
        smoothing: choices_of("FCurve", "auto_smoothing"),
        extend: choices_of("NlaStrip", "extrapolation"),
        blend: choices_of("NlaStrip", "blend_type"),
        modifier_types: pairs_of(&ModifierEditing::TYPES),
        actions: action_options(engine),
        driver: DriverChoices {
            kinds: choices_of("Driver", "type"),
            variable_kinds: options_of(&VARIABLE_KINDS),
            transform_channels: options_of(&TRANSFORM_CHANNELS),
            transform_spaces: options_of(&TRANSFORM_SPACES),
            objects,
        },
    }
}

pub fn fill_curve_facts(
    engine: &EngineSnapshot,
    kind: AnimationEditorKind,
    rows: &[ChannelRow],
    facts: &mut SidebarFacts,
) {
    let Some(reference) = active_curve_reference(engine, rows) else { return };
    let Some(found) = engine.animated_curve(&reference) else { return };

    let name =
        rows.iter().find(|row| row.kind.curve() == Some(&reference)).map_or_else(String::new, |row| row.name.clone());

    facts.active_curve = Some(ActiveCurveFacts {
        name: name.clone(),
        path: reference.path.clone(),
        index: reference.index,
        colour_mode: serde_name_of(&found.colour_mode),
        smoothing: serde_name_of(&found.smoothing),
    });
    facts.active_key = found.keys.iter().find(|key| key.selected).map(|key| ActiveKeyFacts {
        interpolation: serde_name_of(&key.interpolation),
        easing: serde_name_of(&key.easing),
        uses_easing: key.interpolation.is_easing(),
        frame: key.point[0],
        key_value: key.point[1],
        left_handle: serde_name_of(&key.left_handle),
        right_handle: serde_name_of(&key.right_handle),
        left: key.left,
        right: key.right,
    });
    facts.curve_modifiers = modifier_cards_of(&found.modifiers, |modifier| &modifier.kind);

    if kind == AnimationEditorKind::Drivers {
        facts.driven_property = Some(name);
        facts.driver = found.driver.as_ref().map(driver_facts_of);
    }
}

pub fn sidebar_of(
    engine: &EngineSnapshot,
    kind: AnimationEditorKind,
    mode: AnimationEditorMode,
    rows: &[ChannelRow],
) -> SidebarFacts {
    let mut facts = SidebarFacts { choices: sidebar_choices_of(engine), ..SidebarFacts::default() };

    match kind {
        AnimationEditorKind::Graph | AnimationEditorKind::Drivers => fill_curve_facts(engine, kind, rows, &mut facts),
        AnimationEditorKind::NonlinearAnimation => {
            let owner_animation = engine.active_owner_animation();

            facts.has_active_object = owner_animation.is_some();

            let active_strip = engine.active_nla_strip();
            let strip_owner = active_strip.as_ref().map(|(reference, _)| reference.owner);

            facts.anim_data = owner_animation
                .filter(|(owner, _)| strip_owner != Some(*owner))
                .map(|(_, animation)| anim_data_facts_of(animation));

            if let Some((reference, strip)) = active_strip {
                let tweaking =
                    owner_animation.and_then(|(_, animation)| animation).is_some_and(|held| held.tweak.is_some());

                facts.strip_modifiers = modifier_cards_of(&strip.modifiers, |modifier| &modifier.kind);
                facts.action_range = strip
                    .action
                    .filter(|_| strip.kind == NlaStripKind::Clip)
                    .and_then(|action| action_range_of(engine, action));
                facts.active_strip = Some(ActiveStripFacts {
                    name: strip.name.clone(),
                    start: strip.start,
                    end: strip.end,
                    extend: serde_name_of(&strip.extend),
                    blend: serde_name_of(&strip.blend),
                    blend_in: strip.blend_in,
                    blend_out: strip.blend_out,
                    auto_blend: strip.auto_blend,
                    reversed: strip.reversed,
                    cyclic_time: strip.cyclic_time,
                    inertial: (strip.kind == NlaStripKind::Transition).then_some(strip.inertial),
                    influence: strip.influence,
                    animated_influence: strip.animated_influence,
                    repeat: strip.repeat,
                    scale: strip.scale,
                    kind: strip.kind,
                    muted: strip.muted,
                    animated_time: strip.animated_time,
                    strip_time: strip.strip_time.unwrap_or_default(),
                    action: strip.action.map(action_identifier),
                    action_locked: tweaking,
                    slot: strip.slot.map(|handle| handle.0.to_string()),
                    slots: suitable_slots_of(engine, reference.owner, strip),
                    action_start: strip.action_start,
                    action_end: strip.action_end,
                    sync_length: strip.sync_length,
                });
            }
        }
        AnimationEditorKind::DopeSheet => {
            let owner_animation = engine.active_owner_animation();

            facts.has_active_object = owner_animation.is_some();

            let animation = owner_animation.and_then(|(_, animation)| animation);

            facts.anim_data = facts.has_active_object.then(|| anim_data_facts_of(animation));
            facts.action_range =
                animation.and_then(|animation| animation.action).and_then(|action| action_range_of(engine, action));
            facts.slot = animation.and_then(|animation| slot_facts_of(engine, animation));
            facts.shape_key = shape_key_facts_of(engine, mode);
        }
    }

    facts
}
