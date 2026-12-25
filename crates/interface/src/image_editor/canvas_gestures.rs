use melyth_interface_draw::point_rect::RegionPoint;

use crate::image_editor::engine_request::{ImageEditorCommand, RequestArgument};
use crate::image_editor::gesture_context::{BOX_THRESHOLD_POINTS, GestureContext};
use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_tool_field::ImageToolField;
use crate::image_editor::image_view_actions::zoom_to_box;
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::mask_gestures::{MaskGesture, cancel_mask, move_mask, press_mask, release_mask};
use crate::image_editor::node_gizmo::{NodeGizmoPointerDrag, drag_request, find_handle_at, pixel_of_point};
use crate::image_editor::uv_editor_tools::{BoxPurpose, OneShotSelect, UvEditorTool};
use crate::image_editor::uv_modal::{UvModal, begin_gesture, end_gesture, nearest_corner};
use crate::image_editor::uv_sculpt_radial::follow_sculpt_radial;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::workflow::WorkflowAction;
use melyth_actions_core::uv::uv_action::{UvAction, UvSculptTool, UvSelectOperation};
use melyth_action_values::grease_pencil::annotation::AnnotationSpace;
use melyth_actions::annotation_action::{AnnotateMode, AnnotationAction};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::radial_control::RadialControl;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;
use melyth_actions::actions_paint::PaintAction;

pub const ONE_SHOT_CIRCLE_RADIUS_POINTS: f32 = 25.0;
const PRESSURE: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxSelectKind {
    Box,
    BoxPinned,
    CustomRegion,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasGesture {
    Pan { last: RegionPoint, zooms: bool },
    Select { start: RegionPoint, current: RegionPoint, moved: bool, kind: BoxSelectKind, operation: UvSelectOperation },
    Circle { radius_points: f32, operation: UvSelectOperation },
    Lasso { points: Vec<RegionPoint>, operation: UvSelectOperation },
    Cursor { start_uv: [f32; 2] },
    Pending { start: RegionPoint, tool: UvEditorTool, toggled: bool, picked_on_press: bool },
    Modal(UvModal),
    Sculpt { gesture: u64, brush: UvSculptTool, inverts: bool, radius_points: f32 },
    Paint { gesture: u64 },
    GrabClone { last: RegionPoint, gesture: u64 },
    Sample,
    SampleLine { start: RegionPoint, current: RegionPoint },
    Boxing { purpose: BoxPurpose, start: RegionPoint, current: RegionPoint },
    Annotate { mode: AnnotateMode, points: Vec<RegionPoint> },
    AnnotateLine { start: RegionPoint, current: RegionPoint },
    AnnotatePoly { points: Vec<RegionPoint>, preview: RegionPoint },
    NodeGizmo(NodeGizmoPointerDrag),
    Mask(MaskGesture),
    Radial(RadialControl),
    Ignored,
}

fn apply(action: UvAction) -> ImageEditorCommand {
    ImageEditorCommand::Apply(Box::new(Action::Uv(action)))
}

fn pixel_under(view: &ImageViewTransform, point: RegionPoint) -> Option<[u32; 2]> {
    let pixel = view.pixel_at(point);
    let inside =
        pixel[0] >= 0.0 && pixel[1] >= 0.0 && pixel[0] < view.image_width_pixels && pixel[1] < view.image_height_pixels;

    inside.then(|| [pixel[0].floor() as u32, pixel[1].floor() as u32])
}

fn inspected_render_pixel(context: &GestureContext<'_>, point: RegionPoint) -> Option<ImageEditorCommand> {
    if !context.snapshot.shows_render_result() {
        return None;
    }

    let [x, y] = pixel_under(&context.view, point)?;
    let row_from_top = context.view.image_height_pixels as u32 - 1 - y;

    Some(ImageEditorCommand::Apply(Box::new(Action::Workflow(WorkflowAction::InspectDarkPixel {
        pixel_xy: [x, row_from_top],
        part: None,
    }))))
}

fn uv_select_operation(context: &GestureContext<'_>, uses_tool_mode: bool) -> UvSelectOperation {
    if context.subtracts() {
        UvSelectOperation::Subtract
    } else if context.modifiers.shift {
        UvSelectOperation::Add
    } else if uses_tool_mode {
        context.settings.uv_tool_select_mode
    } else {
        UvSelectOperation::Set
    }
}

fn circle_select(
    context: &GestureContext<'_>,
    point: RegionPoint,
    radius_points: f32,
    operation: UvSelectOperation,
) -> ImageEditorCommand {
    let radius = radius_points / context.view.image_rect().width.max(1.0);

    apply(UvAction::SelectCircle { centre: context.view.uv_at(point), radius, mode: Some(operation) })
}

fn sculpt_dab(
    context: &GestureContext<'_>,
    point: RegionPoint,
    gesture: u64,
    brush: UvSculptTool,
    inverts: bool,
    radius_points: f32,
) -> ImageEditorCommand {
    let rect = context.view.image_rect();

    let radius = radius_points / rect.width.max(1.0);
    let aspect = rect.width / rect.height.max(1.0);

    apply(UvAction::Sculpt {
        tool: brush,
        location: context.view.uv_at(point),
        radius,
        aspect: Some(aspect),
        invert: Some(inverts),
        relax_method: None,
        laplacian: None,
        clip_to_bounds: Some(context.settings.locks_bounds),
        tile: None,
        live_unwrap: Some(context.settings.live_unwrap),
        gesture: Some(gesture),
    })
}

fn pick_commands(context: &GestureContext<'_>, point: RegionPoint) -> Vec<ImageEditorCommand> {
    let location = context.view.uv_at(point);
    let radius = context.pick_radius();
    let extend = context.modifiers.shift;
    let request = match (context.modifiers.option, context.subtracts()) {
        (true, true) => UvAction::SelectEdgeRing { location, radius: Some(radius), extend: Some(extend) },
        (true, false) => UvAction::SelectLoop { location, radius: Some(radius), extend: Some(extend) },
        (false, true) => UvAction::ShortestPathPick { location, radius: Some(radius) },
        _ => UvAction::Select {
            location,
            radius: Some(radius),
            extend: Some(extend),
            deselect: None,
            toggle: Some(extend),
        },
    };

    vec![apply(request)]
}

fn uv_box(context: &GestureContext<'_>, first: RegionPoint, second: RegionPoint) -> ([f32; 2], [f32; 2]) {
    let first = context.view.uv_at(first);
    let second = context.view.uv_at(second);

    ([first[0].min(second[0]), first[1].min(second[1])], [first[0].max(second[0]), first[1].max(second[1])])
}

fn press_uv(context: &mut GestureContext<'_>, point: RegionPoint) -> (Option<CanvasGesture>, Vec<ImageEditorCommand>) {
    let one_shot = context.settings.one_shot_select;
    let select =
        |kind, operation| CanvasGesture::Select { start: point, current: point, moved: false, kind, operation };

    match one_shot {
        OneShotSelect::Box => {
            return (Some(select(BoxSelectKind::Box, uv_select_operation(context, false))), Vec::new());
        }
        OneShotSelect::BoxPinned => {
            return (Some(select(BoxSelectKind::BoxPinned, UvSelectOperation::Set)), Vec::new());
        }
        OneShotSelect::CustomRegion => {
            return (Some(select(BoxSelectKind::CustomRegion, UvSelectOperation::Set)), Vec::new());
        }
        OneShotSelect::Circle => {
            let operation = if context.subtracts() { UvSelectOperation::Subtract } else { UvSelectOperation::Add };
            let commands = vec![circle_select(context, point, ONE_SHOT_CIRCLE_RADIUS_POINTS, operation)];

            return (Some(CanvasGesture::Circle { radius_points: ONE_SHOT_CIRCLE_RADIUS_POINTS, operation }), commands);
        }
        OneShotSelect::Lasso(operation) => {
            return (Some(CanvasGesture::Lasso { points: vec![point], operation }), Vec::new());
        }
        OneShotSelect::None => {}
    }

    let tool = context.settings.uv_tool;
    if tool == UvEditorTool::Cursor {
        let uv = context.view.uv_at(point);

        context.settings.uv_cursor = uv;

        return (Some(CanvasGesture::Cursor { start_uv: uv }), Vec::new());
    }
    if let Some(sculpt_brush) = tool.sculpt_brush() {
        let gesture = context.next_gesture();
        let brush = if context.modifiers.shift { UvSculptTool::Relax } else { sculpt_brush };
        let inverts = context.modifiers.control || context.modifiers.command;
        let radius_points = (0.5 * context.snapshot.uv_sculpt.size_pixels) as f32;
        let mut commands = begin_gesture(gesture, context.area_key);

        commands.push(sculpt_dab(context, point, gesture, brush, inverts, radius_points));

        return (Some(CanvasGesture::Sculpt { gesture, brush, inverts, radius_points }), commands);
    }
    if tool == UvEditorTool::Tweak {
        let location = context.view.uv_at(point);
        let radius = context.pick_radius();
        if context.modifiers.shift {
            let command = apply(UvAction::Select {
                location,
                radius: Some(radius),
                extend: Some(true),
                deselect: None,
                toggle: Some(true),
            });

            return (
                Some(CanvasGesture::Pending { start: point, tool, toggled: true, picked_on_press: true }),
                vec![command],
            );
        }

        let already_selected = matches!(nearest_corner(context.snapshot, location, radius, None), Some((_, true)));
        let commands = if already_selected {
            Vec::new()
        } else {
            vec![apply(UvAction::Select {
                location,
                radius: Some(radius),
                extend: Some(false),
                deselect: None,
                toggle: Some(false),
            })]
        };

        return (
            Some(CanvasGesture::Pending { start: point, tool, toggled: false, picked_on_press: !already_selected }),
            commands,
        );
    }
    if tool.modal_kind().is_some() {
        return (
            Some(CanvasGesture::Pending { start: point, tool, toggled: false, picked_on_press: false }),
            Vec::new(),
        );
    }

    match tool {
        UvEditorTool::SelectCircle => {
            let initial_operation = uv_select_operation(context, true);
            let stroke_operation =
                if initial_operation == UvSelectOperation::Set { UvSelectOperation::Add } else { initial_operation };
            let radius_points = context.settings.uv_circle_radius_pixels as f32;
            let commands = vec![circle_select(context, point, radius_points, initial_operation)];

            (Some(CanvasGesture::Circle { radius_points, operation: stroke_operation }), commands)
        }
        UvEditorTool::SelectLasso => {
            let operation = uv_select_operation(context, true);
            (Some(CanvasGesture::Lasso { points: vec![point], operation }), Vec::new())
        }
        _ => (Some(select(BoxSelectKind::Box, uv_select_operation(context, true))), Vec::new()),
    }
}

fn annotate_mode_of_title(title: &str) -> Option<AnnotateMode> {
    match title {
        "Annotate" => Some(AnnotateMode::Draw),
        "Annotate Line" => Some(AnnotateMode::DrawStraight),
        "Annotate Polygon" => Some(AnnotateMode::DrawPoly),
        "Annotate Eraser" => Some(AnnotateMode::Eraser),
        _ => None,
    }
}

fn active_annotate_mode(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> Option<AnnotateMode> {
    if snapshot.shows_uv_editing() {
        return settings.uv_tool.annotate_mode();
    }
    if snapshot.is_uv_editor {
        return None;
    }

    match settings.mode(snapshot.in_texture_paint) {
        ImageEditorMode::Mask => settings.mask_tool.annotate_mode(),
        ImageEditorMode::View => settings.view_tool.annotate_mode(),
        ImageEditorMode::Paint => snapshot.active_paint_tool.as_deref().and_then(annotate_mode_of_title),
    }
}

fn annotate_command(context: &GestureContext<'_>, mode: AnnotateMode, points: &[RegionPoint]) -> ImageEditorCommand {
    let uv_points: Vec<[f32; 3]> = points
        .iter()
        .map(|point| {
            let uv = context.view.uv_at(*point);
            [uv[0], uv[1], 0.0]
        })
        .collect();
    let eraser_radius_metres = (mode == AnnotateMode::Eraser).then(|| context.pick_radius());

    ImageEditorCommand::Apply(Box::new(Action::Annotation(AnnotationAction::Annotate {
        owner: None,
        owner_id: None,
        mode: Some(mode),
        points: Some(uv_points),
        space: Some(AnnotationSpace::Image),
        use_stabilizer: None,
        stabilizer_radius: None,
        stabilizer_factor: None,
        arrowstyle_start: None,
        arrowstyle_end: None,
        eraser_radius_metres,
    })))
}

fn press_annotate(
    context: &GestureContext<'_>,
    point: RegionPoint,
    mode: AnnotateMode,
) -> (Option<CanvasGesture>, Vec<ImageEditorCommand>) {
    let effective = if context.subtracts() { AnnotateMode::Eraser } else { mode };
    let gesture = match effective {
        AnnotateMode::Draw | AnnotateMode::Eraser => CanvasGesture::Annotate { mode: effective, points: vec![point] },
        AnnotateMode::DrawStraight => CanvasGesture::AnnotateLine { start: point, current: point },
        AnnotateMode::DrawPoly => CanvasGesture::AnnotatePoly { points: vec![point], preview: point },
    };

    (Some(gesture), Vec::new())
}

pub fn finish_annotate_poly(context: &GestureContext<'_>, points: Vec<RegionPoint>) -> Vec<ImageEditorCommand> {
    if points.len() < 2 {
        return Vec::new();
    }

    vec![annotate_command(context, AnnotateMode::DrawPoly, &points)]
}

pub fn press_canvas(
    context: &mut GestureContext<'_>,
    point: RegionPoint,
) -> (Option<CanvasGesture>, Vec<ImageEditorCommand>) {
    let snapshot = context.snapshot;

    if let Some(gizmo) = snapshot.node_gizmo.as_ref().filter(|_| context.shows_node_gizmo)
        && let Some(shown) = find_handle_at(gizmo, pixel_of_point(&context.view, gizmo, point))
    {
        let gesture = context.next_gesture();
        let drag = NodeGizmoPointerDrag {
            node: gizmo.node,
            handle: shown.handle,
            start_pixels: pixel_of_point(&context.view, gizmo, point),
            gesture,
        };

        return (Some(CanvasGesture::NodeGizmo(drag)), begin_gesture(gesture, context.area_key));
    }
    if let Some(purpose) = context.settings.boxing {
        return (Some(CanvasGesture::Boxing { purpose, start: point, current: point }), Vec::new());
    }
    if context.settings.draws_sample_line && snapshot.picture.is_some() {
        return (Some(CanvasGesture::SampleLine { start: point, current: point }), Vec::new());
    }
    if (!snapshot.shows_uv_editing() || context.settings.one_shot_select == OneShotSelect::None)
        && let Some(mode) = active_annotate_mode(snapshot, context.settings)
    {
        return press_annotate(context, point, mode);
    }
    if snapshot.shows_uv_editing() {
        return press_uv(context, point);
    }
    if snapshot.is_uv_editor {
        return (None, Vec::new());
    }
    if context.settings.mode(snapshot.in_texture_paint) == ImageEditorMode::Mask {
        let (gesture, commands) = press_mask(context, point);

        return (gesture.map(CanvasGesture::Mask), commands);
    }

    let Some(picture) = snapshot.picture.as_ref() else { return (None, Vec::new()) };
    if context.settings.mode(snapshot.in_texture_paint) == ImageEditorMode::Paint {
        let gesture = context.next_gesture();
        let command = ImageEditorCommand::PaintBegin {
            frame: context.view.paint_frame(picture.image),
            point_pixels: context.view.region_pixel_of(point),
            pressure: PRESSURE,
            inverted: context.modifiers.control,
            gesture,
        };

        return (Some(CanvasGesture::Paint { gesture }), vec![command]);
    }

    context.settings.sample_pixel = pixel_under(&context.view, point);

    (Some(CanvasGesture::Sample), Vec::new())
}

fn start_tool_modal(
    context: &mut GestureContext<'_>,
    start: RegionPoint,
    tool: UvEditorTool,
    picked_on_press: bool,
) -> (CanvasGesture, Vec<ImageEditorCommand>) {
    let Some(kind) = tool.modal_kind() else { return (CanvasGesture::Ignored, Vec::new()) };

    let mut commands = Vec::new();

    if tool == UvEditorTool::Tweak {
        let Some((_, selected)) =
            nearest_corner(context.snapshot, context.view.uv_at(start), context.pick_radius(), None)
        else {
            return (CanvasGesture::Ignored, Vec::new());
        };
        if !selected && !picked_on_press {
            let location = context.view.uv_at(start);

            commands.push(apply(UvAction::Select {
                location,
                radius: Some(context.pick_radius()),
                extend: Some(false),
                deselect: None,
                toggle: Some(false),
            }));
        }
    }

    let gesture = context.next_gesture();

    commands.extend(begin_gesture(gesture, context.area_key));
    if tool == UvEditorTool::RipRegion {
        commands.push(apply(UvAction::Rip { location: context.view.uv_at(start), gesture: Some(gesture) }));
    }

    (
        CanvasGesture::Modal(UvModal::new(kind, gesture, start, context.snapshot, context.settings, &context.view)),
        commands,
    )
}

pub fn press_grab_clone(
    context: &mut GestureContext<'_>,
    point: RegionPoint,
) -> Option<(CanvasGesture, Vec<ImageEditorCommand>)> {
    let snapshot = context.snapshot;

    if snapshot.is_uv_editor
        || !snapshot.clones_from_image
        || snapshot.picture.is_none()
        || context.settings.mode(snapshot.in_texture_paint) != ImageEditorMode::Paint
    {
        return None;
    }

    let gesture = context.next_gesture();

    Some((CanvasGesture::GrabClone { last: point, gesture }, begin_gesture(gesture, context.area_key)))
}

fn clone_step(context: &GestureContext<'_>, from: RegionPoint, to: RegionPoint, gesture: u64) -> ImageEditorCommand {
    let first = context.view.uv_at(from);
    let second = context.view.uv_at(to);

    let delta = [second[0] - first[0], second[1] - first[1]];

    ImageEditorCommand::Apply(Box::new(Action::Paint(PaintAction::GrabClone { delta, gesture: Some(gesture) })))
}

pub fn move_canvas(
    context: &mut GestureContext<'_>,
    gesture: &mut CanvasGesture,
    point: RegionPoint,
) -> Vec<ImageEditorCommand> {
    match gesture {
        CanvasGesture::GrabClone { last, gesture } => {
            let step = clone_step(context, *last, point, *gesture);

            *last = point;

            vec![step]
        }
        CanvasGesture::Select { start, current, moved, .. } => {
            *current = point;
            *moved = *moved || (point.x - start.x).hypot(point.y - start.y) > BOX_THRESHOLD_POINTS;

            Vec::new()
        }
        CanvasGesture::Circle { radius_points, operation } => {
            vec![circle_select(context, point, *radius_points, *operation)]
        }
        CanvasGesture::Lasso { points, .. } => {
            points.push(point);
            Vec::new()
        }
        CanvasGesture::Cursor { .. } => {
            context.settings.uv_cursor = context.view.uv_at(point);
            Vec::new()
        }
        CanvasGesture::Pending { start, tool, picked_on_press, .. } => {
            if (point.x - start.x).hypot(point.y - start.y) <= BOX_THRESHOLD_POINTS {
                return Vec::new();
            }

            let (started, mut commands) = start_tool_modal(context, *start, *tool, *picked_on_press);

            *gesture = started;
            if let CanvasGesture::Modal(modal) = gesture {
                commands.extend(modal.step_to(
                    point,
                    context.modifiers,
                    context.snapshot,
                    context.settings,
                    &context.view,
                ));
            }

            commands
        }
        CanvasGesture::Modal(modal) => modal
            .step_to(point, context.modifiers, context.snapshot, context.settings, &context.view)
            .into_iter()
            .collect(),
        CanvasGesture::Sculpt { gesture, brush, inverts, radius_points } => {
            vec![sculpt_dab(context, point, *gesture, *brush, *inverts, *radius_points)]
        }
        CanvasGesture::Paint { gesture } => {
            vec![ImageEditorCommand::PaintMove {
                point_pixels: context.view.region_pixel_of(point),
                pressure: PRESSURE,
                gesture: *gesture,
            }]
        }
        CanvasGesture::Sample => {
            context.settings.sample_pixel = pixel_under(&context.view, point);
            Vec::new()
        }
        CanvasGesture::SampleLine { current, .. } | CanvasGesture::Boxing { current, .. } => {
            *current = point;
            Vec::new()
        }
        CanvasGesture::Annotate { points, .. } => {
            points.push(point);
            Vec::new()
        }
        CanvasGesture::AnnotateLine { current, .. } => {
            *current = point;
            Vec::new()
        }
        CanvasGesture::AnnotatePoly { preview, .. } => {
            *preview = point;
            Vec::new()
        }
        CanvasGesture::NodeGizmo(drag) => match context.snapshot.node_gizmo.as_ref() {
            Some(gizmo) => {
                vec![drag_request(drag, pixel_of_point(&context.view, gizmo, point), context.modifiers.shift)]
            }
            None => Vec::new(),
        },
        CanvasGesture::Mask(mask) => move_mask(context, mask, point),
        CanvasGesture::Radial(radial) => {
            follow_sculpt_radial(radial, point, context.modifiers);

            Vec::new()
        }
        CanvasGesture::Pan { .. } | CanvasGesture::Ignored => Vec::new(),
    }
}

fn release_select(
    context: &mut GestureContext<'_>,
    start: RegionPoint,
    point: RegionPoint,
    moved: bool,
    kind: BoxSelectKind,
    operation: UvSelectOperation,
) -> Vec<ImageEditorCommand> {
    if !moved {
        return pick_commands(context, point);
    }

    let (low, high) = uv_box(context, start, point);

    match kind {
        BoxSelectKind::CustomRegion => vec![
            ImageEditorCommand::SetToolSetting {
                field: ImageToolField::UvCustomRegion,
                setting: RequestArgument::Numbers(vec![
                    f64::from(low[0]),
                    f64::from(low[1]),
                    f64::from(high[0]),
                    f64::from(high[1]),
                ]),
            },
            ImageEditorCommand::SetToolSetting {
                field: ImageToolField::UvUseCustomRegion,
                setting: RequestArgument::Flag(true),
            },
        ],
        BoxSelectKind::BoxPinned => {
            vec![
                apply(UvAction::SelectBox { low, high, mode: Some(UvSelectOperation::Set) }),
                apply(UvAction::SelectPinned),
            ]
        }
        BoxSelectKind::Box => vec![apply(UvAction::SelectBox { low, high, mode: Some(operation) })],
    }
}

fn release_boxing(
    context: &mut GestureContext<'_>,
    purpose: BoxPurpose,
    start: RegionPoint,
    point: RegionPoint,
) -> Vec<ImageEditorCommand> {
    context.settings.boxing = None;

    match purpose {
        BoxPurpose::Zoom => {
            zoom_to_box(context.settings, &context.view, start, point);
            Vec::new()
        }
        BoxPurpose::RenderRegion => {
            let size = [context.view.image_width_pixels.max(1.0), context.view.image_height_pixels.max(1.0)];
            let fraction = |point: RegionPoint| {
                let pixel = context.view.pixel_at(point);
                [(pixel[0] / size[0]) as f32, (pixel[1] / size[1]) as f32]
            };
            let (first, second) = (fraction(start), fraction(point));

            let min = [first[0].min(second[0]), first[1].min(second[1])];
            let max = [first[0].max(second[0]), first[1].max(second[1])];

            vec![ImageEditorCommand::Apply(Box::new(Action::Interface(InterfaceAction::SetImageRenderRegion {
                min,
                max,
            })))]
        }
    }
}

pub fn release_canvas(
    context: &mut GestureContext<'_>,
    gesture: CanvasGesture,
    point: RegionPoint,
) -> Vec<ImageEditorCommand> {
    let one_shot = context.settings.one_shot_select;

    context.settings.one_shot_select = OneShotSelect::None;

    match gesture {
        CanvasGesture::Select { start, moved, kind, operation, .. } => {
            context.settings.one_shot_select = one_shot;

            let commands = release_select(context, start, point, moved, kind, operation);

            context.settings.one_shot_select = OneShotSelect::None;

            commands
        }
        CanvasGesture::Lasso { points, operation } if points.len() > 2 => {
            let uv_points = points.iter().map(|point| context.view.uv_at(*point)).collect();

            vec![apply(UvAction::SelectLasso { points: uv_points, mode: Some(operation) })]
        }
        CanvasGesture::Pending { toggled, .. } => {
            if toggled {
                Vec::new()
            } else {
                pick_commands(context, point)
            }
        }
        CanvasGesture::Modal(modal) => vec![end_gesture(modal.gesture, false)],
        CanvasGesture::Sculpt { gesture, .. } => vec![end_gesture(gesture, false)],
        CanvasGesture::Paint { gesture } => {
            vec![ImageEditorCommand::PaintEnd { point_pixels: context.view.region_pixel_of(point), gesture }]
        }
        CanvasGesture::GrabClone { last, gesture } => {
            vec![clone_step(context, last, point, gesture), end_gesture(gesture, false)]
        }
        CanvasGesture::Sample => {
            context.settings.sample_pixel = None;

            inspected_render_pixel(context, point).into_iter().collect()
        }
        CanvasGesture::SampleLine { start, .. } => {
            let first = context.view.pixel_at(start);
            let second = context.view.pixel_at(point);

            context.settings.sample_line =
                Some([[first[0] as f32, first[1] as f32], [second[0] as f32, second[1] as f32]]);
            context.settings.draws_sample_line = false;

            Vec::new()
        }
        CanvasGesture::Boxing { purpose, start, .. } => release_boxing(context, purpose, start, point),
        CanvasGesture::Annotate { mode, mut points } => {
            if mode == AnnotateMode::Draw && points.len() == 1 {
                points.push(point);
            }

            vec![annotate_command(context, mode, &points)]
        }
        CanvasGesture::AnnotateLine { start, .. } => {
            vec![annotate_command(context, AnnotateMode::DrawStraight, &[start, point])]
        }
        CanvasGesture::NodeGizmo(drag) => vec![end_gesture(drag.gesture, false)],
        CanvasGesture::Mask(mask) => release_mask(context, mask, point),
        CanvasGesture::AnnotatePoly { .. }
        | CanvasGesture::Lasso { .. }
        | CanvasGesture::Circle { .. }
        | CanvasGesture::Cursor { .. }
        | CanvasGesture::Pan { .. }
        | CanvasGesture::Radial(_)
        | CanvasGesture::Ignored => Vec::new(),
    }
}

pub fn repeat_held_dab(
    context: &GestureContext<'_>,
    gesture: &CanvasGesture,
    point: RegionPoint,
) -> Vec<ImageEditorCommand> {
    match gesture {
        CanvasGesture::Sculpt { gesture, brush, inverts, radius_points } if *brush != UvSculptTool::Grab => {
            vec![sculpt_dab(context, point, *gesture, *brush, *inverts, *radius_points)]
        }
        _ => Vec::new(),
    }
}

pub fn repeats_while_held(gesture: Option<&CanvasGesture>) -> bool {
    matches!(gesture, Some(CanvasGesture::Sculpt { brush, .. }) if *brush != UvSculptTool::Grab)
}

pub fn cancel_canvas(settings: &mut ImageAreaSettings, gesture: CanvasGesture) -> Vec<ImageEditorCommand> {
    match gesture {
        CanvasGesture::Cursor { start_uv } => {
            settings.uv_cursor = start_uv;
            Vec::new()
        }
        CanvasGesture::Sample => {
            settings.sample_pixel = None;
            Vec::new()
        }
        CanvasGesture::Modal(modal) => vec![end_gesture(modal.gesture, true)],
        CanvasGesture::Sculpt { gesture, .. } => vec![end_gesture(gesture, true)],
        CanvasGesture::NodeGizmo(drag) => vec![end_gesture(drag.gesture, true)],
        CanvasGesture::GrabClone { gesture, .. } => vec![end_gesture(gesture, true)],
        CanvasGesture::Mask(mask) => cancel_mask(mask),
        _ => Vec::new(),
    }
}
