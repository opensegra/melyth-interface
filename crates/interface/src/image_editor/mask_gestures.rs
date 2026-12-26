use glam::Vec2;

use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::gesture_context::{BOX_THRESHOLD_POINTS, GestureContext};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::mask_editor_tools::{MaskEditorTool, mask_select_mode};
use crate::image_editor::uv_modal::{begin_gesture, end_gesture};
use crate::mask_overlay::mask_pivot::MaskPivot;
use crate::mask_overlay::mask_transform_modal::{MaskModal, MaskModalKind};
use melyth_action_values::mask::point_queries::coord_from_frame;
use melyth_actions::mask::mask_action::{MaskAction, MaskSelectAllAction, MaskSelectMode};
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

pub const MASK_CIRCLE_RADIUS_PIXELS: f32 = 25.0;

#[derive(Clone, Debug, PartialEq)]
pub enum MaskGesture {
    Cursor,
    BoxPick { start: RegionPoint, moved: bool },
    Circle { mode: MaskSelectMode },
    Lasso { points: Vec<RegionPoint>, mode: MaskSelectMode },
    Pending { start: RegionPoint, kind: MaskModalKind, tweaks: bool },
    Modal(MaskModal),
}

fn frame_size(view: &ImageViewTransform) -> Vec2 {
    Vec2::new(view.image_width_pixels.max(1.0) as f32, view.image_height_pixels.max(1.0) as f32)
}

pub fn mask_at(view: &ImageViewTransform, point: RegionPoint) -> [f32; 2] {
    coord_from_frame(Vec2::from(view.uv_at(point)), frame_size(view)).to_array()
}

pub fn point_of_mask(view: &ImageViewTransform, co: [f32; 2]) -> RegionPoint {
    let size = frame_size(view);
    let uv = if size.x < size.y {
        [(co[0] - 0.5) * (size.y / size.x) + 0.5, co[1]]
    } else if size.x > size.y {
        [co[0], (co[1] - 0.5) * (size.x / size.y) + 0.5]
    } else {
        co
    };

    view.point_of_uv(uv)
}

fn applied(action: MaskAction) -> ImageEditorCommand {
    ImageEditorCommand::Apply(Box::new(Action::Mask(action)))
}

fn pick(context: &GestureContext<'_>, point: RegionPoint, passes_through: bool) -> ImageEditorCommand {
    let toggles = context.modifiers.shift;

    applied(MaskAction::Select {
        location: Some(mask_at(&context.view, point)),
        extend: Some(false),
        deselect: Some(false),
        toggle: Some(toggles),
        deselect_all: Some(!toggles),
        select_passthrough: Some(passes_through && !toggles),
    })
}

fn circle(context: &GestureContext<'_>, point: RegionPoint, mode: MaskSelectMode) -> ImageEditorCommand {
    let [x, y] = mask_at(&context.view, point);

    applied(MaskAction::SelectCircle {
        x: Some(x),
        y: Some(y),
        radius: Some(MASK_CIRCLE_RADIUS_PIXELS),
        mode: Some(mode),
    })
}

fn modal_pivot(context: &GestureContext<'_>, start: RegionPoint) -> MaskPivot {
    let view = &context.view;
    let cursor = view.point_of_uv(context.settings.uv_cursor);
    let canvas = &context.snapshot.mask.canvas;

    MaskPivot::of_selection(
        (canvas.selection_median, canvas.selection_middle),
        (&context.snapshot.uv_tools.pivot, cursor),
        &|position| point_of_mask(view, position),
        &|point| mask_at(view, point),
    )
    .unwrap_or_else(|| MaskPivot::at(start))
}

pub fn press_mask(
    context: &mut GestureContext<'_>,
    point: RegionPoint,
) -> (Option<MaskGesture>, Vec<ImageEditorCommand>) {
    let mode = mask_select_mode(context.subtracts(), context.modifiers.shift);

    match context.settings.mask_tool {
        MaskEditorTool::Cursor => {
            context.settings.uv_cursor = context.view.uv_at(point);

            (Some(MaskGesture::Cursor), Vec::new())
        }
        MaskEditorTool::Tweak => {
            let commands = vec![pick(context, point, true)];

            (Some(MaskGesture::Pending { start: point, kind: MaskModalKind::Move, tweaks: true }), commands)
        }
        MaskEditorTool::SelectBox => (Some(MaskGesture::BoxPick { start: point, moved: false }), Vec::new()),
        MaskEditorTool::SelectCircle => {
            let mut commands = Vec::new();
            let mode = if mode == MaskSelectMode::Set {
                commands.push(applied(MaskAction::SelectAll { select_action: Some(MaskSelectAllAction::Deselect) }));
                MaskSelectMode::Add
            } else {
                mode
            };

            commands.push(circle(context, point, mode));

            (Some(MaskGesture::Circle { mode }), commands)
        }
        MaskEditorTool::SelectLasso => (Some(MaskGesture::Lasso { points: vec![point], mode }), Vec::new()),
        tool => match tool.modal_kind() {
            Some(kind) => (Some(MaskGesture::Pending { start: point, kind, tweaks: false }), Vec::new()),
            None => (None, Vec::new()),
        },
    }
}

fn start_modal(
    context: &mut GestureContext<'_>,
    start: RegionPoint,
    kind: MaskModalKind,
) -> (MaskModal, Vec<ImageEditorCommand>) {
    let gesture = context.next_gesture();
    let modal = MaskModal::starting(kind, gesture, start, modal_pivot(context, start));

    (modal, begin_gesture(gesture, context.area_key))
}

fn modal_step(modal: &mut MaskModal, view: &ImageViewTransform, location: RegionPoint) -> Option<ImageEditorCommand> {
    modal.step_to(location, &|point| mask_at(view, point)).map(applied)
}

fn moved_past_threshold(start: RegionPoint, point: RegionPoint) -> bool {
    (point.x - start.x).hypot(point.y - start.y) > BOX_THRESHOLD_POINTS
}

pub fn move_mask(
    context: &mut GestureContext<'_>,
    gesture: &mut MaskGesture,
    point: RegionPoint,
) -> Vec<ImageEditorCommand> {
    match gesture {
        MaskGesture::Cursor => {
            context.settings.uv_cursor = context.view.uv_at(point);

            Vec::new()
        }
        MaskGesture::BoxPick { start, moved } => {
            *moved = *moved || moved_past_threshold(*start, point);

            Vec::new()
        }
        MaskGesture::Circle { mode } => vec![circle(context, point, *mode)],
        MaskGesture::Lasso { points, .. } => {
            points.push(point);

            Vec::new()
        }
        MaskGesture::Pending { start, kind, .. } => {
            if !moved_past_threshold(*start, point) {
                return Vec::new();
            }

            let (mut modal, mut commands) = start_modal(context, *start, *kind);

            commands.extend(modal_step(&mut modal, &context.view, point));
            *gesture = MaskGesture::Modal(modal);

            commands
        }
        MaskGesture::Modal(modal) => modal_step(modal, &context.view, point).into_iter().collect(),
    }
}

fn box_select(context: &GestureContext<'_>, start: RegionPoint, point: RegionPoint) -> ImageEditorCommand {
    let first = mask_at(&context.view, start);
    let second = mask_at(&context.view, point);

    applied(MaskAction::SelectBox {
        xmin: Some(first[0].min(second[0])),
        xmax: Some(first[0].max(second[0])),
        ymin: Some(first[1].min(second[1])),
        ymax: Some(first[1].max(second[1])),
        mode: Some(mask_select_mode(context.subtracts(), context.modifiers.shift)),
    })
}

pub fn release_mask(
    context: &mut GestureContext<'_>,
    gesture: MaskGesture,
    point: RegionPoint,
) -> Vec<ImageEditorCommand> {
    match gesture {
        MaskGesture::BoxPick { start, moved: true } => vec![box_select(context, start, point)],
        MaskGesture::Pending { tweaks: true, .. } if context.modifiers.shift => Vec::new(),
        MaskGesture::BoxPick { .. } | MaskGesture::Pending { .. } => vec![pick(context, point, false)],
        MaskGesture::Lasso { points, mode } if points.len() > 2 => {
            let path = points.iter().map(|shown| mask_at(&context.view, *shown)).collect();

            vec![applied(MaskAction::SelectLasso { path: Some(path), mode: Some(mode) })]
        }
        MaskGesture::Modal(modal) => vec![end_gesture(modal.gesture, false)],
        MaskGesture::Lasso { .. } | MaskGesture::Circle { .. } | MaskGesture::Cursor => Vec::new(),
    }
}

pub fn cancel_mask(gesture: MaskGesture) -> Vec<ImageEditorCommand> {
    match gesture {
        MaskGesture::Modal(modal) => vec![end_gesture(modal.gesture, true)],
        _ => Vec::new(),
    }
}
