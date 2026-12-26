use crate::region::constraint_cards::constraint_card_request;
use crate::region::line_style_content::freestyle_action;
use crate::region::path_key_quoting::quoted;
use melyth_action_values::animation_core_values::keying_targets::KeyTarget;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::preferences::bone_placement::ListMoveDirection;
use melyth_action_values::rigging::cache_file_users::CacheFileUser;
use melyth_action_values::rigging::constraint_choices::ConstraintDirection;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::data::DataAction;
use melyth_actions::grease_pencil_modifier_action::GreasePencilModifierAction;
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::property_animation::PropertyAnimation;
use crate::operations::row_operation::KeyframeEdit;
use crate::panels::modifier_command::ModifierCommand;
use crate::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_FILE_RELOAD, CACHE_FILE_UNLINK, CACHE_LAYER_MOVE, CACHE_LAYER_REMOVE, modifier_widget_key,
};
use crate::panels::properties_content::{PropertiesContent, StackKind};
use crate::panels::stack_operator::{StackOperator, StackVerb};
use crate::region::animated_action_rows::action_row_operator_request;
use crate::region::brush_texture_rows::brush_texture_operator_request;
use crate::region::custom_property_reading::custom_property_operator_request;
use crate::region::list_row_edits::list_row_drop_action;
use crate::region::live_property_reading::parse_engine_path;
use crate::region::melyth_region_data_blocks::data_block_operator_request;
use crate::region::melyth_region_list_rows::ListRowRequest;
use crate::region::melyth_region_lists::list_row_request;
use crate::region::melyth_region_node_modifier::node_modifier_command_request;
use crate::region::melyth_region_physics_commands::{physics_cache_request, physics_tab_operator_request};
use crate::region::melyth_region_widgets::{area_drag_request, ramp_stop_request};
use crate::region::modifier_panel_commands::modifier_panel_action;
use crate::region::plane_track_image_rows::plane_track_image_operator_request;
use crate::region::pointer_pickers::pointer_operator_request;
use crate::region::properties_editor::PropertiesEditor;
use crate::region::property_curves::property_animation_action;
use crate::region::property_press::property_action_of;
use crate::region::repeated_row_content::repeated_row_request;
use crate::region::strip_modifier_content::strip_modifier_action;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CacheFileCommand {
    Reload,
    Unlink,
    LayerRemove,
    LayerMove,
}

fn parse_cache_file_command(action: &str) -> Option<CacheFileCommand> {
    match action {
        CACHE_FILE_RELOAD => Some(CacheFileCommand::Reload),
        CACHE_FILE_UNLINK => Some(CacheFileCommand::Unlink),
        CACHE_LAYER_REMOVE => Some(CacheFileCommand::LayerRemove),
        CACHE_LAYER_MOVE => Some(CacheFileCommand::LayerMove),
        _ => None,
    }
}

fn needs_the_app(edit: PropertyAnimation) -> bool {
    matches!(
        edit,
        PropertyAnimation::AddDriver | PropertyAnimation::EditDriver | PropertyAnimation::ViewInGraphEditor { .. }
    )
}

pub fn template_operator_request(engine: &dyn SnapshotReads, operation: &PressedOperation) -> Option<Action> {
    action_row_operator_request(operation)
        .or_else(|| data_block_operator_request(None, operation))
        .or_else(|| plane_track_image_operator_request(engine, operation))
        .or_else(|| brush_texture_operator_request(engine, None, operation))
        .or_else(|| pointer_operator_request(operation))
}

pub fn panel_press_request(
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    operation: &PressedOperation,
) -> Option<Action> {
    match operation {
        PressedOperation::RampStop { ramp, edit } => ramp_stop_request(content, ramp, *edit),
        PressedOperation::AreaDrag(drag) => area_drag_request(content, drag),
        PressedOperation::Template { .. } => template_operator_request(engine, operation),
        _ => None,
    }
}

fn press_action_of(
    engine: &dyn SnapshotReads,
    editor: &PropertiesEditor,
    operation: &PressedOperation,
) -> Option<Action> {
    match operation {
        PressedOperation::Stack(operator) => stack_request_of(engine, editor, *operator),
        PressedOperation::Modifier(command) => modifier_command_request(engine, editor, command),
        PressedOperation::RampStop { .. } | PressedOperation::AreaDrag(_) | PressedOperation::Template { .. } => {
            panel_press_request(engine, editor.content(), operation)
        }
        PressedOperation::UnsetProperty { path } => {
            let path = parse_engine_path(path).ok()?;

            Some(Action::Data(DataAction::UnsetProperty { path }))
        }
        PressedOperation::Keyframe { path, edit } => {
            let target = KeyTarget::Property { path: parse_engine_path(path).ok()?.to_string(), all: false };

            Some(Action::Animation(match edit {
                KeyframeEdit::Insert => AnimationAction::InsertKeyframes { target },
                KeyframeEdit::Delete => AnimationAction::DeleteKeyframes { target },
            }))
        }
        PressedOperation::PropertyAnimation { path, edit } if !needs_the_app(*edit) => {
            property_animation_action(path, *edit).map(Action::Animation)
        }
        PressedOperation::ListRowDrop(dropped) => list_row_drop_action(engine, dropped),
        PressedOperation::Cache(site) => physics_cache_request(editor.content(), site),
        PressedOperation::Operator { operator, choice } => physics_tab_operator_request(*operator, choice)
            .or_else(|| custom_property_operator_request(*operator, choice))
            .or_else(|| constraint_card_request(engine, editor.content(), (*operator, choice)))
            .or_else(|| repeated_row_request(engine, *operator, choice)),
        _ => None,
    }
}

pub fn properties_command_plan(
    engine: &dyn SnapshotReads,
    editor: &PropertiesEditor,
    operation: &PressedOperation,
) -> Option<PressPlan> {
    if let Some(action) = press_action_of(engine, editor, operation) {
        return Some(PressPlan::of_action(action));
    }

    let PressedOperation::ListRow(row) = operation else { return None };

    match list_row_request(editor.content(), engine, row)? {
        ListRowRequest::Action(action) => Some(PressPlan::of_action(*action)),
        ListRowRequest::Property { path, index } => {
            let action = property_action_of(engine, &path, &ShownValue::Whole(index), None);

            Some(action.map_or_else(PressPlan::default, PressPlan::of_action))
        }
    }
}

fn modifier_command_request(
    engine: &dyn SnapshotReads,
    editor: &PropertiesEditor,
    command: &ModifierCommand,
) -> Option<Action> {
    let name = editor.content().modifiers.get(command.index)?.name.clone();
    let part = engine.active_part()?;
    if let Some(cache_command) = parse_cache_file_command(&command.action) {
        return cache_file_request(engine, editor, (command, cache_command), part.0, &name);
    }
    if let Some(action) = node_modifier_command_request(command, part.0, &name) {
        return Some(action);
    }

    let reshape_from = engine.selected_parts().into_iter().find(|selected| *selected != part).map(|from| from.0);

    modifier_panel_action(command, part.0, &name, reshape_from)
}

fn cache_file_request(
    engine: &dyn SnapshotReads,
    editor: &PropertiesEditor,
    (command, cache_command): (&ModifierCommand, CacheFileCommand),
    part: u64,
    name: &str,
) -> Option<Action> {
    let root = editor.content().panel_root_of(&modifier_widget_key(command.index, CACHE_FILE_KEY))?;
    let cache_file = engine
        .data_block_rows(DataBlockKind::CacheFile)
        .into_iter()
        .find(|found| format!("cache_files[\"{}\"]", quoted(&found.name)) == root)?
        .id;
    let field = |key: &str| command.fields.iter().find(|(found, _)| found == key).map(|(_, shown)| shown.clone());

    let built = match cache_command {
        CacheFileCommand::Reload => DataAction::ReloadCacheFile { cache_file },
        CacheFileCommand::Unlink => DataAction::SetCacheFileUser {
            user: CacheFileUser::Modifier { part, modifier: name.to_owned() },
            cache_file: None,
        },
        CacheFileCommand::LayerRemove => DataAction::RemoveCacheFileLayer { cache_file },
        CacheFileCommand::LayerMove => DataAction::MoveCacheFileLayer {
            cache_file,
            direction: match field("direction")?.as_str() {
                "up" => ListMoveDirection::Up,
                "down" => ListMoveDirection::Down,
                _ => return None,
            },
        },
    };

    Some(Action::Data(built))
}

fn stack_request_of(engine: &dyn SnapshotReads, editor: &PropertiesEditor, operator: StackOperator) -> Option<Action> {
    let name = editor.content().stack(operator.kind).get(operator.index)?.name.clone();

    if operator.kind == StackKind::StripModifier {
        return strip_modifier_action(operator.verb, name);
    }

    if matches!(operator.kind, StackKind::LineStyle(_) | StackKind::StyleModule) {
        return freestyle_action(operator, name);
    }

    if operator.kind == StackKind::ShaderEffect {
        return effect_action(operator.verb, name);
    }

    let part = engine.active_part()?;
    let bone =
        engine.object_facts(part).and_then(|object| object.armature?.active_bone).map(|active_bone| active_bone.name);

    stack_action_request(operator, part.0, &name, bone.as_deref())
}

fn effect_action(verb: StackVerb, shaderfx: String) -> Option<Action> {
    Some(Action::GreasePencilModifier(match verb {
        StackVerb::Apply | StackVerb::Activate | StackVerb::FillRange => return None,
        StackVerb::MoveUp => GreasePencilModifierAction::ShaderfxMoveUp { shaderfx },
        StackVerb::MoveDown => GreasePencilModifierAction::ShaderfxMoveDown { shaderfx },
        StackVerb::Duplicate => GreasePencilModifierAction::ShaderfxCopy { shaderfx },
        StackVerb::Remove => GreasePencilModifierAction::ShaderfxRemove { shaderfx },
    }))
}

fn stack_action_request(operator: StackOperator, part: u64, name: &str, bone: Option<&str>) -> Option<Action> {
    let (part, modifier) = (Some(part), name.to_owned());

    if operator.kind == StackKind::Modifier {
        return Some(Action::Modifier(match operator.verb {
            StackVerb::Activate | StackVerb::FillRange => return None,
            StackVerb::Apply => ModifierAction::ApplyModifier { part, modifier },
            StackVerb::MoveUp => ModifierAction::MoveModifierUp { part, modifier },
            StackVerb::MoveDown => ModifierAction::MoveModifierDown { part, modifier },
            StackVerb::Duplicate => ModifierAction::DuplicateModifier { part, modifier },
            StackVerb::Remove => ModifierAction::RemoveModifier { part, modifier },
        }));
    }

    let bone = (operator.kind == StackKind::BoneConstraint).then_some(bone).flatten().map(str::to_owned);
    let constraint = modifier;

    Some(Action::Modifier(match operator.verb {
        StackVerb::Activate | StackVerb::FillRange => return None,
        StackVerb::Apply => ModifierAction::ApplyConstraint { part, bone, constraint },
        StackVerb::MoveUp => {
            ModifierAction::MoveConstraint { part, bone, constraint, direction: ConstraintDirection::Up, index: 0 }
        }
        StackVerb::MoveDown => {
            ModifierAction::MoveConstraint { part, bone, constraint, direction: ConstraintDirection::Down, index: 0 }
        }
        StackVerb::Duplicate => ModifierAction::DuplicateConstraint { part, bone, constraint },
        StackVerb::Remove => ModifierAction::RemoveConstraint { part, bone, constraint },
    }))
}
