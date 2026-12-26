use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_clip::clip_action_choices::ClipSelectMode;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::mask::mask_action::MaskAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionReply};
use crate::media_editors::clip_canvas_snapshot::ClipEditorView;
use crate::media_editors::media_colours::PREVIEW_CURSOR_WHITE;
use crate::media_editors::media_painter::MediaPainter;

use super::canvas_modal::send_action;
use super::mask_canvas_presses::mask_mode_of;
use super::{MediaEditorRegion, PointerGesture};

pub(super) const STARTING_RADIUS_POINTS: f32 = 25.0;
pub(super) const SMALLEST_RADIUS_POINTS: f32 = 2.0;
pub(super) const RADIUS_STEP_POINTS: f32 = 3.0;
const CIRCLE_SEGMENTS: usize = 32;
pub(super) const LASSO_STEP_POINTS: f32 = 2.0;
const OUTLINE_WIDTH_POINTS: f32 = 1.0;

#[derive(Clone, Debug, PartialEq)]
pub(super) enum ClipPick {
    Box { start: Option<RegionPoint>, corner: RegionPoint, mode: ClipSelectMode },
    Circle { centre: RegionPoint, radius_points: f32, mode: ClipSelectMode, painting: Option<ClipSelectMode> },
    Lasso { points: Vec<RegionPoint>, mode: ClipSelectMode, waiting: bool },
    PlaceMarker,
    Frame { sent: Option<i32> },
}

pub(super) fn box_outline(start: RegionPoint, corner: RegionPoint) -> Vec<RegionPoint> {
    vec![start, RegionPoint { x: corner.x, y: start.y }, corner, RegionPoint { x: start.x, y: corner.y }]
}

pub(super) fn circle_outline(centre: RegionPoint, radius_points: f32) -> Vec<RegionPoint> {
    (0..CIRCLE_SEGMENTS)
        .map(|segment| {
            let angle = std::f32::consts::TAU * segment as f32 / CIRCLE_SEGMENTS as f32;

            RegionPoint { x: centre.x + radius_points * angle.cos(), y: centre.y + radius_points * angle.sin() }
        })
        .collect()
}

fn held_mode(modifiers: KeyModifiers, standard: ClipSelectMode) -> ClipSelectMode {
    if modifiers.control || modifiers.command {
        ClipSelectMode::Sub
    } else if modifiers.shift {
        ClipSelectMode::Add
    } else {
        standard
    }
}

impl MediaEditorRegion {
    pub(super) fn holds_clip_pick(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::ClipPick(_)))
    }

    pub(super) fn open_clip_pick(&mut self, pick: ClipPick) {
        self.gesture = Some(PointerGesture::ClipPick(pick));
        self.forget_layout();
    }

    pub(super) fn waiting_box(&self) -> ClipPick {
        ClipPick::Box { start: None, corner: self.last_pointer.unwrap_or_default(), mode: ClipSelectMode::Set }
    }

    pub(super) fn waiting_circle(&self) -> ClipPick {
        ClipPick::Circle {
            centre: self.last_pointer.unwrap_or_default(),
            radius_points: STARTING_RADIUS_POINTS,
            mode: ClipSelectMode::Set,
            painting: None,
        }
    }

    pub(super) fn lasso_from_press(&self, mode: ClipSelectMode) -> ClipPick {
        match self.canvas_press {
            Some(press) => ClipPick::Lasso { points: vec![press.point], mode, waiting: false },
            None => ClipPick::Lasso { points: Vec::new(), mode, waiting: true },
        }
    }

    fn take_clip_pick(&mut self) -> Option<ClipPick> {
        match self.gesture.take() {
            Some(PointerGesture::ClipPick(pick)) => Some(pick),
            other => {
                self.gesture = other;

                None
            }
        }
    }

    fn redraw_pick(&mut self, reply: &mut RegionReply) {
        self.forget_layout();
        reply.redraw = true;
    }

    fn circle_action(&self, centre: RegionPoint, radius_points: f32, mode: ClipSelectMode) -> Option<Action> {
        let radius = Some(radius_points / reference_scale_roots().ui_scale_factor);

        if let Some([x, y]) = self.mask_position_at(centre) {
            return Some(Action::Mask(MaskAction::SelectCircle {
                x: Some(x),
                y: Some(y),
                radius,
                mode: Some(mask_mode_of(mode)),
            }));
        }

        let [x, y] = self.frame_position_at(centre)?;

        Some(Action::Clip(ClipAction::SelectCircle {
            x: Some(x),
            y: Some(y),
            radius,
            mode: Some(mode),
            clip: None,
            frame: None,
        }))
    }

    fn box_action(&self, start: RegionPoint, corner: RegionPoint, mode: ClipSelectMode) -> Option<Action> {
        let in_graph = self.shown_clip()?.view == ClipEditorView::Graph;
        let masks = self.masked_clip().is_some();
        let place_of = |point: RegionPoint| match self.graph_frame() {
            Some(graph) => Some(graph.position_at(point)),
            None if masks => self.mask_position_at(point),
            None => self.frame_position_at(point),
        };
        let (first, second) = (place_of(start)?, place_of(corner)?);
        let along = |axis: usize| (Some(first[axis].min(second[axis])), Some(first[axis].max(second[axis])));
        let ((xmin, xmax), (ymin, ymax)) = (along(0), along(1));

        if masks {
            return Some(Action::Mask(MaskAction::SelectBox {
                xmin,
                xmax,
                ymin,
                ymax,
                mode: Some(mask_mode_of(mode)),
            }));
        }

        Some(Action::Clip(if in_graph {
            ClipAction::GraphSelectBox {
                xmin,
                xmax,
                ymin,
                ymax,
                extend: None,
                deselect: Some(mode == ClipSelectMode::Sub),
                clip: None,
            }
        } else {
            ClipAction::SelectBox { xmin, xmax, ymin, ymax, mode: Some(mode), clip: None, frame: None }
        }))
    }

    fn lasso_action(&self, points: &[RegionPoint], mode: ClipSelectMode) -> Option<Action> {
        if points.len() < 3 {
            return None;
        }

        if self.masked_clip().is_some() {
            let path = points.iter().filter_map(|point| self.mask_position_at(*point)).collect();

            return Some(Action::Mask(MaskAction::SelectLasso { path: Some(path), mode: Some(mask_mode_of(mode)) }));
        }

        let path = points.iter().filter_map(|point| self.frame_position_at(*point)).collect();

        Some(Action::Clip(ClipAction::SelectLasso { path: Some(path), mode: Some(mode), clip: None, frame: None }))
    }

    pub(super) fn pressed_clip_pick(
        &mut self,
        (point, button): (RegionPoint, LogicalPointerButton),
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(pick) = self.take_clip_pick() else { return false };

        self.redraw_pick(reply);

        if button == LogicalPointerButton::Secondary {
            if matches!(pick, ClipPick::Circle { painting: Some(_), .. }) {
                send_action(reply, Action::Interface(InterfaceAction::EndUndoGroup));
            }

            return true;
        }
        if button != LogicalPointerButton::Primary {
            self.gesture = Some(PointerGesture::ClipPick(pick));

            return true;
        }

        let held = match pick {
            ClipPick::Box { mode, .. } => {
                Some(ClipPick::Box { start: Some(point), corner: point, mode: held_mode(modifiers, mode) })
            }
            ClipPick::Lasso { mode, .. } => {
                Some(ClipPick::Lasso { points: vec![point], mode: held_mode(modifiers, mode), waiting: false })
            }
            ClipPick::Circle { radius_points, mode, .. } => {
                let first = held_mode(modifiers, mode);
                let painting = if first == ClipSelectMode::Sub { first } else { ClipSelectMode::Add };

                send_action(reply, Action::Interface(InterfaceAction::BeginUndoGroup));

                if let Some(action) = self.circle_action(point, radius_points, first) {
                    send_action(reply, action);
                }

                Some(ClipPick::Circle { centre: point, radius_points, mode, painting: Some(painting) })
            }
            ClipPick::PlaceMarker => {
                if let Some(location) = self.frame_position_at(point) {
                    let action = ClipAction::AddMarkerAtClick { location: Some(location), clip: None, frame: None };

                    send_action(reply, Action::Clip(action));
                }

                None
            }
            ClipPick::Frame { .. } => None,
        };

        self.gesture = held.map(PointerGesture::ClipPick);

        true
    }

    pub(super) fn moved_clip_pick(&mut self, point: RegionPoint, reply: &mut RegionReply) -> bool {
        let Some(mut pick) = self.take_clip_pick() else { return false };

        match &mut pick {
            ClipPick::Box { corner, .. } => *corner = point,
            ClipPick::Circle { centre, radius_points, painting, .. } => {
                *centre = point;

                if let Some(action) = painting.and_then(|mode| self.circle_action(point, *radius_points, mode)) {
                    send_action(reply, action);
                }
            }
            ClipPick::Lasso { points, waiting: false, .. } => {
                let moved_far =
                    points.last().is_none_or(|last| (last.x - point.x).hypot(last.y - point.y) >= LASSO_STEP_POINTS);

                if moved_far {
                    points.push(point);
                }
            }
            ClipPick::Frame { sent } => {
                let frame = self.frame_on_strip(point);

                if let Some(frame) = frame.filter(|frame| *sent != Some(*frame)) {
                    *sent = Some(frame);
                    send_action(reply, Action::Clip(ClipAction::ChangeFrame { frame: Some(frame) }));
                }
            }
            ClipPick::Lasso { .. } | ClipPick::PlaceMarker => {}
        }

        self.gesture = Some(PointerGesture::ClipPick(pick));
        self.redraw_pick(reply);

        true
    }

    pub(super) fn release_clip_pick(&mut self, pick: ClipPick, reply: &mut RegionReply) {
        let selected = match pick {
            ClipPick::Box { start: Some(start), corner, mode } => self.box_action(start, corner, mode),
            ClipPick::Lasso { points, mode, waiting: false } => self.lasso_action(&points, mode),
            ClipPick::Frame { .. } => None,
            ClipPick::Circle { centre, radius_points, painting: Some(_), .. } => {
                send_action(reply, Action::Interface(InterfaceAction::EndUndoGroup));
                self.gesture = Some(PointerGesture::ClipPick(ClipPick::Circle {
                    centre,
                    radius_points,
                    mode: ClipSelectMode::Add,
                    painting: None,
                }));

                None
            }
            waiting => {
                self.gesture = Some(PointerGesture::ClipPick(waiting));

                return;
            }
        };

        if let Some(action) = selected {
            send_action(reply, action);
        }

        self.redraw_pick(reply);
    }

    pub(super) fn pressed_pick_key(&mut self, key: &str, reply: &mut RegionReply) -> bool {
        let Some(pick) = self.take_clip_pick() else { return false };
        let ends = matches!(key.to_ascii_lowercase().as_str(), "escape" | "return" | "enter" | "kp_enter");

        if ends && matches!(pick, ClipPick::Circle { painting: Some(_), .. }) {
            send_action(reply, Action::Interface(InterfaceAction::EndUndoGroup));
        }
        if !ends {
            self.gesture = Some(PointerGesture::ClipPick(pick));
        }

        self.redraw_pick(reply);

        true
    }

    pub(super) fn scroll_clip_pick(&mut self, scrolled_points: f32, reply: &mut RegionReply) {
        if let Some(PointerGesture::ClipPick(ClipPick::Circle { radius_points, .. })) = &mut self.gesture {
            let step = if scrolled_points > 0.0 { RADIUS_STEP_POINTS } else { -RADIUS_STEP_POINTS };

            *radius_points = (*radius_points + step).max(SMALLEST_RADIUS_POINTS);
            self.redraw_pick(reply);
        }

        self.scroll_timeline_pick(scrolled_points, reply);
    }

    pub(super) fn shown_pick_outline(&self) -> Vec<RegionPoint> {
        let Some(PointerGesture::ClipPick(pick)) = &self.gesture else {
            return match self.marker_box_corners() {
                Some([start, corner]) => box_outline(start, corner),
                None => self.timeline_pick_outline(),
            };
        };

        match pick {
            ClipPick::Box { start: Some(start), corner, .. } => box_outline(*start, *corner),
            ClipPick::Circle { centre, radius_points, .. } => circle_outline(*centre, *radius_points),
            ClipPick::Lasso { points, .. } => points.clone(),
            ClipPick::Box { start: None, .. } | ClipPick::PlaceMarker | ClipPick::Frame { .. } => Vec::new(),
        }
    }

    pub(super) fn waiting_box_corner(&self) -> Option<RegionPoint> {
        match &self.gesture {
            Some(PointerGesture::ClipPick(ClipPick::Box { start: None, corner, .. })) => Some(*corner),
            _ => self.waiting_marker_corner().or_else(|| self.waiting_timeline_corner()),
        }
    }
}

pub(super) fn lay_out_clip_pick(
    painter: &mut MediaPainter<'_>,
    area: PointRect,
    (outline, waiting_corner): (&[RegionPoint], Option<RegionPoint>),
) {
    painter.push_clip(area);

    for (index, from) in outline.iter().enumerate().filter(|_| outline.len() > 1) {
        painter.push_line(*from, outline[(index + 1) % outline.len()], OUTLINE_WIDTH_POINTS, PREVIEW_CURSOR_WHITE);
    }

    if let Some(corner) = waiting_corner {
        painter.push_vertical_line(corner.x, area.y, area.max_y(), OUTLINE_WIDTH_POINTS, PREVIEW_CURSOR_WHITE);
        painter.push_horizontal_line(corner.y, area.x, area.max_x(), PREVIEW_CURSOR_WHITE);
    }

    painter.pop_clip();
}
