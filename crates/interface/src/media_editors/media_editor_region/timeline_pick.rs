use melyth_action_values::video_editing::strip_select_kinds::StripSelectOperation;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_sequencer::sequencer_select_action::SequencerSelectAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionReply};
use crate::media_editors::media_geometry::CHANNEL_HEIGHT_POINTS;
use crate::media_editors::strip_handles::PRESSED_HANDLE_POINTS;

use super::canvas_modal::send_action;
use super::clip_pick::{
    LASSO_STEP_POINTS, RADIUS_STEP_POINTS, SMALLEST_RADIUS_POINTS, STARTING_RADIUS_POINTS, box_outline, circle_outline,
};
use super::strip_operators::names_other_side;
use super::{DRAG_THRESHOLD_POINTS, MediaEditorRegion, PointerGesture, run_operator};

const SMALLEST_LASSO_POINTS: usize = 3;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum PickShape {
    Box,
    Circle { radius_points: f32 },
    Lasso { points: Vec<RegionPoint> },
    Blade,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct TimelinePick {
    shape: PickShape,
    mode: StripSelectOperation,
    includes_handles: bool,
    ignores_connections: bool,
    removes_gaps: bool,
    start: Option<RegionPoint>,
    reached: RegionPoint,
    dragging: bool,
    waited: bool,
    click: Option<PressedOperation>,
}

fn held_mode(modifiers: KeyModifiers) -> StripSelectOperation {
    if names_other_side(modifiers) {
        StripSelectOperation::Subtract
    } else if modifiers.shift {
        StripSelectOperation::Add
    } else {
        StripSelectOperation::Set
    }
}

impl TimelinePick {
    pub(super) fn circle_shape() -> PickShape {
        PickShape::Circle { radius_points: STARTING_RADIUS_POINTS }
    }

    pub(super) fn waiting(shape: PickShape, pointer: RegionPoint, includes_handles: bool) -> Self {
        Self {
            shape,
            mode: StripSelectOperation::Set,
            includes_handles,
            ignores_connections: false,
            removes_gaps: true,
            start: None,
            reached: pointer,
            dragging: false,
            waited: true,
            click: None,
        }
    }

    fn hold(&mut self, point: RegionPoint, modifiers: KeyModifiers) {
        self.mode = held_mode(modifiers);
        self.ignores_connections = modifiers.option;
        self.removes_gaps = !modifiers.shift;
        self.start = Some(point);
        self.reached = point;

        if let PickShape::Lasso { points } = &mut self.shape {
            *points = vec![point];
        }
    }

    fn paints(&self) -> bool {
        self.start.is_some() && matches!(self.shape, PickShape::Circle { .. })
    }
}

impl MediaEditorRegion {
    pub(super) fn holds_timeline_pick(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::TimelinePick(_)))
    }

    fn take_timeline_pick(&mut self) -> Option<TimelinePick> {
        match self.gesture.take() {
            Some(PointerGesture::TimelinePick(pick)) => Some(pick),
            other => {
                self.gesture = other;

                None
            }
        }
    }

    fn keep_timeline_pick(&mut self, pick: TimelinePick, reply: &mut RegionReply) {
        self.gesture = Some(PointerGesture::TimelinePick(pick));
        self.forget_layout();
        reply.redraw = true;
    }

    fn pick_action(&self, pick: &TimelinePick) -> Option<Action> {
        let points_per_frame = self.points_per_frame().max(f32::EPSILON);
        let ignore_connections = Some(pick.ignores_connections);
        let start = self.timeline_place(pick.start?);
        let reached = self.timeline_place(pick.reached);
        let [xmin, ymin] = [start[0].min(reached[0]), start[1].min(reached[1])];
        let [xmax, ymax] = [start[0].max(reached[0]), start[1].max(reached[1])];

        Some(match &pick.shape {
            PickShape::Box => Action::SequencerSelect(SequencerSelectAction::SelectBox {
                xmin,
                xmax,
                ymin,
                ymax,
                mode: Some(pick.mode),
                include_handles: Some(pick.includes_handles),
                handle_size: Some(PRESSED_HANDLE_POINTS / points_per_frame),
                ignore_connections,
            }),
            PickShape::Blade => Action::Sequencer(SequencerAction::BoxBlade {
                xmin,
                xmax,
                ymin,
                ymax,
                kind: None,
                remove_gaps: Some(pick.removes_gaps),
                ignore_selection: Some(true),
                ignore_connections,
            }),
            PickShape::Circle { radius_points } => Action::SequencerSelect(SequencerSelectAction::SelectCircle {
                x: reached[0],
                y: reached[1],
                radius: Some([radius_points / points_per_frame, radius_points / CHANNEL_HEIGHT_POINTS]),
                mode: Some(pick.mode),
                ignore_connections,
            }),
            PickShape::Lasso { points } if points.len() < SMALLEST_LASSO_POINTS => return None,
            PickShape::Lasso { points } => Action::SequencerSelect(SequencerSelectAction::SelectLasso {
                path: points.iter().map(|point| self.timeline_place(*point)).collect(),
                mode: Some(pick.mode),
            }),
        })
    }

    fn begin_painting(&self, pick: &mut TimelinePick, reply: &mut RegionReply) {
        if !pick.paints() {
            return;
        }

        send_action(reply, Action::Interface(InterfaceAction::BeginUndoGroup));

        if let Some(action) = self.pick_action(pick) {
            send_action(reply, action);
        }
        if pick.mode == StripSelectOperation::Set {
            pick.mode = StripSelectOperation::Add;
        }
    }

    pub(super) fn open_pressed_pick(
        &mut self,
        shape: PickShape,
        (point, modifiers): (RegionPoint, KeyModifiers),
        click: Option<PressedOperation>,
        reply: &mut RegionReply,
    ) {
        let mut pick = TimelinePick { waited: false, click, ..TimelinePick::waiting(shape, point, false) };

        pick.hold(point, modifiers);
        self.begin_painting(&mut pick, reply);
        self.keep_timeline_pick(pick, reply);
    }

    pub(super) fn pressed_timeline_pick(
        &mut self,
        (point, button): (RegionPoint, LogicalPointerButton),
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(mut pick) = self.take_timeline_pick() else { return false };

        match button {
            LogicalPointerButton::Secondary => self.leave_timeline_pick(&pick, reply),
            LogicalPointerButton::Primary if pick.start.is_none() => {
                pick.hold(point, modifiers);
                self.begin_painting(&mut pick, reply);
                self.keep_timeline_pick(pick, reply);
            }
            _ => self.gesture = Some(PointerGesture::TimelinePick(pick)),
        }

        true
    }

    fn leave_timeline_pick(&mut self, pick: &TimelinePick, reply: &mut RegionReply) {
        if pick.paints() {
            send_action(reply, Action::Interface(InterfaceAction::EndUndoGroup));
        }

        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn moved_timeline_pick(&mut self, point: RegionPoint, reply: &mut RegionReply) -> bool {
        let Some(mut pick) = self.take_timeline_pick() else { return false };

        pick.reached = point;
        pick.dragging |=
            pick.start.is_some_and(|start| (point.x - start.x).hypot(point.y - start.y) >= DRAG_THRESHOLD_POINTS);

        if pick.start.is_some()
            && let PickShape::Lasso { points } = &mut pick.shape
            && points.last().is_none_or(|last| (last.x - point.x).hypot(last.y - point.y) >= LASSO_STEP_POINTS)
        {
            points.push(point);
        }
        if pick.paints()
            && let Some(action) = self.pick_action(&pick)
        {
            send_action(reply, action);
        }

        self.keep_timeline_pick(pick, reply);

        true
    }

    pub(super) fn release_timeline_pick(&mut self, mut pick: TimelinePick, reply: &mut RegionReply) {
        if pick.start.is_none() {
            self.gesture = Some(PointerGesture::TimelinePick(pick));

            return;
        }
        if pick.paints() {
            self.leave_timeline_pick(&pick, reply);

            if pick.waited {
                pick.start = None;
                self.keep_timeline_pick(pick, reply);
            }

            return;
        }

        if pick.dragging || pick.waited {
            if let Some(action) = self.pick_action(&pick) {
                send_action(reply, action);
            }
        } else if let Some(click) = pick.click.take() {
            run_operator(reply, click);
        }

        self.leave_timeline_pick(&pick, reply);
    }

    pub(super) fn pressed_timeline_pick_key(&mut self, key: &str, reply: &mut RegionReply) -> bool {
        let Some(pick) = self.take_timeline_pick() else { return false };

        match key.to_ascii_lowercase().as_str() {
            "escape" | "return" | "enter" | "kp_enter" => self.leave_timeline_pick(&pick, reply),
            _ => self.gesture = Some(PointerGesture::TimelinePick(pick)),
        }

        true
    }

    pub(super) fn scroll_timeline_pick(&mut self, scrolled_points: f32, reply: &mut RegionReply) {
        let Some(PointerGesture::TimelinePick(pick)) = &mut self.gesture else { return };
        let PickShape::Circle { radius_points } = &mut pick.shape else { return };
        let step = if scrolled_points > 0.0 { RADIUS_STEP_POINTS } else { -RADIUS_STEP_POINTS };

        *radius_points = (*radius_points + step).max(SMALLEST_RADIUS_POINTS);
        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn timeline_pick_outline(&self) -> Vec<RegionPoint> {
        let Some(PointerGesture::TimelinePick(pick)) = &self.gesture else { return Vec::new() };

        match (&pick.shape, pick.start) {
            (PickShape::Box | PickShape::Blade, Some(start)) if pick.dragging || pick.waited => {
                box_outline(start, pick.reached)
            }
            (PickShape::Circle { radius_points }, _) => circle_outline(pick.reached, *radius_points),
            (PickShape::Lasso { points }, _) => points.clone(),
            _ => Vec::new(),
        }
    }

    pub(super) fn waiting_timeline_corner(&self) -> Option<RegionPoint> {
        match &self.gesture {
            Some(PointerGesture::TimelinePick(TimelinePick {
                shape: PickShape::Box | PickShape::Blade,
                start: None,
                reached,
                ..
            })) => Some(*reached),
            _ => None,
        }
    }
}
