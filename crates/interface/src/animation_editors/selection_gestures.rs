use crate::hit_path::hit_list::HitList;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::animation_editors::animation_command::{AnimationEditorCommand, DragTarget};
use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::animation_editors::canvas_gesture::{BoxArea, CIRCLE_RADIUS_POINTS, CanvasGesture, CircleSelect};
use crate::animation_editors::canvas_gestures::commands_of;
use crate::animation_editors::canvas_picking::CanvasPicker;
use crate::animation_editors::channel_list_layout::{rename_target_of, row_rect};
use crate::animation_editors::editor_geometry::EditorGeometry;

const MARKER_PICK_POINTS: f32 = 6.0;
const RENAME_MARKER_PANEL: &str = "TOPBAR_PT_name_marker";

fn inside_polygon(polygon: &[RegionPoint], point: RegionPoint) -> bool {
    let mut inside = false;
    let mut previous = match polygon.last() {
        Some(last) => *last,
        None => return false,
    };

    for corner in polygon {
        let crosses = (corner.y > point.y) != (previous.y > point.y);

        if crosses && point.x < (previous.x - corner.x) * (point.y - corner.y) / (previous.y - corner.y) + corner.x {
            inside = !inside;
        }

        previous = *corner;
    }

    inside
}

impl AnimationEditorsRegion {
    pub fn arm_circle_select(&mut self) -> RegionReply {
        self.circle = Some(CircleSelect::default());
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub fn respond_in_circle_mode(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let mut circle = self.circle?;

        let reply = match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                self.modifiers = *modifiers;
                circle.centre = Some(*point);
                self.circle = Some(circle);
                self.forget_layout();

                if circle.painting { self.circle_command(*point, circle.deselect) } else { RegionReply::default() }
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, .. }
                if self.geometry().in_canvas_body(*point) =>
            {
                circle = CircleSelect { centre: Some(*point), painting: true, deselect: modifiers.shift };
                self.circle = Some(circle);
                self.forget_layout();

                self.circle_command(*point, circle.deselect)
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } => {
                self.circle = Some(CircleSelect { painting: false, ..circle });
                RegionReply::default()
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } | RegionEvent::PointerLeft => {
                self.end_circle_select()
            }
            RegionEvent::KeyPressed { key, .. } if key == "escape" || key == "return" => self.end_circle_select(),
            _ => return None,
        };

        Some(RegionReply { redraw: true, ..reply })
    }

    fn end_circle_select(&mut self) -> RegionReply {
        self.circle = None;
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn circle_command(&self, centre: RegionPoint, deselect: bool) -> RegionReply {
        let geometry = self.geometry();
        let axes = self.axes(&geometry);
        let picker = CanvasPicker {
            snapshot: &self.snapshot,
            geometry: &geometry,
            axes: &axes,
            scroll_points: self.channel_scroll_points,
        };
        let near = |at: RegionPoint| (at.x - centre.x).hypot(at.y - centre.y) <= CIRCLE_RADIUS_POINTS;
        let keys = picker.keys_where(self.editor.uses_values(), near);
        if keys.is_empty() {
            return RegionReply::default();
        }

        commands_of(vec![AnimationEditorCommand::PickKeys { keys, extend: true, deselect }])
    }

    pub fn lasso_command(&self, geometry: &EditorGeometry, points: &[RegionPoint], deselect: bool) -> RegionReply {
        if points.len() < 3 {
            return RegionReply { redraw: true, ..RegionReply::default() };
        }

        let axes = self.axes(geometry);
        let picker =
            CanvasPicker { snapshot: &self.snapshot, geometry, axes: &axes, scroll_points: self.channel_scroll_points };
        let keys = picker.keys_where(self.editor.uses_values(), |at| inside_polygon(points, at));

        commands_of(vec![AnimationEditorCommand::PickKeys { keys, extend: true, deselect }])
    }

    pub fn press_marker(&mut self, point: RegionPoint, geometry: &EditorGeometry, clicks: u8) -> RegionReply {
        if clicks >= 2 && self.modifiers == KeyModifiers::default() {
            let operation = PressedOperation::Popover { panel: RENAME_MARKER_PANEL.to_owned() };

            return RegionReply {
                redraw: true,
                commands: vec![RegionCommand::RunOperator { operation }],
                ..RegionReply::default()
            };
        }

        let axes = self.axes(geometry);
        let threshold_frames = MARKER_PICK_POINTS / axes.points_per_frame();
        let frame = axes.frame_at_x(point.x);
        let extend = self.modifiers.shift;
        let held_control = self.modifiers.control || self.modifiers.command;
        let camera = held_control && !self.snapshot.pose_markers;
        let nearest = self
            .snapshot
            .markers
            .iter()
            .min_by(|first, second| (first.frame as f32 - frame).abs().total_cmp(&(second.frame as f32 - frame).abs()))
            .filter(|marker| (marker.frame as f32 - frame).abs() <= threshold_frames);
        let Some(marker) = nearest else {
            self.gesture = Some(self.empty_marker_gesture(point, frame < self.snapshot.current_frame));

            return RegionReply::default();
        };

        let select = AnimationEditorCommand::SelectMarker { frame: Some(marker.frame), extend, camera };
        let mut immediate = Vec::new();
        let on_release = if marker.selected {
            Some(select)
        } else {
            immediate.push(select);
            None
        };

        if !self.snapshot.markers_locked && !extend {
            self.gesture =
                Some(CanvasGesture::PendingDrag { start: point, target: DragTarget::Markers, click: on_release });
        } else if let Some(click) = on_release {
            immediate.push(click);
        }

        commands_of(immediate)
    }

    fn empty_marker_gesture(&self, point: RegionPoint, before: bool) -> CanvasGesture {
        let extend = self.modifiers.shift;
        let held_control = self.modifiers.control || self.modifiers.command;

        if held_control && extend {
            return CanvasGesture::Click {
                start: point,
                click: AnimationEditorCommand::SelectSideMarkers { before, extend },
            };
        }

        let click = if held_control {
            AnimationEditorCommand::SelectSideMarkers { before, extend }
        } else {
            AnimationEditorCommand::SelectMarker { frame: None, extend: false, camera: false }
        };

        CanvasGesture::Box {
            area: BoxArea::Markers,
            start: point,
            current: point,
            extend,
            deselect: held_control,
            click: Some(click),
        }
    }

    pub fn marker_box_command(
        &self,
        geometry: &EditorGeometry,
        corners: [RegionPoint; 2],
        extend: bool,
        deselect: bool,
    ) -> Option<AnimationEditorCommand> {
        let axes = self.axes(geometry);
        let passed = corners.map(|corner| axes.frame_at_x(corner.x));
        let frames = [passed[0].min(passed[1]).ceil() as i32, passed[0].max(passed[1]).floor() as i32];

        if frames[0] <= frames[1] {
            return Some(AnimationEditorCommand::BoxSelectMarkers { frames, extend, deselect });
        }

        let replaces = !extend && !deselect;

        replaces.then_some(AnimationEditorCommand::SelectMarker { frame: None, extend: false, camera: false })
    }

    pub fn start_rename(&mut self, point: RegionPoint, geometry: &EditorGeometry) -> RegionReply {
        let Some(index) = geometry.row_at(point.y, self.channel_scroll_points) else { return RegionReply::default() };
        let Some(line) = self.snapshot.channels.get(index) else { return RegionReply::default() };
        if line.editable_name.is_none() {
            return RegionReply::default();
        }

        let target =
            rename_target_of(&self.snapshot, self.editor, line, row_rect(geometry, index, self.channel_scroll_points));
        let centre =
            RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height };
        let press = RegionEvent::PointerPressed {
            point: centre,
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        };

        self.renaming = Some(line.key.clone());

        let mut reply = self.behaviour.respond(&press, &HitList { targets: vec![target].into() });

        self.forget_layout();
        reply.redraw = true;

        reply
    }
}
