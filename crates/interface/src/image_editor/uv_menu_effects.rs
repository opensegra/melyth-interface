use crate::image_editor::image_menu_effect::{
    ImageCursorSnapTarget, LocalToggle, MenuContext, MenuEffect, applied, tool_toggle,
};
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::image_editor::image_tool_field::ImageToolField;
use crate::image_editor::uv_editor_tools::{OneShotSelect, UvModalKind};
use melyth_actions_core::uv::uv_action::{
    UvAction, UvAlignAxis, UvSelectAllAction, UvSelectOperation, UvSimilarType, UvSnapTarget, UvUnwrapMethod,
};
use melyth_actions::operator_ids::Action;

fn uv(action: UvAction) -> MenuEffect {
    applied(Action::Uv(action))
}

fn unwrapped(method: UvUnwrapMethod) -> MenuEffect {
    uv(UvAction::Unwrap {
        in_uv_editor: Some(true),
        method: Some(method),
        fill_holes: None,
        margin_method: None,
        margin: None,
        use_original_bounds: None,
        all_faces: None,
        iterations: None,
        no_flip: None,
        use_weights: None,
        weight_group: None,
        weight_factor: None,
        correct_aspect: None,
        use_subsurf_data: None,
    })
}

fn aligned(axis: UvAlignAxis) -> MenuEffect {
    uv(UvAction::Align { axis: Some(axis), position_mode: None })
}

fn moved_on_axis(step_size: f32) -> MenuEffect {
    uv(UvAction::MoveOnAxis { axis_y: None, distance: Some(1), step_size: Some(step_size) })
}

fn snapped(target: UvSnapTarget, cursor: Option<[f32; 2]>, image_size: Option<[f32; 2]>) -> MenuEffect {
    uv(UvAction::SnapSelected { target, cursor, image_size })
}

fn all_selected(operation: UvSelectAllAction) -> MenuEffect {
    uv(UvAction::SelectAll { operation: Some(operation) })
}

fn similar(kind: UvSimilarType) -> MenuEffect {
    uv(UvAction::SelectSimilar { kind, compare: None, threshold: None })
}

fn unwrap_effect(menu_item: ImageMenuItem) -> Option<MenuEffect> {
    let effect = match menu_item {
        ImageMenuItem::UvUnwrap => unwrapped(UvUnwrapMethod::Conformal),
        ImageMenuItem::UvUnwrapAngleBased => unwrapped(UvUnwrapMethod::AngleBased),
        ImageMenuItem::UvUnwrapMinimumStretch => unwrapped(UvUnwrapMethod::MinimumStretch),
        ImageMenuItem::UvSmartProject => uv(UvAction::SmartProject {
            in_uv_editor: Some(true),
            angle_limit: None,
            island_margin: None,
            area_weight: None,
            margin_method: None,
            rotate_method: None,
            scale_to_bounds: None,
            correct_aspect: None,
        }),
        ImageMenuItem::UvCubeProject => uv(UvAction::CubeProject {
            in_uv_editor: Some(true),
            cube_size: None,
            clip_to_bounds: None,
            live_unwrap: None,
            scale_to_bounds: None,
            correct_aspect: None,
        }),
        ImageMenuItem::UvCylinderProject => uv(UvAction::CylinderProject {
            in_uv_editor: Some(true),
            direction: None,
            align: None,
            pole: None,
            seam: None,
            radius: None,
            clip_to_bounds: None,
            live_unwrap: None,
            scale_to_bounds: None,
            correct_aspect: None,
        }),
        ImageMenuItem::UvSphereProject => uv(UvAction::SphereProject {
            in_uv_editor: Some(true),
            direction: None,
            align: None,
            pole: None,
            seam: None,
            clip_to_bounds: None,
            live_unwrap: None,
            scale_to_bounds: None,
            correct_aspect: None,
        }),
        ImageMenuItem::UvReset => uv(UvAction::Reset),
        ImageMenuItem::UvPackIslands => uv(UvAction::PackIslands {
            rotate: None,
            rotate_method: None,
            scale: None,
            merge_overlap: None,
            margin_method: None,
            margin: None,
            pin: None,
            pin_method: None,
            shape_method: None,
            udim_source: None,
        }),
        ImageMenuItem::UvAverageIslandsScale => uv(UvAction::AverageIslandsScale { scale_uv: None, shear: None }),
        ImageMenuItem::UvMinimizeStretch => {
            uv(UvAction::MinimizeStretch { fill_holes: None, blend: None, iterations: None })
        }
        _ => return None,
    };

    Some(effect)
}

fn align_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> Option<MenuEffect> {
    let cursor = context.settings.uv_cursor;
    let effect = match menu_item {
        ImageMenuItem::UvAlign => aligned(UvAlignAxis::AlignAuto),
        ImageMenuItem::UvAlignAlignS => aligned(UvAlignAxis::Straighten),
        ImageMenuItem::UvAlignAlignT => aligned(UvAlignAxis::StraightenX),
        ImageMenuItem::UvAlignAlignU => aligned(UvAlignAxis::StraightenY),
        ImageMenuItem::UvAlignAlignX => aligned(UvAlignAxis::AlignX),
        ImageMenuItem::UvAlignAlignY => aligned(UvAlignAxis::AlignY),
        ImageMenuItem::UvWeld => uv(UvAction::Weld),
        ImageMenuItem::UvAlignRotation => uv(UvAction::AlignRotation { method: None, axis: None }),
        ImageMenuItem::UvRandomizeUvTransform => uv(UvAction::RandomizeUvTransform {
            random_seed: None,
            use_loc: None,
            loc: None,
            use_rot: None,
            rot: None,
            use_scale: None,
            scale_even: None,
            scale: None,
        }),
        ImageMenuItem::UvCopy => uv(UvAction::Copy),
        ImageMenuItem::UvPaste => uv(UvAction::Paste),
        ImageMenuItem::UvStitch => uv(UvAction::Stitch {
            use_limit: None,
            snap_islands: None,
            limit: None,
            static_island: None,
            active_object_index: None,
            midpoint_snap: None,
            clear_seams: None,
            mode: None,
        }),
        ImageMenuItem::UvArrangeIslands => uv(UvAction::ArrangeIslands {
            initial_position: None,
            axis_y: None,
            align: None,
            order: None,
            margin: None,
            cursor: Some(cursor),
            tile_grid: None,
        }),
        ImageMenuItem::UvMoveOnAxis => moved_on_axis(1.0),
        ImageMenuItem::UvMoveOnAxisPixel => moved_on_axis((1.0 / context.image_size_pixels[0].max(1.0)) as f32),
        ImageMenuItem::UvMoveOnAxisDynamic => moved_on_axis(0.1),
        ImageMenuItem::UvRemoveDoubles => {
            uv(UvAction::RemoveDoubles { threshold: None, use_unselected: None, use_shared_vertex: None })
        }
        ImageMenuItem::UvCopyMirroredFaces => {
            uv(UvAction::CopyMirroredFaces { mesh_axis: None, uv_axis: None, precision: None })
        }
        _ => return None,
    };

    Some(effect)
}

fn snap_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> Option<MenuEffect> {
    let cursor = Some(context.settings.uv_cursor);
    let size = [context.image_size_pixels[0] as f32, context.image_size_pixels[1] as f32];
    let effect = match menu_item {
        ImageMenuItem::UvSnapSelected => snapped(UvSnapTarget::Pixels, None, Some(size)),
        ImageMenuItem::UvSnapSelectedCursor => snapped(UvSnapTarget::Cursor, cursor, None),
        ImageMenuItem::UvSnapSelectedCursorOffset => snapped(UvSnapTarget::CursorOffset, cursor, None),
        ImageMenuItem::UvSnapSelectedAdjacentUnselected => snapped(UvSnapTarget::AdjacentUnselected, None, None),
        ImageMenuItem::UvSnapCursor => MenuEffect::SnapCursor(ImageCursorSnapTarget::Pixels),
        ImageMenuItem::UvSnapCursorSelected => MenuEffect::SnapCursor(ImageCursorSnapTarget::Selected),
        ImageMenuItem::UvSnapCursorOrigin => MenuEffect::SnapCursor(ImageCursorSnapTarget::Origin),
        _ => return None,
    };

    Some(effect)
}

fn similar_effect(menu_item: ImageMenuItem) -> Option<MenuEffect> {
    let effect = match menu_item {
        ImageMenuItem::UvSelectSimilarPin => similar(UvSimilarType::Pin),
        ImageMenuItem::UvSelectSimilarLength => similar(UvSimilarType::Length),
        ImageMenuItem::UvSelectSimilarLength3d => similar(UvSimilarType::Length3d),
        ImageMenuItem::UvSelectSimilarArea => similar(UvSimilarType::Area),
        ImageMenuItem::UvSelectSimilarArea3d => similar(UvSimilarType::Area3d),
        ImageMenuItem::UvSelectSimilarMaterial => similar(UvSimilarType::Material),
        ImageMenuItem::UvSelectSimilarObject => similar(UvSimilarType::Object),
        ImageMenuItem::UvSelectSimilarSides => similar(UvSimilarType::Sides),
        ImageMenuItem::UvSelectSimilarWinding => similar(UvSimilarType::Winding),
        ImageMenuItem::UvSelectSimilarFace => similar(UvSimilarType::Face),
        _ => return None,
    };

    Some(effect)
}

fn select_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> Option<MenuEffect> {
    let cursor = context.settings.uv_cursor;
    let tile = [cursor[0].floor() as i32, cursor[1].floor() as i32];
    let effect = match menu_item {
        ImageMenuItem::UvSelectAllSelect => all_selected(UvSelectAllAction::Select),
        ImageMenuItem::UvSelectAllDeselect => all_selected(UvSelectAllAction::Deselect),
        ImageMenuItem::UvSelectAllInvert => all_selected(UvSelectAllAction::Invert),
        ImageMenuItem::UvSelectBox => MenuEffect::OneShot(OneShotSelect::Box),
        ImageMenuItem::UvSelectBoxPinned => MenuEffect::OneShot(OneShotSelect::BoxPinned),
        ImageMenuItem::UvSelectCircle => MenuEffect::OneShot(OneShotSelect::Circle),
        ImageMenuItem::UvSelectLasso => MenuEffect::OneShot(OneShotSelect::Lasso(UvSelectOperation::Set)),
        ImageMenuItem::UvSelectLassoAdd => MenuEffect::OneShot(OneShotSelect::Lasso(UvSelectOperation::Add)),
        ImageMenuItem::UvSelectLassoSub => MenuEffect::OneShot(OneShotSelect::Lasso(UvSelectOperation::Subtract)),
        ImageMenuItem::UvSelectMore => uv(UvAction::SelectMore),
        ImageMenuItem::UvSelectLess => uv(UvAction::SelectLess),
        ImageMenuItem::UvSelectLinked => uv(UvAction::SelectLinked),
        ImageMenuItem::UvSelectPinned => uv(UvAction::SelectPinned),
        ImageMenuItem::UvSelectOverlap => uv(UvAction::SelectOverlap { extend: None }),
        ImageMenuItem::UvShortestPathSelect => uv(UvAction::ShortestPathSelect),
        ImageMenuItem::UvSelectSplit => uv(UvAction::SelectSplit),
        ImageMenuItem::UvSelectByWinding => uv(UvAction::SelectByWinding { winding: None, extend: None }),
        ImageMenuItem::UvSelectTile => uv(UvAction::SelectTile { tile, extend: None }),
        _ => return similar_effect(menu_item),
    };

    Some(effect)
}

fn mark_effect(menu_item: ImageMenuItem) -> Option<MenuEffect> {
    let effect = match menu_item {
        ImageMenuItem::UvPin => uv(UvAction::Pin { clear: None, invert: None }),
        ImageMenuItem::UvPinClear => uv(UvAction::Pin { clear: Some(true), invert: None }),
        ImageMenuItem::UvPinInvert => uv(UvAction::Pin { clear: None, invert: Some(true) }),
        ImageMenuItem::UvHide => uv(UvAction::Hide { unselected: None }),
        ImageMenuItem::UvHideUnselected => uv(UvAction::Hide { unselected: Some(true) }),
        ImageMenuItem::UvReveal => uv(UvAction::Reveal { select: None }),
        ImageMenuItem::UvMarkSeam => uv(UvAction::MarkSeam { clear: None }),
        ImageMenuItem::UvMarkSeamClear => uv(UvAction::MarkSeam { clear: Some(true) }),
        ImageMenuItem::UvSeamsFromIslands => uv(UvAction::SeamsFromIslands { mark_seams: None, mark_sharp: None }),
        _ => return None,
    };

    Some(effect)
}

fn transform_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> Option<MenuEffect> {
    let settings = context.settings;
    let mirrored = |scale: [f32; 2]| {
        uv(UvAction::Transform {
            translate: None,
            rotate: None,
            scale: Some(scale),
            shear: None,
            clip_to_bounds: Some(settings.locks_bounds),
            live_unwrap: Some(settings.live_unwrap),
            pivot: None,
            gesture: None,
        })
    };
    let effect = match menu_item {
        ImageMenuItem::TransformTranslate => MenuEffect::StartModal(UvModalKind::Move),
        ImageMenuItem::TransformRotate => MenuEffect::StartModal(UvModalKind::Rotate),
        ImageMenuItem::TransformResize => MenuEffect::StartModal(UvModalKind::Scale),
        ImageMenuItem::TransformShear => MenuEffect::StartModal(UvModalKind::Shear),
        ImageMenuItem::TransformVertSlide => MenuEffect::StartModal(UvModalKind::VertexSlide),
        ImageMenuItem::TransformEdgeSlide => MenuEffect::StartModal(UvModalKind::EdgeSlide),
        ImageMenuItem::UvRipMove => MenuEffect::RipMove,
        ImageMenuItem::TransformMirrorConstraintAxis0 => mirrored([-1.0, 1.0]),
        ImageMenuItem::TransformMirrorConstraintAxis1 => mirrored([1.0, -1.0]),
        ImageMenuItem::PropertyLockBounds => MenuEffect::Toggle(LocalToggle::LockBounds),
        ImageMenuItem::PropertyUseLiveUnwrap => MenuEffect::Toggle(LocalToggle::LiveUnwrap),
        ImageMenuItem::PropertyUseUvCustomRegion => {
            tool_toggle(ImageToolField::UvUseCustomRegion, !context.snapshot.uv_tools.use_custom_region)
        }
        ImageMenuItem::UvCustomRegionSet => MenuEffect::OneShot(OneShotSelect::CustomRegion),
        _ => return None,
    };

    Some(effect)
}

pub fn uv_effect(menu_item: ImageMenuItem, context: &MenuContext<'_>) -> Option<MenuEffect> {
    unwrap_effect(menu_item)
        .or_else(|| align_effect(menu_item, context))
        .or_else(|| snap_effect(menu_item, context))
        .or_else(|| select_effect(menu_item, context))
        .or_else(|| mark_effect(menu_item))
        .or_else(|| transform_effect(menu_item, context))
}
