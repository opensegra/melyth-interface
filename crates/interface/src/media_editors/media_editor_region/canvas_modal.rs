use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent, RegionReply};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::mask_overlay::mask_pivot::{CURSOR_PIVOT, MEDIAN_PIVOT, MaskPivot};
use crate::mask_overlay::mask_slide::MaskSlide;
use crate::mask_overlay::mask_spline_drawing::{mask_point_in, mask_position_in};
use crate::mask_overlay::mask_transform_modal::{MaskModal, MaskModalKind};
use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use crate::media_editors::clip_graph_layout::GraphFrame;
use crate::media_editors::marker_slide::{MarkerSlide, SlideHandle};
use crate::media_editors::marker_transform_modal::{CanvasSpot, MarkerModal};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::MediaEditor;
use crate::media_editors::sidebar_panels::PanelSide;

use super::{MediaEditorRegion, PointerGesture, run_operator};

const CANVAS_GESTURE_BASE: u64 = 1 << 52;

#[derive(Clone, Debug, PartialEq)]
enum OpenModal {
    Mask(MaskModal),
    MaskSlide(MaskSlide),
    Markers(MarkerModal),
    Slide(MarkerSlide),
}

impl OpenModal {
    fn gesture(&self) -> u64 {
        match self {
            Self::Mask(modal) => modal.gesture,
            Self::MaskSlide(slide) => slide.gesture,
            Self::Markers(modal) => modal.gesture,
            Self::Slide(slide) => slide.gesture,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct CanvasModal {
    modal: OpenModal,
    begun: bool,
    ends_on_release: bool,
    pressed_panels: Option<PanelSide>,
}

pub(super) fn send_action(reply: &mut RegionReply, action: Action) {
    run_operator(reply, MediaEditorOperator::EditCanvas { action: Box::new(action) }.into());
}

fn mask_at(view: &ImageViewTransform, clip: &ClipCanvas, point: RegionPoint) -> [f32; 2] {
    let stored = view.point_of_uv(clip.stored_position(view.uv_at(point)));

    mask_position_in(view.image_rect(), stored)
}

fn point_of_mask(view: &ImageViewTransform, clip: &ClipCanvas, position: [f32; 2]) -> RegionPoint {
    let placed = view.uv_at(mask_point_in(view.image_rect(), position));

    view.point_of_uv(clip.stable_position(placed))
}

fn kind_of_key(key: &str, modifiers: KeyModifiers) -> Option<MaskModalKind> {
    if modifiers.control || modifiers.command || modifiers.shift {
        return None;
    }

    match (key.to_ascii_lowercase().as_str(), modifiers.option) {
        ("g", false) => Some(MaskModalKind::Move),
        ("r", false) => Some(MaskModalKind::Rotate),
        ("s", false) => Some(MaskModalKind::Scale),
        ("s", true) => Some(MaskModalKind::Feather),
        _ => None,
    }
}

impl MediaEditorRegion {
    pub(super) fn masked_clip(&self) -> Option<&ClipCanvas> {
        self.shown_clip().filter(|clip| clip.masking && clip.view == ClipEditorView::Clip)
    }

    pub(super) fn holds_canvas_modal(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::CanvasModal(_)))
    }

    pub(super) fn next_canvas_gesture(&mut self) -> u64 {
        self.scrub_count += 1;

        CANVAS_GESTURE_BASE + self.scrub_count
    }

    pub(super) fn frame_position_at(&self, point: RegionPoint) -> Option<[f32; 2]> {
        let clip = self.shown_clip()?;
        let view = self.clip_view_transform()?;

        Some(clip.stored_position(view.uv_at(point)))
    }

    pub(super) fn mask_position_at(&self, point: RegionPoint) -> Option<[f32; 2]> {
        let (clip, view) = self.masked_clip().zip(self.clip_view_transform())?;

        Some(mask_at(&view, clip, point))
    }

    pub fn hold_mask_slide(&mut self, slide: MaskSlide) {
        self.open_canvas_modal(OpenModal::MaskSlide(slide), true);
    }

    pub(super) fn graph_frame(&self) -> Option<GraphFrame> {
        let clip = self.shown_clip().filter(|clip| clip.view == ClipEditorView::Graph)?;

        Some(GraphFrame::of(self.geometry().main, &clip.graph))
    }

    fn speed_position_at(&self, point: RegionPoint) -> Option<[f32; 2]> {
        let [scene_frame, speed] = self.graph_frame()?.position_at(point);

        Some([scene_frame - self.shown_clip()?.frames_before_clip, speed])
    }

    fn marker_spot_at(&self, speed_curves: bool, point: RegionPoint) -> Option<CanvasSpot> {
        let position = if speed_curves { self.speed_position_at(point) } else { self.frame_position_at(point) }?;

        Some(CanvasSpot { point, position })
    }

    pub fn start_canvas_transform(&mut self, kind: MaskModalKind) -> Option<bool> {
        if self.snapshot.editor() != MediaEditor::Clip {
            return None;
        }
        if self.holds_canvas_modal() || self.holds_clip_pick() {
            return Some(false);
        }

        let started = if self.masked_clip().is_some() { self.mask_modal(kind) } else { self.marker_modal(kind) };
        let Some(modal) = started else { return Some(false) };

        self.open_canvas_modal(modal, false);

        Some(true)
    }

    fn open_canvas_modal(&mut self, modal: OpenModal, begun: bool) {
        let pressed_panels = match self.gesture {
            Some(PointerGesture::Panels(side)) => Some(side),
            _ => None,
        };
        let ends_on_release = self.canvas_press.is_some_and(|press| press.button == LogicalPointerButton::Primary);

        self.gesture = Some(PointerGesture::CanvasModal(CanvasModal { modal, begun, ends_on_release, pressed_panels }));
    }

    fn modal_start(&self, pivot: MaskPivot) -> RegionPoint {
        self.canvas_press.map(|press| press.point).or(self.last_pointer).unwrap_or(pivot.place)
    }

    fn mask_modal(&mut self, kind: MaskModalKind) -> Option<OpenModal> {
        let clip = self.masked_clip()?;
        let view = self.clip_view_transform()?;
        let cursor = view.point_of_uv(clip.stable_position(clip.cursor_place));
        let pivot = MaskPivot::of_selection(
            (clip.mask.selection_median, clip.mask.selection_middle),
            (clip.pivot, cursor),
            &|position| point_of_mask(&view, clip, position),
            &|point| mask_at(&view, clip, point),
        )?;
        let start = self.modal_start(pivot);

        Some(OpenModal::Mask(MaskModal::starting(kind, self.next_canvas_gesture(), start, pivot)))
    }

    fn marker_modal(&mut self, kind: MaskModalKind) -> Option<OpenModal> {
        let clip = self.shown_clip()?;
        let speed_curves = match clip.view {
            ClipEditorView::Clip => false,
            ClipEditorView::Graph => true,
            ClipEditorView::DopeSheet => return None,
        };
        if kind == MaskModalKind::Feather {
            return None;
        }

        let pivot = if speed_curves { self.speed_pivot(clip) } else { self.marker_pivot(clip) }?;
        let start = self.marker_spot_at(speed_curves, self.modal_start(pivot))?;
        let gesture = self.next_canvas_gesture();

        Some(OpenModal::Markers(MarkerModal::starting(kind, (gesture, speed_curves), start, pivot)))
    }

    fn marker_pivot(&self, clip: &ClipCanvas) -> Option<MaskPivot> {
        let view = self.clip_view_transform()?;
        let cursor = view.point_of_uv(clip.stable_position(clip.cursor_place));

        MaskPivot::of_selection(
            clip.marker_centers.selection(),
            (clip.pivot, cursor),
            &|position| view.point_of_uv(clip.stable_position(position)),
            &|point| clip.stored_position(view.uv_at(point)),
        )
    }

    fn speed_pivot(&self, clip: &ClipCanvas) -> Option<MaskPivot> {
        let frame = self.graph_frame()?;
        let pivot = if clip.pivot == CURSOR_PIVOT { MEDIAN_PIVOT } else { clip.pivot };
        let frames_before = clip.frames_before_clip;

        MaskPivot::of_selection(
            clip.speed_centers.selection(),
            (pivot, RegionPoint::default()),
            &|[clip_frame, speed]| frame.point_of(clip_frame + frames_before, speed),
            &|point| {
                let [scene_frame, speed] = frame.position_at(point);

                [scene_frame - frames_before, speed]
            },
        )
    }

    pub(super) fn start_marker_slide(&mut self, handle: SlideHandle, point: RegionPoint) -> Option<Vec<Action>> {
        let start = self.frame_position_at(point)?;
        let gesture = self.next_canvas_gesture();
        let slide = MarkerSlide::starting(handle, gesture, start, self.shown_clip()?);
        let first = slide.first_action();

        self.open_canvas_modal(OpenModal::Slide(slide), first.is_some());

        Some(match first {
            Some(action) => {
                vec![Action::Interface(InterfaceAction::BeginGesture { gesture }), Action::Clip(action)]
            }
            None => Vec::new(),
        })
    }

    fn take_canvas_modal(&mut self) -> Option<CanvasModal> {
        match self.gesture.take() {
            Some(PointerGesture::CanvasModal(open)) => Some(open),
            other => {
                self.gesture = other;

                None
            }
        }
    }

    fn step_action(&self, modal: &mut OpenModal, point: RegionPoint, modifiers: KeyModifiers) -> Option<Action> {
        match modal {
            OpenModal::Mask(modal) => {
                let (clip, view) = self.masked_clip().zip(self.clip_view_transform())?;

                modal.step_to(point, &|shown| mask_at(&view, clip, shown)).map(Action::Mask)
            }
            OpenModal::MaskSlide(slide) => slide.step_to(self.mask_position_at(point)?, modifiers).map(Action::Mask),
            OpenModal::Markers(modal) => {
                modal.step_to(self.marker_spot_at(modal.speed_curves, point)?).map(Action::Clip)
            }
            OpenModal::Slide(slide) => slide.step_to(self.frame_position_at(point)?, modifiers).map(Action::Clip),
        }
    }

    fn step_canvas_modal(
        &self,
        open: &mut CanvasModal,
        (point, modifiers): (RegionPoint, KeyModifiers),
        reply: &mut RegionReply,
    ) {
        let Some(action) = self.step_action(&mut open.modal, point, modifiers) else { return };

        if !open.begun {
            open.begun = true;
            send_action(reply, Action::Interface(InterfaceAction::BeginGesture { gesture: open.modal.gesture() }));
        }

        send_action(reply, action);
    }

    fn end_canvas_modal(open: &CanvasModal, cancel: bool, reply: &mut RegionReply) {
        if open.begun {
            let gesture = open.modal.gesture();

            send_action(reply, Action::Interface(InterfaceAction::EndGesture { gesture, cancel }));
        }
    }

    pub(super) fn moved_canvas_modal(
        &mut self,
        event: &RegionEvent,
        point: RegionPoint,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(mut open) = self.take_canvas_modal() else { return false };
        let modifiers = match event {
            RegionEvent::PointerMoved { modifiers, .. } => *modifiers,
            _ => KeyModifiers::default(),
        };

        self.step_canvas_modal(&mut open, (point, modifiers), reply);
        self.gesture = Some(PointerGesture::CanvasModal(open));

        true
    }

    pub(super) fn pressed_canvas_modal(
        &mut self,
        (point, button): (RegionPoint, LogicalPointerButton),
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(mut open) = self.take_canvas_modal() else { return false };

        match button {
            LogicalPointerButton::Primary => {
                self.step_canvas_modal(&mut open, (point, modifiers), reply);
                Self::end_canvas_modal(&open, false, reply);
            }
            LogicalPointerButton::Secondary => Self::end_canvas_modal(&open, true, reply),
            _ => self.gesture = Some(PointerGesture::CanvasModal(open)),
        }

        true
    }

    pub(super) fn release_canvas_modal(&mut self, mut open: CanvasModal, event: &RegionEvent, reply: &mut RegionReply) {
        if open.ends_on_release
            && let RegionEvent::PointerReleased { point, modifiers, .. } = event
        {
            self.step_canvas_modal(&mut open, (*point, *modifiers), reply);
            Self::end_canvas_modal(&open, false, reply);

            return;
        }

        let pressed_panels = open.pressed_panels.take();

        self.gesture = Some(PointerGesture::CanvasModal(open));

        if let Some(side) = pressed_panels {
            self.respond_in_panels(side, event, reply);
        }
    }

    fn press_modal_key(&mut self, mut open: CanvasModal, key: &str, reply: &mut RegionReply) {
        match key.to_ascii_lowercase().as_str() {
            "return" | "enter" | "kp_enter" | "space" | " " => Self::end_canvas_modal(&open, false, reply),
            "escape" => Self::end_canvas_modal(&open, true, reply),
            pressed => {
                let changed = matches!(&mut open.modal, OpenModal::Markers(modal) if modal.press_key(pressed));

                if let Some(point) = self.last_pointer.filter(|_| changed) {
                    self.step_canvas_modal(&mut open, (point, KeyModifiers::default()), reply);
                }

                self.gesture = Some(PointerGesture::CanvasModal(open));
            }
        }
    }

    pub(super) fn pressed_canvas_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) -> bool {
        if let Some(open) = self.take_canvas_modal() {
            self.press_modal_key(open, key, reply);

            return true;
        }
        if self.pressed_pick_key(key, reply)
            || self.pressed_timeline_pick_key(key, reply)
            || self.pressed_strip_slide_key(key, reply)
            || self.pressed_strip_slip_key(key, reply)
        {
            return true;
        }

        let over_the_clip = self
            .last_pointer
            .is_some_and(|point| self.panels_at(point).is_none() && self.clip_view_at(point).is_some());
        if self.masked_clip().is_none() || self.gesture.is_some() || !over_the_clip || self.edits_a_panel_field() {
            return false;
        }

        kind_of_key(key, modifiers).is_some_and(|kind| self.start_canvas_transform(kind).is_some())
    }

    pub fn holds_keys(&self) -> bool {
        self.holds_canvas_modal()
            || self.holds_clip_pick()
            || self.holds_timeline_pick()
            || self.holds_strip_slide()
            || self.holds_strip_slip()
            || self.holds_marker_box()
    }
}
