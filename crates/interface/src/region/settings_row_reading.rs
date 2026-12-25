use crate::region::live_property::LiveProperty;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::mesh_marker_operations::BoneMotionPathOperation;
use melyth_action_values::rigging::mesh_marker_operations::MotionPathOperation;
use melyth_action_values::rigging::motion_path::MotionPathBakeLocation;
use melyth_action_values::rigging::motion_path::MotionPathDisplay;
use melyth_action_values::rigging::motion_path::MotionPathRange;
use melyth_action_values::rigging::motion_path::MotionPathSettings;
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::pipeline::PipelineAction;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub const MOTION_PATH_SETTINGS: &str = "motion_path_settings";
const POSE_MOTION_PATH_SETTINGS: &str = "pose.motion_path_settings";
const OBJECTS_ROOT: &str = "objects[\"";
const COLLECTIONS_ROOT: &str = "collections[\"";
const COLLECTION_FLAGS: [&str; 3] = ["exclude", "holdout", "indirect_only"];
const DISPLAY_CHOICES: [(&str, &str); 2] = [("CURRENT_FRAME", "Around Frame"), ("RANGE", "In Range")];
const RANGE_CHOICES: [(&str, &str); 4] = [
    ("KEYS_ALL", "All Keys"),
    ("KEYS_SELECTED", "Selected Keys"),
    ("SCENE", "Scene Frame Range"),
    ("MANUAL", "Manual Range"),
];
const BAKE_CHOICES: [(&str, &str); 2] = [("HEADS", "Heads"), ("TAILS", "Tails")];

enum SettingsRow<'path> {
    MotionPath { object: &'path str, posed: bool, identifier: &'path str },
    CollectionFlag { collection: &'path str, flag: &'path str },
}

fn unquoted(text: &str) -> String {
    text.replace("\\\"", "\"").replace("\\\\", "\\")
}

fn parse_settings_row(path: &str) -> Option<SettingsRow<'_>> {
    if let Some(rest) = path.strip_prefix(COLLECTIONS_ROOT) {
        let (collection, flag) = rest.split_once("\"].")?;

        return COLLECTION_FLAGS.contains(&flag).then_some(SettingsRow::CollectionFlag { collection, flag });
    }

    let (object, rest) = path.strip_prefix(OBJECTS_ROOT)?.split_once("\"].")?;
    if let Some(identifier) = rest.strip_prefix(POSE_MOTION_PATH_SETTINGS).and_then(|tail| tail.strip_prefix('.')) {
        return Some(SettingsRow::MotionPath { object, posed: true, identifier });
    }

    let identifier = rest.strip_prefix(MOTION_PATH_SETTINGS)?.strip_prefix('.')?;

    Some(SettingsRow::MotionPath { object, posed: false, identifier })
}

fn choices_of(identifier: &str) -> Option<&'static [(&'static str, &'static str)]> {
    match identifier {
        "type" => Some(&DISPLAY_CHOICES),
        "range" => Some(&RANGE_CHOICES),
        "bake_location" => Some(&BAKE_CHOICES),
        _ => None,
    }
}

fn motion_settings_of(engine: &EngineSnapshot, object: &str, posed: bool) -> Option<MotionPathSettings> {
    let part = PartId(engine.data_block_id(DataBlockKind::Object, &unquoted(object))?);

    match posed {
        true => engine.pose_motion_paths(part),
        false => engine.object_motion_paths(part),
    }
}

fn collection_named(engine: &EngineSnapshot, collection: &str) -> Option<CollectionId> {
    engine.data_block_id(DataBlockKind::Collection, &unquoted(collection)).map(CollectionId)
}

fn shown_setting(settings: &MotionPathSettings, identifier: &str) -> Option<ShownValue> {
    let shown = match identifier {
        "type" => ShownValue::Choice(
            match settings.display {
                MotionPathDisplay::CurrentFrame => "CURRENT_FRAME",
                MotionPathDisplay::Range => "RANGE",
            }
            .to_owned(),
        ),
        "range" => ShownValue::Choice(
            match settings.range {
                MotionPathRange::KeysAll => "KEYS_ALL",
                MotionPathRange::KeysSelected => "KEYS_SELECTED",
                MotionPathRange::Scene => "SCENE",
                MotionPathRange::Manual => "MANUAL",
            }
            .to_owned(),
        ),
        "bake_location" => ShownValue::Choice(
            match settings.bake_location {
                MotionPathBakeLocation::Heads => "HEADS",
                MotionPathBakeLocation::Tails => "TAILS",
            }
            .to_owned(),
        ),
        "show_frame_numbers" => ShownValue::Flag(settings.show_frame_numbers),
        "show_keyframe_highlight" => ShownValue::Flag(settings.show_keyframe_highlight),
        "show_keyframe_numbers" => ShownValue::Flag(settings.show_keyframe_numbers),
        "show_keyframe_action_all" => ShownValue::Flag(settings.show_keyframe_action_all),
        "use_camera_space_bake" => ShownValue::Flag(settings.camera_space),
        "frame_step" => ShownValue::Whole(settings.frame_step as i64),
        "frame_start" => ShownValue::Whole(settings.frame_start as i64),
        "frame_end" => ShownValue::Whole(settings.frame_end as i64),
        "frame_before" => ShownValue::Whole(settings.frame_before as i64),
        "frame_after" => ShownValue::Whole(settings.frame_after as i64),
        _ => return None,
    };

    Some(shown)
}

fn whole_of(shown: &ShownValue) -> Option<i32> {
    match shown {
        ShownValue::Whole(whole) => Some(*whole as i32),
        ShownValue::Real(real) => Some(real.round() as i32),
        _ => None,
    }
}

fn flag_of(shown: &ShownValue) -> Option<bool> {
    match shown {
        ShownValue::Flag(flag) => Some(*flag),
        _ => None,
    }
}

fn chosen_of(shown: &ShownValue) -> Option<&str> {
    match shown {
        ShownValue::Choice(choice) => Some(choice.as_str()),
        _ => None,
    }
}

fn changed_setting(settings: &mut MotionPathSettings, identifier: &str, shown: &ShownValue) -> bool {
    match identifier {
        "type" => {
            settings.display = match chosen_of(shown) {
                Some("CURRENT_FRAME") => MotionPathDisplay::CurrentFrame,
                Some("RANGE") => MotionPathDisplay::Range,
                _ => return false,
            }
        }
        "range" => {
            settings.range = match chosen_of(shown) {
                Some("KEYS_ALL") => MotionPathRange::KeysAll,
                Some("KEYS_SELECTED") => MotionPathRange::KeysSelected,
                Some("SCENE") => MotionPathRange::Scene,
                Some("MANUAL") => MotionPathRange::Manual,
                _ => return false,
            }
        }
        "bake_location" => {
            settings.bake_location = match chosen_of(shown) {
                Some("HEADS") => MotionPathBakeLocation::Heads,
                Some("TAILS") => MotionPathBakeLocation::Tails,
                _ => return false,
            }
        }
        "show_frame_numbers" => match flag_of(shown) {
            Some(flag) => settings.show_frame_numbers = flag,
            None => return false,
        },
        "show_keyframe_highlight" => match flag_of(shown) {
            Some(flag) => settings.show_keyframe_highlight = flag,
            None => return false,
        },
        "show_keyframe_numbers" => match flag_of(shown) {
            Some(flag) => settings.show_keyframe_numbers = flag,
            None => return false,
        },
        "show_keyframe_action_all" => match flag_of(shown) {
            Some(flag) => settings.show_keyframe_action_all = flag,
            None => return false,
        },
        "use_camera_space_bake" => match flag_of(shown) {
            Some(flag) => settings.camera_space = flag,
            None => return false,
        },
        "frame_step" => match whole_of(shown) {
            Some(whole) => settings.frame_step = whole,
            None => return false,
        },
        "frame_start" => match whole_of(shown) {
            Some(whole) => settings.frame_start = whole,
            None => return false,
        },
        "frame_end" => match whole_of(shown) {
            Some(whole) => settings.frame_end = whole,
            None => return false,
        },
        "frame_before" => match whole_of(shown) {
            Some(whole) => settings.frame_before = whole,
            None => return false,
        },
        "frame_after" => match whole_of(shown) {
            Some(whole) => settings.frame_after = whole,
            None => return false,
        },
        _ => return false,
    }

    true
}

fn collection_flag_command(flag: &str, id: CollectionId, set: bool) -> Command {
    match flag {
        "exclude" => Command::SetCollectionExcluded { id, excluded: set },
        "holdout" => Command::SetCollectionHoldout { id, holdout: set },
        _ => Command::SetCollectionIndirectOnly { id, indirect_only: set },
    }
}

pub fn settings_row_property(engine: &EngineSnapshot, path: &str) -> Option<LiveProperty> {
    match parse_settings_row(path)? {
        SettingsRow::CollectionFlag { collection, flag } => {
            let found = engine.collection_flags(collection_named(engine, collection)?)?;
            let shown = match flag {
                "exclude" => found.excluded,
                "holdout" => found.holdout,
                _ => found.indirect_only,
            };

            Some(LiveProperty {
                value: ShownValue::Flag(shown),
                control: Some(PropertyControl::Toggle),
                settable: true,
                arrives: None,
            })
        }
        SettingsRow::MotionPath { object, posed, identifier } => {
            let settings = motion_settings_of(engine, object, posed)?;
            let shown = shown_setting(&settings, identifier)?;
            let control = choices_of(identifier).map(|choices| PropertyControl::Choice {
                options: choices
                    .iter()
                    .map(|(identifier, label)| ChoiceOption {
                        identifier: (*identifier).to_owned(),
                        label: (*label).to_owned(),
                        icon: None,
                        tooltip: None,
                        arrives: None,
                    })
                    .collect(),
                expanded: false,
            });

            Some(LiveProperty { value: shown, control, settable: true, arrives: None })
        }
    }
}

pub fn settings_row_request(engine: &EngineSnapshot, path: &str, shown: &ShownValue) -> Option<Action> {
    match parse_settings_row(path)? {
        SettingsRow::CollectionFlag { collection, flag } => {
            let id = collection_named(engine, collection)?;
            let set = flag_of(shown)?;

            Some(Action::Pipeline(PipelineAction::Execute {
                command: Box::new(collection_flag_command(flag, id, set)),
                gesture: None,
            }))
        }
        SettingsRow::MotionPath { object, posed, identifier } => {
            let mut settings = motion_settings_of(engine, object, posed)?;

            if !changed_setting(&mut settings, identifier, shown) {
                return None;
            }

            let settings = Box::new(settings);

            match posed {
                true => Some(Action::Modifier(ModifierAction::BoneMotionPaths {
                    operation: BoneMotionPathOperation::SetSettings { settings },
                })),
                false => Some(Action::Object(ObjectAction::MotionPaths {
                    operation: MotionPathOperation::SetSettings { settings },
                })),
            }
        }
    }
}
