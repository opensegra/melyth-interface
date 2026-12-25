use glam::{Vec2, Vec3};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::part::transform_reference_axes::reference_vector;
use melyth_actions::ui_tools::UiToolsAction;
use melyth_interface::view_state::l16_tools_host_state::{L16ToolsHostState, PropDragGrab};
use melyth_interface::viewport_chrome::chrome_command::GesturePhase;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::view_projection::ViewProjection;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_panels_glue::apply_chrome_action;

#[derive(Clone, Copy, Debug)]
pub struct PropDragView {
    pub projection: ViewProjection,
    pub pixels_per_point: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct PropDragGesture {
    pub phase: GesturePhase,
    pub point: [f32; 2],
    pub held_shift: bool,
}

fn ground_point_at(
    melyth: &MelythEngine,
    view: &PropDragView,
    point: [f32; 2],
    height_metres: f32,
) -> Option<Vec3> {
    melyth.engine.ground_point_under(&view.projection, Vec2::from(point) * view.pixels_per_point, height_metres)
}

fn shown_drag_markers(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, view: &PropDragView) {
    let Some(grab) = state.prop_drag.as_ref() else {
        state.view.prop_drag_markers.clear();
        return;
    };

    let offset = Vec3::from(grab.now_world) - Vec3::from(grab.start_world);
    let carried: &[PartId] = if grab.bypass_carry { &[] } else { &grab.carried };
    let snapshot = melyth.engine.published_snapshot();
    let solved = &snapshot.evaluated_outputs.solved_facts;

    state.view.prop_drag_markers = std::iter::once(grab.subject)
        .chain(carried.iter().copied())
        .filter_map(|part| {
            let origin = solved.world_matrix(part)?.w_axis.truncate();
            let screen = view.projection.screen_point_of(origin + offset)?;

            Some((screen / view.pixels_per_point).to_array())
        })
        .collect();
}

fn began_prop_drag(melyth: &mut MelythEngine, view: &PropDragView, point: [f32; 2]) -> Option<PropDragGrab> {
    let subject = melyth.engine.project().selection().active?;
    let carried = melyth.engine.carried_parts(subject);
    let height_metres = melyth.engine.published_snapshot().evaluated_outputs.solved_facts.world_matrix(subject)?.w_axis.y;
    let start = ground_point_at(melyth, view, point, height_metres)?;

    Some(PropDragGrab {
        subject,
        height_metres,
        start_world: start.to_array(),
        now_world: start.to_array(),
        carried,
        bypass_carry: false,
    })
}

pub fn prop_drag_view_of(melyth: &MelythEngine, bound_view: Option<u32>) -> Option<PropDragView> {
    let shown = bound_view.and_then(|view| melyth.views.get(&view))?;

    Some(PropDragView { projection: shown.view_projection(), pixels_per_point: shown.pixels_per_point.max(1.0) })
}

pub fn dragged_prop(
    melyth: &mut MelythEngine,
    state: &mut L16ToolsHostState,
    view: &PropDragView,
    gesture: PropDragGesture,
) -> bool {
    if gesture.phase == GesturePhase::Begin {
        state.prop_drag = began_prop_drag(melyth, view, gesture.point);
        shown_drag_markers(melyth, state, view);

        return false;
    }

    let Some(mut grab) = state.prop_drag.take() else { return false };

    if let Some(now) = ground_point_at(melyth, view, gesture.point, grab.height_metres) {
        grab.now_world = now.to_array();
    }

    if gesture.phase == GesturePhase::Move {
        grab.bypass_carry = gesture.held_shift;
        state.prop_drag = Some(grab);
        shown_drag_markers(melyth, state, view);

        return false;
    }

    grab.bypass_carry |= gesture.held_shift;
    state.view.prop_drag_markers.clear();

    let offset = Vec3::from(grab.now_world) - Vec3::from(grab.start_world);

    if offset == Vec3::ZERO {
        return false;
    }

    apply_chrome_action(
        melyth,
        Action::UiTools(UiToolsAction::DragPropWithSupport {
            subject: grab.subject,
            delta: reference_vector(offset).to_array(),
            bypass_carry: Some(grab.bypass_carry),
        }),
    )
}

pub fn drag_prop(melyth: &mut MelythEngine, state: &mut L16ToolsHostState, gesture: PropDragGesture) -> bool {
    let Some(view) = prop_drag_view_of(melyth, state.bound_view) else {
        state.prop_drag = None;
        state.view.prop_drag_markers.clear();

        return false;
    };

    dragged_prop(melyth, state, &view, gesture)
}
