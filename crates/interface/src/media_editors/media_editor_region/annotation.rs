use melyth_actions::annotation_action::AnnotateMode;
use melyth_interface_draw::draw_list::LineSegment;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_orchestrator::annotation_gesture::AnnotationGesture;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent, RegionReply};
use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_painter::MediaPainter;
use crate::region::annotation_canvas::{
    AnnotationCanvasShown, CanvasPlaces, annotate_mode_of_title, annotation_lines, finished_annotation,
    moved_annotation, pressed_annotation,
};
use crate::region::annotation_rows::AnnotationSubject;

use super::{MediaEditorRegion, PointerGesture, run_operator};

#[derive(Clone, Debug, Default)]
pub(super) struct MediaAnnotation {
    canvas: AnnotationCanvasShown,
    armed: Option<AnnotateMode>,
    pub(super) tool: Option<String>,
}

fn active_marker_position(clip: &ClipCanvas) -> Option<[f32; 2]> {
    clip.tracks.iter().find(|track| track.active)?.marker.map(|marker| marker.position)
}

pub(super) fn lay_out_annotations(painter: &mut MediaPainter<'_>, area: PointRect, lines: &[LineSegment]) {
    painter.push_clip(area);

    for line in lines {
        painter.push_line(line.from, line.to, line.width_points, line.colour);
    }

    painter.pop_clip();
}

impl MediaEditorRegion {
    pub fn adopt_annotation(&mut self, canvas: AnnotationCanvasShown) {
        if self.annotation.canvas == canvas {
            return;
        }

        self.annotation.canvas = canvas;
        self.forget_layout();
    }

    pub fn arm_annotation(&mut self, mode: AnnotateMode) -> bool {
        let shows_the_clip = self.shown_clip().is_some_and(|clip| clip.view == ClipEditorView::Clip);

        if shows_the_clip {
            self.annotation.armed = Some(mode);
        }

        shows_the_clip
    }

    pub(super) fn choose_tool(&mut self, title: &str, reply: &mut RegionReply) {
        self.annotation.tool = Some(title.to_owned()).filter(|chosen| self.annotation.tool.as_ref() != Some(chosen));
        self.forget_layout();
        reply.redraw = true;
    }

    fn in_clip_places<Shown>(&self, shown: impl FnOnce(&CanvasPlaces<'_>) -> Shown) -> Option<Shown> {
        let clip = self.shown_clip().filter(|clip| clip.view == ClipEditorView::Clip)?;
        let view = self.clip_view_transform()?;
        let anchor = match self.annotation.canvas.subject {
            Some(AnnotationSubject::Track(_)) => active_marker_position(clip)?,
            _ => [0.0, 0.0],
        };
        let to_canvas = |point: RegionPoint| {
            let [across, up] = clip.stored_position(view.uv_at(point));

            [across - anchor[0], up - anchor[1]]
        };
        let to_region =
            |[across, up]: [f32; 2]| view.point_of_uv(clip.stable_position([across + anchor[0], up + anchor[1]]));

        Some(shown(&CanvasPlaces { area: view.canvas, to_canvas: &to_canvas, to_region: &to_region }))
    }

    fn in_preview_places<Shown>(&self, shown: impl FnOnce(&CanvasPlaces<'_>) -> Shown) -> Option<Shown> {
        let area = self.geometry().preview?;
        let preview =
            self.preview_of().filter(|preview| !preview.display_mode.is_a_scope() && preview.has_a_frame())?;
        let placed = self.preview_view_in(area);
        let frame = placed.frame_rect_in(area);
        let size_pixels = [preview.frame_width_pixels as f32, preview.frame_height_pixels as f32];
        let to_canvas = |point: RegionPoint| {
            let [across, up] = placed.frame_point_at(area, point);

            [(across - 0.5) * size_pixels[0], (up - 0.5) * size_pixels[1]]
        };
        let to_region = |[across, up]: [f32; 2]| RegionPoint {
            x: frame.x + (across / size_pixels[0] + 0.5) * frame.width,
            y: frame.max_y() - (up / size_pixels[1] + 0.5) * frame.height,
        };

        Some(shown(&CanvasPlaces { area, to_canvas: &to_canvas, to_region: &to_region }))
    }

    fn in_annotation_places<Shown>(&self, shown: impl FnOnce(&CanvasPlaces<'_>) -> Shown) -> Option<Shown> {
        if self.shown_clip().is_some() {
            return self.in_clip_places(shown);
        }

        self.in_preview_places(shown)
    }

    pub(super) fn shown_annotations(&self) -> Option<(PointRect, Vec<LineSegment>)> {
        let gesture = match &self.gesture {
            Some(PointerGesture::Annotate(gesture)) => Some(gesture),
            _ => None,
        };

        self.in_annotation_places(|places| (places.area, annotation_lines(&self.annotation.canvas, places, gesture)))
    }

    pub(super) fn pressed_open_annotation(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(PointerGesture::Annotate(gesture)) = &mut self.gesture else { return false };

        if button == LogicalPointerButton::Primary {
            moved_annotation(gesture, point, modifiers);
            gesture.add_corner();
            self.forget_layout();
            reply.redraw = true;
        }

        true
    }

    pub(super) fn began_clip_annotation(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) -> bool {
        if button != LogicalPointerButton::Primary || self.clip_view_at(point).is_none() {
            return false;
        }

        let Some(mode) = self.annotation.armed.take() else { return false };

        self.begin_annotation(mode, point, modifiers, reply);

        true
    }

    pub(super) fn began_preview_annotation(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) -> bool {
        let mode = self.annotation.tool.as_deref().and_then(annotate_mode_of_title);
        let Some(mode) = mode.filter(|_| button == LogicalPointerButton::Primary) else { return false };

        self.begin_annotation(mode, point, modifiers, reply);

        true
    }

    fn begin_annotation(
        &mut self,
        mode: AnnotateMode,
        point: RegionPoint,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) {
        self.gesture = Some(PointerGesture::Annotate(pressed_annotation(mode, modifiers, point)));
        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn moved_open_annotation(
        &mut self,
        event: &RegionEvent,
        point: RegionPoint,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(PointerGesture::Annotate(gesture)) = &mut self.gesture else { return false };

        if let RegionEvent::PointerMoved { modifiers, .. } = event {
            moved_annotation(gesture, point, *modifiers);
            self.forget_layout();
            reply.redraw = true;
        }

        true
    }

    pub(super) fn release_annotation(&mut self, gesture: AnnotationGesture, reply: &mut RegionReply) {
        if gesture.is_polygon() {
            self.gesture = Some(PointerGesture::Annotate(gesture));
        } else {
            self.finish_annotation(&gesture, reply);
        }
    }

    fn finish_annotation(&mut self, gesture: &AnnotationGesture, reply: &mut RegionReply) {
        let finished =
            self.in_annotation_places(|places| finished_annotation(&self.annotation.canvas, places, gesture)).flatten();

        if let Some(action) = finished {
            run_operator(reply, MediaEditorOperator::Annotate { action: Box::new(action) }.into());
        }

        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn pressed_annotation_key(&mut self, key: &str, reply: &mut RegionReply) -> bool {
        let Some(PointerGesture::Annotate(gesture)) = &mut self.gesture else {
            return key == "escape" && self.annotation.armed.take().is_some();
        };

        match key.to_ascii_lowercase().as_str() {
            "+" | "kp_add" => gesture.change_eraser_radius(true),
            "-" | "kp_subtract" => gesture.change_eraser_radius(false),
            "return" | "enter" | "kp_enter" | "escape" | "space" | " " | "e" => {
                let finished = gesture.clone();

                self.gesture = None;
                self.finish_annotation(&finished, reply);
            }
            _ => return true,
        }

        self.forget_layout();
        reply.redraw = true;

        true
    }

    pub(super) fn scrolled_annotation_eraser(&mut self, delta_y_points: f32, reply: &mut RegionReply) -> bool {
        let Some(PointerGesture::Annotate(gesture)) = &mut self.gesture else { return false };

        if gesture.erases() && delta_y_points != 0.0 {
            gesture.change_eraser_radius(delta_y_points < 0.0);
            self.forget_layout();
            reply.redraw = true;
        }

        true
    }

    pub(super) fn annotation_event(&mut self, event: &RegionEvent, reply: &mut RegionReply) -> bool {
        match event {
            RegionEvent::KeyPressed { key, .. } => self.pressed_annotation_key(key, reply),
            RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. } => {
                self.scrolled_annotation_eraser(*delta_y_points, reply)
            }
            _ => false,
        }
    }
}
