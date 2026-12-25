use crate::panels::modifier_command::ModifierCommand;
use melyth_action_values::rigging::preferences::defaults::applies_by_default;
use melyth_action_values::rigging::skin_data::SkinLooseAction;
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_actions::object::modifier_actions::modifier_choices::MultiresSubdivideKind;
use melyth_actions::grease_pencil_modifier_action::GreasePencilModifierAction;
use melyth_action_values::grease_pencil::modifier_segments::SegmentMove;
use melyth_actions::operator_ids::Action;

const MULTIRES_SUBDIVIDE: &str = "multires_subdivide";
const MULTIRES_UNSUBDIVIDE: &str = "multires_unsubdivide";
const MULTIRES_HIGHER_LEVELS_DELETE: &str = "multires_higher_levels_delete";
const MULTIRES_RESHAPE: &str = "multires_reshape";
const MULTIRES_BASE_APPLY: &str = "multires_base_apply";
const MULTIRES_REBUILD_SUBDIV: &str = "multires_rebuild_subdiv";
const MULTIRES_EXTERNAL_PACK: &str = "multires_external_pack";
const MULTIRES_EXTERNAL_SAVE: &str = "multires_external_save";
const SKIN_ARMATURE_CREATE: &str = "skin_armature_create";
const ADD_SKIN_DATA: &str = "add_skin_data";
const SKIN_LOOSE_MARK_CLEAR: &str = "skin_loose_mark_clear";
const SKIN_ROOT_MARK: &str = "skin_root_mark";
const SKIN_RADII_EQUALIZE: &str = "skin_radii_equalize";
const HOOK_RESET: &str = "hook_reset";
const HOOK_RECENTER: &str = "hook_recenter";
const HOOK_SELECT: &str = "hook_select";
const HOOK_ASSIGN: &str = "hook_assign";
const BIND_LAPLACIAN_DEFORM: &str = "bind_laplacian_deform";
const BIND_MESH_DEFORM: &str = "bind_mesh_deform";
const BIND_CORRECTIVE_SMOOTH: &str = "bind_corrective_smooth";
const BIND_SURFACE_DEFORM: &str = "bind_surface_deform";
const DATALAYOUT_TRANSFER: &str = "datalayout_transfer";
const DASH_SEGMENT_ADD: &str = "grease_pencil_dash_modifier_segment_add";
const DASH_SEGMENT_REMOVE: &str = "grease_pencil_dash_modifier_segment_remove";
const DASH_SEGMENT_MOVE: &str = "grease_pencil_dash_modifier_segment_move";
const TIME_SEGMENT_ADD: &str = "grease_pencil_time_modifier_segment_add";
const TIME_SEGMENT_REMOVE: &str = "grease_pencil_time_modifier_segment_remove";
const TIME_SEGMENT_MOVE: &str = "grease_pencil_time_modifier_segment_move";
const LINEART_BAKE_STROKES: &str = "lineart_bake_strokes";
const LINEART_CLEAR: &str = "lineart_clear";

const MODE_FIELD: &str = "mode";
const LOOSE_FIELD: &str = "loose";
const DIRECTION_FIELD: &str = "type";

fn subdivide_kind_of(named: Option<&str>) -> Option<MultiresSubdivideKind> {
    match named {
        None => None,
        Some("catmull_clark") => Some(MultiresSubdivideKind::CatmullClark),
        Some("simple") => Some(MultiresSubdivideKind::Simple),
        Some("linear") => Some(MultiresSubdivideKind::Linear),
        Some(_) => None,
    }
}

fn loose_action_of(named: Option<&str>) -> Option<SkinLooseAction> {
    match named {
        Some("mark") => Some(SkinLooseAction::Mark),
        Some("clear") => Some(SkinLooseAction::Clear),
        _ => None,
    }
}

fn segment_move_of(named: Option<&str>) -> Option<SegmentMove> {
    match named {
        Some("UP") => Some(SegmentMove::Up),
        Some("DOWN") => Some(SegmentMove::Down),
        _ => None,
    }
}

pub fn modifier_panel_action(
    command: &ModifierCommand,
    part: u64,
    name: &str,
    reshape_from: Option<u64>,
) -> Option<Action> {
    let field = |key: &str| command.fields.iter().find(|(found, _)| found == key).map(|(_, shown)| shown.as_str());
    let (held, modifier) = (Some(part), name.to_owned());

    if let Some(action) = grease_pencil_panel_action(command, &modifier, field(DIRECTION_FIELD)) {
        return Some(action);
    }

    let built = match command.action.as_str() {
        MULTIRES_SUBDIVIDE => {
            ModifierAction::MultiresSubdivide { part: held, modifier, mode: subdivide_kind_of(field(MODE_FIELD)) }
        }
        MULTIRES_UNSUBDIVIDE => ModifierAction::MultiresUnsubdivide { part: held, modifier },
        MULTIRES_HIGHER_LEVELS_DELETE => ModifierAction::MultiresHigherLevelsDelete { part: held, modifier },
        MULTIRES_RESHAPE => ModifierAction::MultiresReshape { part: held, modifier, from: reshape_from? },
        MULTIRES_BASE_APPLY => ModifierAction::MultiresBaseApply { part: held, modifier },
        MULTIRES_REBUILD_SUBDIV => ModifierAction::MultiresRebuildSubdiv { part: held, modifier },
        MULTIRES_EXTERNAL_PACK => ModifierAction::MultiresExternalPack { part: held, modifier },
        MULTIRES_EXTERNAL_SAVE => ModifierAction::MultiresExternalSave {
            part: held,
            modifier,
            file_path: String::new(),
            relative_path: applies_by_default(),
        },
        SKIN_ARMATURE_CREATE => ModifierAction::SkinArmatureCreate { part: held, modifier },
        ADD_SKIN_DATA => ModifierAction::AddSkinData { part: held },
        SKIN_LOOSE_MARK_CLEAR => {
            ModifierAction::SkinLooseMarkClear { part: held, loose: loose_action_of(field(LOOSE_FIELD))? }
        }
        SKIN_ROOT_MARK => ModifierAction::SkinRootMark { part: held },
        SKIN_RADII_EQUALIZE => ModifierAction::SkinRadiiEqualize { part: held },
        HOOK_RESET => ModifierAction::HookReset { part: held, modifier },
        HOOK_RECENTER => ModifierAction::HookRecenter { part: held, modifier },
        HOOK_SELECT => ModifierAction::HookSelect { part: held, modifier },
        HOOK_ASSIGN => ModifierAction::HookAssign { part: held, modifier },
        BIND_LAPLACIAN_DEFORM => ModifierAction::BindLaplacianDeform { part: held, modifier },
        BIND_MESH_DEFORM => ModifierAction::BindMeshDeform { part: held, modifier },
        BIND_CORRECTIVE_SMOOTH => ModifierAction::BindCorrectiveSmooth { part: held, modifier },
        BIND_SURFACE_DEFORM => ModifierAction::BindSurfaceDeform { part: held, modifier },
        DATALAYOUT_TRANSFER => ModifierAction::DatalayoutTransfer {
            part: held,
            modifier: Some(modifier),
            data_type: None,
            use_delete: false,
            layers_select_src: None,
            layers_select_dst: None,
        },
        _ => return None,
    };

    Some(Action::Modifier(built))
}

fn grease_pencil_panel_action(command: &ModifierCommand, modifier: &str, direction: Option<&str>) -> Option<Action> {
    let modifier = modifier.to_owned();
    let built = match command.action.as_str() {
        DASH_SEGMENT_ADD => GreasePencilModifierAction::GreasePencilDashModifierSegmentAdd { modifier },
        DASH_SEGMENT_REMOVE => {
            GreasePencilModifierAction::GreasePencilDashModifierSegmentRemove { modifier, index: None }
        }
        DASH_SEGMENT_MOVE => GreasePencilModifierAction::GreasePencilDashModifierSegmentMove {
            modifier,
            direction: segment_move_of(direction)?,
        },
        TIME_SEGMENT_ADD => GreasePencilModifierAction::GreasePencilTimeModifierSegmentAdd { modifier },
        TIME_SEGMENT_REMOVE => {
            GreasePencilModifierAction::GreasePencilTimeModifierSegmentRemove { modifier, index: None }
        }
        TIME_SEGMENT_MOVE => GreasePencilModifierAction::GreasePencilTimeModifierSegmentMove {
            modifier,
            direction: segment_move_of(direction)?,
        },
        LINEART_BAKE_STROKES => GreasePencilModifierAction::LineartBakeStrokes { bake_all: false },
        LINEART_CLEAR => GreasePencilModifierAction::LineartClear { clear_all: false },
        _ => return None,
    };

    Some(Action::GreasePencilModifier(built))
}
