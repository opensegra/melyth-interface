use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent, RegionReply};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::mask_overlay::mask_pivot::MaskPivot;
use crate::mask_overlay::mask_spline_drawing::{mask_point_in, mask_position_in};
use crate::mask_overlay::mask_transform_modal::{MaskModal, MaskModalKind};
use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::sidebar_panels::PanelSide;

use super::{MediaEditorRegion, PointerGesture, run_operator};

const MASK_GESTURE_BASE: u64 = 1 << 52;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct MaskTransform {
    modal: MaskModal,
    begun: bool,
    pressed_panels: Option<PanelSide>,
}

fn send_action(reply: &mut RegionReply, action: Action) {
    run_operator(reply, MediaEditorOperator::TransformMask { action: Box::new(action) }.into());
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
    fn masked_clip(&self) -> Option<&ClipCanvas> {
        self.shown_clip().filter(|clip| clip.masking && clip.view == ClipEditorView::Clip)
    }

    pub(super) fn transforms_a_mask(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::MaskTransform(_)))
    }

    pub fn start_mask_transform(&mut self, kind: MaskModalKind) -> Option<bool> {
        let clip = self.masked_clip()?;
        let view = self.clip_view_transform()?;
        let cursor = view.point_of_uv(clip.stable_position(clip.cursor_place));
        let selected = MaskPivot::of_selection(
            &clip.mask,
            (clip.pivot, cursor),
            &|position| point_of_mask(&view, clip, position),
            &|point| mask_at(&view, clip, point),
        );
        let Some(pivot) = selected else { return Some(false) };

        if self.transforms_a_mask() {
            return Some(false);
        }

        let start = self.last_pointer.unwrap_or(pivot.place);
        let pressed_panels = match self.gesture {
            Some(PointerGesture::Panels(side)) => Some(side),
            _ => None,
        };

        self.scrub_count += 1;

        let modal = MaskModal::starting(kind, MASK_GESTURE_BASE + self.scrub_count, start, pivot);

        self.gesture = Some(PointerGesture::MaskTransform(MaskTransform { modal, begun: false, pressed_panels }));

        Some(true)
    }

    fn take_mask_transform(&mut self) -> Option<MaskTransform> {
        match self.gesture.take() {
            Some(PointerGesture::MaskTransform(transform)) => Some(transform),
            other => {
                self.gesture = other;

                None
            }
        }
    }

    fn step_mask_transform(&self, transform: &mut MaskTransform, point: RegionPoint, reply: &mut RegionReply) {
        let Some((clip, view)) = self.masked_clip().zip(self.clip_view_transform()) else { return };
        let Some(action) = transform.modal.step_to(point, &|shown| mask_at(&view, clip, shown)) else { return };

        if !transform.begun {
            transform.begun = true;
            send_action(reply, Action::Interface(InterfaceAction::BeginGesture { gesture: transform.modal.gesture }));
        }

        send_action(reply, Action::Mask(action));
    }

    fn end_mask_transform(transform: &MaskTransform, cancel: bool, reply: &mut RegionReply) {
        if transform.begun {
            let gesture = transform.modal.gesture;

            send_action(reply, Action::Interface(InterfaceAction::EndGesture { gesture, cancel }));
        }
    }

    pub(super) fn moved_mask_transform(&mut self, point: RegionPoint, reply: &mut RegionReply) -> bool {
        let Some(mut transform) = self.take_mask_transform() else { return false };

        self.step_mask_transform(&mut transform, point, reply);
        self.gesture = Some(PointerGesture::MaskTransform(transform));

        true
    }

    pub(super) fn pressed_mask_transform(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(mut transform) = self.take_mask_transform() else { return false };

        match button {
            LogicalPointerButton::Primary => {
                self.step_mask_transform(&mut transform, point, reply);
                Self::end_mask_transform(&transform, false, reply);
            }
            LogicalPointerButton::Secondary => Self::end_mask_transform(&transform, true, reply),
            _ => self.gesture = Some(PointerGesture::MaskTransform(transform)),
        }

        true
    }

    pub(super) fn release_mask_transform(
        &mut self,
        mut transform: MaskTransform,
        event: &RegionEvent,
        reply: &mut RegionReply,
    ) {
        let pressed_panels = transform.pressed_panels.take();

        self.gesture = Some(PointerGesture::MaskTransform(transform));

        if let Some(side) = pressed_panels {
            self.respond_in_panels(side, event, reply);
        }
    }

    pub(super) fn pressed_mask_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) -> bool {
        if let Some(transform) = self.take_mask_transform() {
            match key.to_ascii_lowercase().as_str() {
                "return" | "enter" | "kp_enter" | "space" | " " => Self::end_mask_transform(&transform, false, reply),
                "escape" => Self::end_mask_transform(&transform, true, reply),
                _ => self.gesture = Some(PointerGesture::MaskTransform(transform)),
            }

            return true;
        }

        let over_the_clip = self
            .last_pointer
            .is_some_and(|point| self.panels_at(point).is_none() && self.clip_view_at(point).is_some());
        if self.gesture.is_some() || !over_the_clip || self.edits_a_panel_field() {
            return false;
        }

        kind_of_key(key, modifiers).is_some_and(|kind| self.start_mask_transform(kind).is_some())
    }
}
