use crate::hit_path::region_event::RegionReply;
use melyth_action_values::document::reference::ReferenceId;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::reference_editor::reference_canvas_layout::guides_of;
use crate::reference_editor::reference_command::{OutlineTarget, ReferenceCommand};
use crate::reference_editor::reference_editor_region::{CanvasGesture, Guide, ReferenceEditorRegion, run_command};
use crate::reference_editor::reference_snapshot::{CageHandleShown, OutlinePoint, PixelPoint, ReferenceShown};
use crate::reference_editor::reference_view_state::{ALIGN_MODE, CUT_OUT_MODE, NET_MODE, OutlineSelect, RIG_MODE};
use crate::reference_editor::reference_view_transform::{
    HIT_RADIUS_POINTS, distance_points, segment_point, snapped_to_grid,
};

const GUIDE_REACH_POINTS: f32 = 8.0;
const GUIDE_GAP_PIXELS: f32 = 4.0;
const LASSO_STEP_POINTS: f32 = 4.0;
const NEW_HANDLE_POINTS: f32 = 3.0;
const BOX_SMALLEST_PIXELS: f32 = 8.0;
const SEGMENT_STEPS: usize = 24;

impl ReferenceEditorRegion {
    fn active_reference(&self) -> Option<ReferenceShown> {
        self.state.active_reference.and_then(|id| self.snapshot.reference(ReferenceId(id))).cloned()
    }

    fn outline_target(&self) -> Option<OutlineTarget> {
        let part = self.snapshot.part.as_ref().filter(|part| part.is_mesh)?;

        Some(OutlineTarget { part: part.id, reference: self.state.active_reference? })
    }

    pub fn snapped(&self, pixel: PixelPoint) -> PixelPoint {
        let grid = self.snapshot.grid.as_ref().filter(|_| self.state.shows_grid && self.state.snaps_to_grid);

        match grid.filter(|_| !self.modifiers.command) {
            Some(grid) => snapped_to_grid(grid, pixel, HIT_RADIUS_POINTS / self.transform.zoom).unwrap_or(pixel),
            None => pixel,
        }
    }

    fn outline_points(&self) -> &[OutlinePoint] {
        self.snapshot.outline.as_ref().map_or(&[], |outline| outline.points.as_slice())
    }

    fn hit_anchor(&self, point: RegionPoint) -> Option<usize> {
        self.outline_points()
            .iter()
            .enumerate()
            .map(|(index, anchor)| (index, distance_points(self.transform.to_view(anchor.anchor), point)))
            .filter(|(_, distance)| *distance <= HIT_RADIUS_POINTS)
            .min_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(index, _)| index)
    }

    fn hit_handle(&self, point: RegionPoint) -> Option<(usize, bool)> {
        let index = self.overlay.selected_point?;
        let selected = self.outline_points().get(index).filter(|selected| !selected.is_corner())?;
        let reaches = |handle: PixelPoint| {
            distance_points(self.transform.to_view(selected.anchor.plus(handle)), point) <= HIT_RADIUS_POINTS
        };

        if reaches(selected.handle_out) {
            return Some((index, true));
        }

        reaches(selected.handle_in).then_some((index, false))
    }

    fn hit_segment(&self, point: RegionPoint) -> Option<(usize, PixelPoint)> {
        let outline = self.snapshot.outline.as_ref().filter(|outline| outline.closed && outline.points.len() >= 2)?;
        let count = outline.points.len();
        let mut best: Option<(usize, PixelPoint, f32)> = None;

        for index in 0..count {
            let (start, end) = (&outline.points[index], &outline.points[(index + 1) % count]);

            for step in 1..SEGMENT_STEPS {
                let candidate = segment_point(start, end, step as f32 / SEGMENT_STEPS as f32);
                let gap = distance_points(self.transform.to_view(candidate), point);

                if gap <= HIT_RADIUS_POINTS && best.is_none_or(|found| gap < found.2) {
                    best = Some((index + 1, candidate, gap));
                }
            }
        }

        best.map(|(index, candidate, _)| (index, candidate))
    }

    fn hit_joint(&self, point: RegionPoint) -> Option<String> {
        let near: Vec<(&str, f32)> = self
            .snapshot
            .joints
            .iter()
            .filter_map(|joint| {
                Some((joint.name.as_str(), distance_points(self.transform.to_view(joint.mark?), point)))
            })
            .filter(|(_, distance)| *distance <= HIT_RADIUS_POINTS + 2.0)
            .collect();

        if let Some(active) = self.state.active_joint.as_deref()
            && near.iter().any(|(name, _)| *name == active)
        {
            return Some(active.to_owned());
        }

        near.into_iter().min_by(|first, second| first.1.total_cmp(&second.1)).map(|(name, _)| name.to_owned())
    }

    fn hit_cage_handle(&self, point: RegionPoint) -> Option<CageHandleShown> {
        let distance_to = |handle: &CageHandleShown| distance_points(self.transform.to_view(handle.at), point);
        let near: Vec<&CageHandleShown> =
            self.snapshot.cage_handles.iter().filter(|handle| distance_to(handle) <= HIT_RADIUS_POINTS + 2.0).collect();
        let preferred: Vec<&CageHandleShown> =
            near.iter().copied().filter(|handle| Some(&handle.bone) == self.state.active_bone.as_ref()).collect();
        let pool = if preferred.is_empty() { near } else { preferred };

        pool.into_iter().min_by(|first, second| distance_to(first).total_cmp(&distance_to(second))).cloned()
    }

    fn hit_bone(&self, point: RegionPoint) -> Option<String> {
        self.snapshot
            .cage_handles
            .iter()
            .map(|handle| (handle.bone.as_str(), distance_points(self.transform.to_view(handle.centre), point)))
            .filter(|(_, distance)| *distance <= HIT_RADIUS_POINTS * 3.0)
            .min_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(bone, _)| bone.to_owned())
    }

    pub fn press_canvas(&mut self, point: RegionPoint, clicks: u8, reply: &mut RegionReply) {
        match self.state.mode.as_str() {
            CUT_OUT_MODE => self.press_cut_out(point, clicks, reply),
            ALIGN_MODE => self.press_align(point),
            RIG_MODE => self.press_rig(point, reply),
            NET_MODE => self.press_net(point),
            _ => {}
        }

        self.forget_layout();
        reply.redraw = true;
    }

    fn press_cut_out(&mut self, point: RegionPoint, clicks: u8, reply: &mut RegionReply) {
        let Some(target) = self.outline_target() else { return };

        let pixel = self.snapped(self.transform.to_pixels(point));

        match self.state.outline_select {
            Some(OutlineSelect::Box) => {
                self.overlay.box_corners = Some((pixel, pixel));
                return;
            }
            Some(OutlineSelect::Lasso) => {
                let closes = self.overlay.lasso.len() >= 3
                    && distance_points(self.transform.to_view(self.overlay.lasso[0]), point) <= HIT_RADIUS_POINTS;

                if closes {
                    self.finish_lasso(reply);
                } else {
                    if self.overlay.lasso.is_empty() {
                        self.overlay.lasso_mode = Some(Self::lasso_mode_of(self.modifiers));
                    }

                    self.overlay.lasso.push(pixel);
                    self.overlay.lasso_dragged = false;
                }

                return;
            }
            None => {}
        }

        self.close_on_release = false;
        if clicks == 2
            && let Some(index) = self.hit_anchor(point)
        {
            self.toggle_smooth(target, index, reply);
            return;
        }
        if let Some((index, out)) = self.hit_handle(point) {
            self.gesture = Some(CanvasGesture::Handle { index, out, gesture: self.new_gesture() });
            return;
        }
        if let Some(index) = self.hit_anchor(point) {
            let points = self.outline_points();
            let grab = pixel.minus(points[index].anchor);
            let closed = self.snapshot.outline.as_ref().is_some_and(|outline| outline.closed);

            self.close_on_release = index == 0 && !closed && points.len() >= 3;
            self.overlay.selected_point = Some(index);
            self.gesture = Some(CanvasGesture::Anchor { index, grab, gesture: self.new_gesture() });

            return;
        }

        let gesture = self.new_gesture();

        match self.snapshot.outline.as_ref().map(|outline| (outline.closed, outline.points.len())) {
            None | Some((false, _)) if self.modifiers.option => {
                let index = self.snapshot.outline.as_ref().map_or(0, |outline| outline.points.len());

                run_command(reply, &ReferenceCommand::InsertSnappedPoint { target, index, at: pixel });
                self.overlay.selected_point = Some(index);
            }
            None => {
                run_command(reply, &ReferenceCommand::StartOutline { target, at: pixel, gesture });
                self.overlay.selected_point = Some(0);
                self.gesture = Some(CanvasGesture::NewPoint { index: 0, gesture });
            }
            Some((false, count)) if self.state.traces_magnetically && count > 0 => {
                let from = self.outline_points()[count - 1].anchor;

                run_command(reply, &ReferenceCommand::MagneticSegment { target, from, to: pixel });
                self.overlay.selected_point = None;
            }
            Some((false, count)) => {
                run_command(reply, &ReferenceCommand::InsertPoint { target, index: count, at: pixel, gesture });
                self.overlay.selected_point = Some(count);
                self.gesture = Some(CanvasGesture::NewPoint { index: count, gesture });
            }
            Some((true, _)) => match self.hit_segment(point) {
                Some((index, insertion)) => {
                    run_command(reply, &ReferenceCommand::InsertPoint { target, index, at: insertion, gesture });
                    self.overlay.selected_point = Some(index);
                    self.gesture = Some(CanvasGesture::Anchor { index, grab: pixel.minus(insertion), gesture });
                }
                None => {
                    self.overlay.selected_point = None;
                    self.gesture = Some(CanvasGesture::Pan { last: point });
                }
            },
        }
    }

    fn toggle_smooth(&mut self, target: OutlineTarget, index: usize, reply: &mut RegionReply) {
        let points = self.outline_points();
        let count = points.len();
        let current = points[index];
        let toggled = if current.is_corner() && count >= 2 {
            let previous = points[(index + count - 1) % count].anchor;
            let next = points[(index + 1) % count].anchor;

            OutlinePoint::smooth(current.anchor, next.minus(previous).scaled(1.0 / 6.0))
        } else {
            OutlinePoint::corner(current.anchor)
        };
        let gesture = self.new_gesture();

        self.overlay.selected_point = Some(index);
        run_command(reply, &ReferenceCommand::SetPoint { target, index, point: toggled, gesture });
    }

    pub fn finish_lasso(&mut self, reply: &mut RegionReply) {
        let Some(target) = self.outline_target() else { return };
        if self.overlay.lasso.len() < 3 {
            return;
        }

        let lasso = std::mem::take(&mut self.overlay.lasso);
        let mode = self.overlay.lasso_mode.take().unwrap_or(Self::lasso_mode_of(self.modifiers));

        self.overlay.lasso_dragged = false;
        self.state.outline_select = None;
        run_command(reply, &ReferenceCommand::EditCutout { target, mode, lasso });
    }

    fn press_align(&mut self, point: RegionPoint) {
        let Some(reference) = self.active_reference() else { return };
        let Some(guides) = guides_of(&reference, self.snapshot.aligned_height_metres) else { return };

        let y_of = |pixel_y: f32| self.transform.to_view(PixelPoint::new(0.0, pixel_y)).y;
        let x_of = |pixel_x: f32| self.transform.to_view(PixelPoint::new(pixel_x, 0.0)).x;
        let candidates = [
            (Guide::Top, (point.y - y_of(guides.top)).abs()),
            (Guide::Bottom, (point.y - y_of(guides.bottom)).abs()),
            (Guide::Centre, (point.x - x_of(guides.center)).abs()),
        ];
        let which = candidates
            .into_iter()
            .filter(|(_, distance)| *distance <= GUIDE_REACH_POINTS)
            .min_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(which, _)| which);

        if let Some(which) = which {
            self.gesture = Some(CanvasGesture::Guide { which, gesture: self.new_gesture() });
        }
    }

    fn press_rig(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        let Some(reference) = self.state.active_reference else { return };
        if !self.snapshot.has_skeleton {
            return;
        }

        if self.state.measuring_widths {
            self.measure_edge(point, reference, reply);
            return;
        }
        if let Some(name) = self.hit_joint(point) {
            let mark = self.snapshot.joint(&name).and_then(|joint| joint.mark).unwrap_or_default();
            let grab = self.transform.to_pixels(point).minus(mark);

            self.state.active_joint = Some(name.clone());
            self.gesture = Some(CanvasGesture::Joint { name, grab, gesture: self.new_gesture(), dragged: false });

            return;
        }

        let unplaced_active =
            self.state.active_joint.clone().filter(|name| self.snapshot.joint(name).is_none_or(|joint| !joint.placed));

        match unplaced_active {
            Some(joint) => {
                let at = self.snapped(self.transform.to_pixels(point));

                self.place_joint(reference, joint, at, reply);
            }
            None => {
                self.state.active_joint = None;
                self.gesture = None;
            }
        }
    }

    fn place_joint(&mut self, reference: u64, joint: String, at: PixelPoint, reply: &mut RegionReply) {
        let requested =
            self.snapshot.next_joint.as_ref().is_some_and(|next| next.joint == joint && next.reference == reference);
        let gesture = self.new_gesture();

        run_command(reply, &ReferenceCommand::SetJointMark { reference, joint, at: Some(at), gesture });
        self.shows_next_joint_on_adopt = requested;
    }

    fn measure_edge(&mut self, point: RegionPoint, reference: u64, reply: &mut RegionReply) {
        if self.overlay.first_edge.is_none()
            && let Some(joint) = self.hit_joint(point)
        {
            self.state.active_joint = Some(joint);
            return;
        }

        let Some(joint) = self.state.active_joint.clone() else {
            self.state.active_joint = self.next_joint_to_measure(None);
            return;
        };

        let near_edge = self
            .snapshot
            .suggested_edges
            .into_iter()
            .flatten()
            .map(|edge| (edge, distance_points(self.transform.to_view(edge), point)))
            .filter(|(_, distance)| *distance <= HIT_RADIUS_POINTS * 2.0)
            .min_by(|first, second| first.1.total_cmp(&second.1))
            .map(|(edge, _)| edge);
        let edge = near_edge.unwrap_or_else(|| self.snapped(self.transform.to_pixels(point)));

        match self.overlay.first_edge.take() {
            Some(first) => {
                let gesture = self.new_gesture();

                run_command(
                    reply,
                    &ReferenceCommand::SetJointWidth { reference, joint: joint.clone(), first, second: edge, gesture },
                );
                self.state.active_joint = self.next_joint_to_measure(Some(&joint));
            }
            None => self.overlay.first_edge = Some(edge),
        }
    }

    fn press_net(&mut self, point: RegionPoint) {
        match self.hit_cage_handle(point) {
            Some(handle) => {
                self.state.active_bone = Some(handle.bone.clone());
                self.gesture = Some(CanvasGesture::Cage { handle, gesture: self.new_gesture() });
            }
            None => {
                self.state.active_bone = self.hit_bone(point);
                self.gesture = None;
            }
        }
    }

    pub fn drag_canvas(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        if self.state.mode == RIG_MODE {
            self.overlay.hovered_joint = self.hit_joint(point);
        }
        if !self.pointer_down {
            return;
        }

        let raw = self.transform.to_pixels(point);

        self.drag_selection(raw);

        let Some(gesture) = self.gesture.clone() else { return };

        match gesture {
            CanvasGesture::Pan { last } => {
                self.gesture = Some(CanvasGesture::Pan { last: point });
                self.pan_canvas(point.x - last.x, point.y - last.y, reply);
            }
            CanvasGesture::Anchor { index, grab, gesture } => {
                let Some((target, current)) = self.outline_target().zip(self.outline_points().get(index).copied())
                else {
                    return;
                };

                let moved = OutlinePoint { anchor: self.snapped(raw).minus(grab), ..current };

                self.close_on_release = false;
                run_command(reply, &ReferenceCommand::SetPoint { target, index, point: moved, gesture });
            }
            CanvasGesture::Handle { index, out, gesture } => {
                let Some((target, current)) = self.outline_target().zip(self.outline_points().get(index).copied())
                else {
                    return;
                };

                let handle = raw.minus(current.anchor);
                let mirrors = current.mirrored && !self.modifiers.option;
                let mut edited = current;

                if out {
                    edited.handle_out = handle;
                    if mirrors {
                        edited.handle_in = handle.scaled(-1.0);
                    }
                } else {
                    edited.handle_in = handle;
                    if mirrors {
                        edited.handle_out = handle.scaled(-1.0);
                    }
                }

                run_command(reply, &ReferenceCommand::SetPoint { target, index, point: edited, gesture });
            }
            CanvasGesture::NewPoint { index, gesture } => {
                let Some((target, current)) = self.outline_target().zip(self.outline_points().get(index).copied())
                else {
                    return;
                };

                let out = raw.minus(current.anchor);

                if out.length() * self.transform.zoom > NEW_HANDLE_POINTS {
                    let point = OutlinePoint::smooth(current.anchor, out);

                    run_command(reply, &ReferenceCommand::SetPoint { target, index, point, gesture });
                }
            }
            CanvasGesture::Guide { which, gesture } => self.drag_guide(which, raw, gesture, reply),
            CanvasGesture::Joint { name, grab, gesture, .. } => {
                let Some(reference) = self.state.active_reference else { return };

                let at = self.snapped(raw.minus(grab));

                self.gesture = Some(CanvasGesture::Joint { name: name.clone(), grab, gesture, dragged: true });
                self.overlay.dragging_joint = Some(name.clone());
                run_command(reply, &ReferenceCommand::SetJointMark { reference, joint: name, at: Some(at), gesture });
            }
            CanvasGesture::Cage { handle, gesture } => {
                let Some(reference) = self.state.active_reference else { return };

                let at = self.snapped(raw);

                self.overlay.dragging_handle = Some(CageHandleShown { at, ..handle.clone() });
                run_command(
                    reply,
                    &ReferenceCommand::MoveCageHandle {
                        reference,
                        bone: handle.bone.clone(),
                        ring: handle.ring,
                        side: handle.side.clone(),
                        at,
                        gesture,
                    },
                );
            }
        }
    }

    fn drag_selection(&mut self, raw: PixelPoint) {
        if let Some((start, _)) = self.overlay.box_corners {
            self.overlay.box_corners = Some((start, raw));
        }
        if self.state.outline_select == Some(OutlineSelect::Lasso)
            && let Some(last) = self.overlay.lasso.last().copied()
            && raw.minus(last).length() * self.transform.zoom > LASSO_STEP_POINTS
        {
            self.overlay.lasso.push(raw);
            self.overlay.lasso_dragged = true;
        }
    }

    fn drag_guide(&mut self, which: Guide, raw: PixelPoint, gesture: u64, reply: &mut RegionReply) {
        let Some(reference) = self.active_reference() else { return };
        let Some(mut guides) = guides_of(&reference, self.snapshot.aligned_height_metres) else { return };

        match which {
            Guide::Top => guides.top = raw.y.min(guides.bottom - GUIDE_GAP_PIXELS),
            Guide::Bottom => guides.bottom = raw.y.max(guides.top + GUIDE_GAP_PIXELS),
            Guide::Centre => guides.center = raw.x,
        }

        run_command(reply, &ReferenceCommand::Align { reference: reference.id, guides, gesture });
    }

    pub fn release_canvas(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        if self.state.outline_select == Some(OutlineSelect::Lasso)
            && self.overlay.lasso_dragged
            && self.overlay.lasso.len() >= 3
        {
            self.finish_lasso(reply);
            self.gesture = None;

            return;
        }
        if let Some((start, end)) = self.overlay.box_corners.take() {
            let end = if self.canvas_rect().contains(point) { self.transform.to_pixels(point) } else { end };

            if (start.x - end.x).abs() > BOX_SMALLEST_PIXELS
                && (start.y - end.y).abs() > BOX_SMALLEST_PIXELS
                && let Some(target) = self.outline_target()
            {
                let corner = PixelPoint::new(start.x.min(end.x), start.y.min(end.y));
                let opposite = PixelPoint::new(start.x.max(end.x), start.y.max(end.y));

                self.state.outline_select = None;
                run_command(reply, &ReferenceCommand::AutoOutlineBox { target, corner, opposite });
            }

            self.forget_layout();
            reply.redraw = true;

            return;
        }
        if std::mem::take(&mut self.close_on_release)
            && let Some(target) = self.outline_target()
        {
            let gesture = self.new_gesture();

            run_command(reply, &ReferenceCommand::CloseOutline { target, gesture });
        }
        if let Some(CanvasGesture::Joint { name, dragged, .. }) = self.gesture.clone() {
            self.release_joint(name, dragged, reply);
        }

        self.gesture = None;
        self.overlay.dragging_joint = None;
        self.overlay.dragging_handle = None;
        self.forget_layout();
        reply.redraw = true;
    }

    fn release_joint(&mut self, name: String, dragged: bool, reply: &mut RegionReply) {
        let Some(reference) = self.state.active_reference else { return };
        let Some(joint) = self.snapshot.joint(&name).cloned() else { return };
        let Some(mark) = joint.mark else { return };

        let requested = self.snapshot.next_joint.as_ref().is_some_and(|next| next.joint == name);

        if dragged && requested {
            self.shows_next_joint_on_adopt = true;
        } else if !dragged && !joint.placed {
            self.place_joint(reference, name, mark, reply);
        }
    }

    pub fn press_canvas_key(&mut self, key: &str, shift: bool, reply: &mut RegionReply) -> bool {
        match self.state.mode.as_str() {
            CUT_OUT_MODE => self.press_cut_out_key(key, reply),
            RIG_MODE => self.press_rig_key(key, shift, reply),
            NET_MODE if key == "escape" => {
                self.state.active_bone = None;
                true
            }
            _ => false,
        }
    }

    fn press_cut_out_key(&mut self, key: &str, reply: &mut RegionReply) -> bool {
        let Some(target) = self.outline_target() else { return false };

        if self.state.outline_select.is_some() {
            match key {
                "return" | "enter" => self.finish_lasso(reply),
                "escape" => {
                    self.overlay.lasso.clear();
                    self.overlay.box_corners = None;
                    self.state.outline_select = None;
                }
                _ => return false,
            }

            return true;
        }

        match key {
            "delete" | "forward_delete" => {
                if let Some(index) = self.overlay.selected_point.take()
                    && self.snapshot.outline.is_some()
                {
                    let gesture = self.new_gesture();

                    run_command(reply, &ReferenceCommand::RemovePoint { target, index, gesture });
                }
            }
            "return" | "enter" => {
                if self.snapshot.outline.as_ref().is_some_and(|outline| !outline.closed && outline.points.len() >= 3) {
                    let gesture = self.new_gesture();

                    run_command(reply, &ReferenceCommand::CloseOutline { target, gesture });
                }
            }
            "escape" => self.overlay.selected_point = None,
            _ => return false,
        }

        true
    }

    fn press_rig_key(&mut self, key: &str, shift: bool, reply: &mut RegionReply) -> bool {
        let Some(reference) = self.state.active_reference else { return false };

        let active = self.state.active_joint.clone();
        let mark = active.as_deref().and_then(|name| self.snapshot.joint(name)).and_then(|joint| joint.mark);
        let step = if shift { 10.0 } else { 1.0 };

        match (key, active, mark) {
            ("delete" | "forward_delete", Some(joint), Some(_)) => {
                let gesture = self.new_gesture();

                run_command(reply, &ReferenceCommand::SetJointMark { reference, joint, at: None, gesture });
            }
            ("escape", _, _) => {
                if self.overlay.first_edge.take().is_none() {
                    self.state.active_joint = None;
                }
            }
            ("left" | "right" | "up" | "down", Some(joint), Some(at)) => {
                let nudge = match key {
                    "left" => PixelPoint::new(-step, 0.0),
                    "right" => PixelPoint::new(step, 0.0),
                    "down" => PixelPoint::new(0.0, step),
                    _ => PixelPoint::new(0.0, -step),
                };
                let gesture = self.new_gesture();

                run_command(
                    reply,
                    &ReferenceCommand::SetJointMark { reference, joint, at: Some(at.plus(nudge)), gesture },
                );
            }
            _ => return false,
        }

        true
    }
}
