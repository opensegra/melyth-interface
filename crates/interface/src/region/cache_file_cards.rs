use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::preferences::bone_placement::ListMoveDirection;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::rigging::cache_file_users::CacheFileUser;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::modifier_command::ModifierCommand;
use crate::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_FILE_RELOAD, CACHE_FILE_UNLINK, CACHE_LAYER_MOVE, CACHE_LAYER_REMOVE, CACHE_LAYERS_KEY,
    STACK_FIELD, stack_widget_key,
};
use crate::panels::properties_content::{ListContent, PropertiesContent, StackKind};
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::read_property;

const CACHE_COMMANDS: [&str; 4] = [CACHE_FILE_RELOAD, CACHE_FILE_UNLINK, CACHE_LAYER_REMOVE, CACHE_LAYER_MOVE];
const DIRECTION_FIELD: &str = "direction";

fn cache_file_root(name: &str) -> String {
    format!("cache_files[\"{}\"]", quoted(name))
}

pub fn add_cache_file(
    engine: &dyn SnapshotReads,
    (stack, index, path): (StackKind, usize, &str),
    content: &mut PropertiesContent,
) {
    let pointed = read_property(engine, &format!("{path}.{CACHE_FILE_KEY}"));
    let Some(PropertyValue::Text(name) | PropertyValue::Choice(name)) = pointed else { return };
    let Some(cache_file) = engine.cache_file_facts(&name) else { return };

    content.panel_roots.push((stack_widget_key(stack, index, CACHE_FILE_KEY), cache_file_root(&name)));
    content.add_list((
        stack_widget_key(stack, index, CACHE_LAYERS_KEY),
        ListContent {
            rows: cache_file.layers.names,
            active: cache_file.layers.active,
            arrival: None,
            checks: Vec::new(),
            icons: Vec::new(),
        },
    ));
}

pub fn cache_file_user(
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    (stack, index): (StackKind, usize),
) -> Option<CacheFileUser> {
    let name = content.stack(stack).get(index)?.name.clone();
    let part = engine.active_part()?;

    match stack {
        StackKind::Modifier => Some(CacheFileUser::Modifier { part: part.0, modifier: name }),
        StackKind::ObjectConstraint => Some(CacheFileUser::Constraint { part: part.0, bone: None, constraint: name }),
        StackKind::BoneConstraint => Some(CacheFileUser::Constraint {
            part: part.0,
            bone: Some(engine.object_facts(part)?.armature?.active_bone?.name),
            constraint: name,
        }),
        _ => None,
    }
}

pub fn shown_cache_file(
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    (stack, index): (StackKind, usize),
) -> Option<u64> {
    let root = content.panel_root_of(&stack_widget_key(stack, index, CACHE_FILE_KEY))?;

    engine
        .data_block_rows(DataBlockKind::CacheFile)
        .into_iter()
        .find(|found| cache_file_root(&found.name) == root)
        .map(|found| found.id)
}

pub fn is_cache_file_command(command: &ModifierCommand) -> bool {
    CACHE_COMMANDS.contains(&command.action.as_str())
}

fn command_field<'command>(command: &'command ModifierCommand, key: &str) -> Option<&'command str> {
    command.fields.iter().find(|(found, _)| found == key).map(|(_, shown)| shown.as_str())
}

pub fn cache_file_request(
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    command: &ModifierCommand,
) -> Option<Action> {
    let stack = command_field(command, STACK_FIELD).map_or(Some(StackKind::Modifier), StackKind::of_id)?;
    let place = (stack, command.index);
    let cache_file = shown_cache_file(engine, content, place)?;

    let built = match command.action.as_str() {
        CACHE_FILE_RELOAD => DataAction::ReloadCacheFile { cache_file },
        CACHE_FILE_UNLINK => {
            DataAction::SetCacheFileUser { user: cache_file_user(engine, content, place)?, cache_file: None }
        }
        CACHE_LAYER_REMOVE => DataAction::RemoveCacheFileLayer { cache_file },
        CACHE_LAYER_MOVE => DataAction::MoveCacheFileLayer {
            cache_file,
            direction: match command_field(command, DIRECTION_FIELD)? {
                "up" => ListMoveDirection::Up,
                "down" => ListMoveDirection::Down,
                _ => return None,
            },
        },
        _ => return None,
    };

    Some(Action::Data(built))
}
