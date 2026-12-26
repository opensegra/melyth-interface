use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_clip::clip_action_choices::ClipSelectMode;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::region_event::LogicalPointerButton;
use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView, ClipMarkerDisplayShown};
use crate::media_editors::clip_dopesheet_layout::dopesheet_rows_of;
use crate::media_editors::clip_frame_strip::ClipFrameStrip;
use crate::media_editors::clip_view_keymaps::{clip_pointer_keymaps, unread_clip_keymaps};
use crate::media_editors::marker_slide::SlideHandle;
use crate::media_editors::media_editor_snapshot::MediaEditor;
use crate::media_editors::media_geometry::SCRUB_HEIGHT_POINTS;

use super::MediaEditorRegion;
use super::clip_pick::ClipPick;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct CanvasPress {
    pub(super) point: RegionPoint,
    pub(super) button: LogicalPointerButton,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasAnswer {
    PassedOn,
    Taken,
    Applied { actions: Vec<Action>, passes_on: bool },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClipPickView {
    pub display: ClipMarkerDisplayShown,
    pub points_per_pixel: Option<f32>,
}

fn applied(action: ClipAction, passes_on: bool) -> CanvasAnswer {
    CanvasAnswer::Applied { actions: vec![Action::Clip(action)], passes_on }
}

fn lasso_mode(choice: &OperatorChoice) -> ClipSelectMode {
    if choice.names(ChoiceWord::Add) {
        ClipSelectMode::Add
    } else if choice.names(ChoiceWord::Sub) {
        ClipSelectMode::Sub
    } else {
        ClipSelectMode::Set
    }
}

const fn is_canvas_operator(operator: OperatorId) -> bool {
    matches!(
        operator,
        OperatorId::CLIP_SELECT
            | OperatorId::CLIP_SLIDE_MARKER
            | OperatorId::CLIP_SLIDE_PLANE_MARKER
            | OperatorId::CLIP_ADD_MARKER_SLIDE
            | OperatorId::CLIP_ADD_MARKER_MOVE
            | OperatorId::CLIP_ADD_MARKER_AT_CLICK
            | OperatorId::CLIP_SELECT_BOX
            | OperatorId::CLIP_SELECT_CIRCLE
            | OperatorId::CLIP_SELECT_LASSO
    )
}

impl MediaEditorRegion {
    pub(super) fn leave_press_to_keymap(&mut self, point: RegionPoint, button: LogicalPointerButton) {
        let reaches = self.snapshot.editor() == MediaEditor::Clip
            && self.shown_clip().is_some_and(|clip| !clip.masking || clip.view != ClipEditorView::Clip)
            && self.geometry().main.contains(point);

        self.canvas_press = reaches.then_some(CanvasPress { point, button });
    }

    pub fn takes_pointer_at(&self, point: RegionPoint) -> bool {
        self.canvas_press.is_none() || !self.geometry().main.contains(point) || self.panels_at(point).is_some()
    }

    pub fn pointer_keymaps(&self) -> Option<&'static [&'static str]> {
        self.shown_clip().map(|clip| clip_pointer_keymaps(clip.view))
    }

    pub fn unread_keymaps(&self) -> &'static [&'static str] {
        self.shown_clip().map_or(&[], |clip| unread_clip_keymaps(clip.view, clip.masking))
    }

    pub fn clip_pick_view(&self) -> Option<ClipPickView> {
        let clip = self.shown_clip()?;
        let shown_width = self.clip_picture_rect().map(|picture| picture.width);
        let points_per_pixel =
            shown_width.map(|width| width / clip.width_pixels.max(1) as f32 / reference_scale_roots().ui_scale_factor);

        Some(ClipPickView { display: clip.display, points_per_pixel })
    }

    fn canvas_pointer(&self) -> Option<RegionPoint> {
        let point = self.canvas_press.map(|press| press.point).or(self.last_pointer)?;

        (self.geometry().main.contains(point) && self.panels_at(point).is_none()).then_some(point)
    }

    fn marker_handle_at(&self, point: RegionPoint, on_plane: bool) -> Option<SlideHandle> {
        let clip = self.shown_clip()?;
        let view = self.clip_view_transform()?;
        let point_of = |position: [f32; 2]| view.point_of_uv(clip.stable_position(position));
        let placing: (&dyn Fn([f32; 2]) -> RegionPoint, f32) = (&point_of, reference_scale_roots().ui_scale_factor);

        if on_plane {
            return SlideHandle::of_plane(clip, point, placing);
        }

        SlideHandle::of_marker(clip, point, placing)
    }

    fn slid_from(&mut self, handle: Option<SlideHandle>, point: RegionPoint) -> CanvasAnswer {
        let Some(actions) = handle.and_then(|handle| self.start_marker_slide(handle, point)) else {
            return CanvasAnswer::PassedOn;
        };

        if actions.is_empty() { CanvasAnswer::Taken } else { CanvasAnswer::Applied { actions, passes_on: false } }
    }

    fn picked(&mut self, pick: ClipPick) -> CanvasAnswer {
        self.open_clip_pick(pick);

        CanvasAnswer::Taken
    }

    fn time_body(&self, clip: &ClipCanvas) -> PointRect {
        let main = self.geometry().main;

        match clip.view {
            ClipEditorView::DopeSheet => dopesheet_rows_of(main),
            _ => main,
        }
    }

    pub(super) fn frame_on_strip(&self, point: RegionPoint) -> Option<i32> {
        let clip = self.shown_clip()?;
        let body = self.time_body(clip);
        let [first, last] = match clip.view {
            ClipEditorView::Clip => return Some(clip.frame_strip.frame_at(body, point)),
            ClipEditorView::Graph => clip.graph.frame_range,
            ClipEditorView::DopeSheet => clip.dopesheet.frame_range,
        };

        (body.width > 0.0).then(|| (first + (point.x - body.x) / body.width * (last - first)).round() as i32)
    }

    fn reaches_frame_strip(&self, clip: &ClipCanvas, point: RegionPoint) -> bool {
        let body = self.time_body(clip);

        if clip.view == ClipEditorView::Clip {
            return ClipFrameStrip::is_reached(body, point);
        }

        let set_by_menu_button = self.canvas_press.is_some_and(|press| press.button == LogicalPointerButton::Secondary);

        body.contains(point) && (set_by_menu_button || point.y < body.y + SCRUB_HEIGHT_POINTS)
    }

    fn changed_frame_at(&mut self, point: RegionPoint) -> CanvasAnswer {
        if !self.shown_clip().is_some_and(|clip| self.reaches_frame_strip(clip, point)) {
            return CanvasAnswer::PassedOn;
        }
        let Some(frame) = self.frame_on_strip(point) else { return CanvasAnswer::PassedOn };

        if self.canvas_press.is_some() {
            self.open_clip_pick(ClipPick::Frame { sent: Some(frame) });
        }

        applied(ClipAction::ChangeFrame { frame: Some(frame) }, false)
    }

    pub fn answer_clip_operator(&mut self, operator: OperatorId, choice: &OperatorChoice) -> Option<CanvasAnswer> {
        let (view, masking) = self.shown_clip().map(|clip| (clip.view, clip.masking))?;

        if self.holds_keys() || (masking && view == ClipEditorView::Clip) {
            return None;
        }
        if is_canvas_operator(operator) && view != ClipEditorView::Clip {
            return Some(CanvasAnswer::PassedOn);
        }

        match operator {
            OperatorId::CLIP_SELECT_BOX => return Some(self.picked(self.waiting_box())),
            OperatorId::CLIP_GRAPH_SELECT_BOX if view == ClipEditorView::Graph => {
                return Some(self.picked(self.waiting_box()));
            }
            OperatorId::CLIP_SELECT_CIRCLE => return Some(self.picked(self.waiting_circle())),
            OperatorId::CLIP_SELECT_LASSO => {
                return Some(self.picked(self.lasso_from_press(lasso_mode(choice))));
            }
            OperatorId::CLIP_ADD_MARKER_AT_CLICK => return Some(self.picked(ClipPick::PlaceMarker)),
            _ => {}
        }

        let point = self.canvas_pointer()?;

        match operator {
            OperatorId::CLIP_SELECT => Some(applied(
                ClipAction::Select {
                    location: Some(self.frame_position_at(point)?),
                    extend: Some(choice.names(ChoiceWord::Extend)),
                    deselect_all: Some(choice.names(ChoiceWord::DeselectAll)),
                    clip: None,
                    frame: None,
                },
                true,
            )),
            OperatorId::CLIP_SLIDE_MARKER => Some(self.slid_from(self.marker_handle_at(point, false), point)),
            OperatorId::CLIP_SLIDE_PLANE_MARKER => Some(self.slid_from(self.marker_handle_at(point, true), point)),
            OperatorId::CLIP_ADD_MARKER_SLIDE | OperatorId::CLIP_ADD_MARKER_MOVE => {
                let location = self.frame_position_at(point)?;

                Some(self.slid_from(Some(SlideHandle::AddedMarker { location }), point))
            }
            OperatorId::CLIP_CURSOR_SET if view == ClipEditorView::Clip => {
                Some(applied(ClipAction::CursorSet { location: Some(self.frame_position_at(point)?) }, false))
            }
            OperatorId::CLIP_CHANGE_FRAME => Some(self.changed_frame_at(point)),
            OperatorId::CLIP_GRAPH_SELECT => {
                let main = self.geometry().main;

                Some(applied(
                    ClipAction::GraphSelect {
                        location: Some(self.graph_frame()?.position_at(point)),
                        region_size: Some([main.width, main.height]),
                        extend: Some(choice.names(ChoiceWord::Extend)),
                        clip: None,
                    },
                    true,
                ))
            }
            _ => None,
        }
    }
}
