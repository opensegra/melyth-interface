use melyth_action_values::document::reference::ReferenceId;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::PictureMask;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::reference_editor::reference_colours::{
    ACCENT, CANVAS, GRID_LABEL, GRID_LABEL_BACK, GRID_MAJOR, GRID_MINOR, GRID_ORIGIN, LABEL_BACK, LASSO_ADD,
    LASSO_SUBTRACT, LOUPE_BACK, OTHER_OUTLINE, PLACED_JOINT_RING, SECONDARY_LABEL, SHADOW, SUGGESTED_WIDTH,
    TEXT_DIMMED, TEXT_STRONG, TRACE, TRANSPARENT, UNPLACED_JOINT, WHITE, joint_colour, with_alpha,
};
use crate::reference_editor::reference_painter::{PILL_TEXT_POINTS, ReferencePainter};
use crate::reference_editor::reference_snapshot::{
    CageHandleShown, GridShown, GuidesShown, JointShown, OutlineShown, PixelPoint, ReferenceEditorSnapshot,
    ReferenceShown,
};
use crate::reference_editor::reference_view_state::{
    ALIGN_MODE, CUT_OUT_MODE, NET_MODE, OutlineSelect, RIG_MODE, ReferenceViewState,
};
use crate::reference_editor::reference_view_transform::{
    HIT_RADIUS_POINTS, ReferenceViewTransform, distance_points, segment_point, snapped_to_grid,
};
use melyth_action_values::rigging::view_choices::CutoutMode;

const MAJOR_EVERY: i64 = 4;
const CURVE_STEPS: usize = 24;
const ANCHOR_RADIUS_POINTS: f32 = 4.5;
const LOUPE_RADIUS_POINTS: f32 = 78.0;
const LOUPE_SCALE: f32 = 4.0;
const CUTOUT_EDGE: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.35);
const FADED_BACKGROUND: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.2);

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasOverlay {
    pub selected_point: Option<usize>,
    pub lasso: Vec<PixelPoint>,
    pub lasso_dragged: bool,
    pub lasso_mode: Option<CutoutMode>,
    pub box_corners: Option<(PixelPoint, PixelPoint)>,
    pub dragging_point: bool,
    pub dragging_joint: Option<String>,
    pub dragging_handle: Option<CageHandleShown>,
    pub first_edge: Option<PixelPoint>,
    pub hovered_joint: Option<String>,
}

pub struct CanvasLook<'look> {
    pub canvas: PointRect,
    pub transform: ReferenceViewTransform,
    pub snapshot: &'look ReferenceEditorSnapshot,
    pub state: &'look ReferenceViewState,
    pub hover: Option<RegionPoint>,
    pub off_grid: bool,
    pub shift_held: bool,
    pub option_held: bool,
    pub overlay: &'look CanvasOverlay,
}

pub fn outline_view_points(transform: &ReferenceViewTransform, outline: &OutlineShown) -> Vec<RegionPoint> {
    let count = outline.points.len();
    let segments = if outline.closed { count } else { count.saturating_sub(1) };
    let mut points = Vec::with_capacity(segments * CURVE_STEPS + 1);

    if let Some(first) = outline.points.first() {
        points.push(transform.to_view(first.anchor));
    }

    for index in 0..segments {
        let start = &outline.points[index];
        let end = &outline.points[(index + 1) % count];

        points.extend(
            (1..=CURVE_STEPS)
                .map(|step| transform.to_view(segment_point(start, end, step as f32 / CURVE_STEPS as f32))),
        );
    }

    points
}

pub fn guides_of(reference: &ReferenceShown, aligned_height_metres: Option<f32>) -> Option<GuidesShown> {
    if reference.top_or_bottom {
        return None;
    }

    Some(reference.guides.unwrap_or(GuidesShown {
        top: 0.0,
        bottom: reference.height_pixels,
        center: reference.width_pixels / 2.0,
        height_metres: aligned_height_metres.unwrap_or(1.0),
    }))
}

fn lasso_tint(mode: CutoutMode) -> Rgba {
    match mode {
        CutoutMode::Add => LASSO_ADD,
        CutoutMode::Subtract => LASSO_SUBTRACT,
        CutoutMode::Replace => ACCENT,
    }
}

impl CanvasLook<'_> {
    fn reference(&self) -> Option<&ReferenceShown> {
        self.state.active_reference.and_then(|id| self.snapshot.reference(ReferenceId(id)))
    }

    fn view(&self, pixel: PixelPoint) -> RegionPoint {
        self.transform.to_view(pixel)
    }

    fn push_message(&self, painter: &mut ReferencePainter<'_>, title: &str, detail: &str) {
        let width = self.canvas.width - 40.0;
        let middle = self.canvas.y + self.canvas.height / 2.0;

        for (line, (text, size, colour)) in
            [(title, PILL_TEXT_POINTS, TEXT_STRONG), (detail, widget_text_points(), TEXT_DIMMED)]
                .into_iter()
                .enumerate()
        {
            let measured = painter.measure(text, size).min(width);
            let left = self.canvas.x + (self.canvas.width - measured) / 2.0;

            painter.push_text(left, middle + line as f32 * 20.0, text, size, colour, width);
        }
    }

    fn push_picture(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown, alpha: f32) {
        let rect = self.transform.image_rect(reference.width_pixels, reference.height_pixels);

        painter.push_picture(rect, reference.picture, alpha);
    }

    fn push_cutout_picture(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown) {
        let rect = self.transform.image_rect(reference.width_pixels, reference.height_pixels);
        let closed: Vec<Vec<RegionPoint>> = self
            .snapshot
            .cutouts
            .iter()
            .filter(|cutout| cutout.closed && cutout.points.len() > 2)
            .map(|cutout| outline_view_points(&self.transform, cutout))
            .collect();

        if closed.is_empty() {
            self.push_picture(painter, reference, 1.0);
        }

        for (index, points) in closed.iter().enumerate() {
            let outside = (index == 0).then_some(FADED_BACKGROUND);
            let mut mask = points.clone();

            if mask.len() > 1 && mask.first() == mask.last() {
                mask.pop();
            }

            painter.push_masked_picture(rect, reference.picture, PictureMask::Polygon(mask), outside);
        }

        for points in &closed {
            painter.push_polyline(points, 1.0, CUTOUT_EDGE);
        }
    }

    fn push_grid(&self, painter: &mut ReferencePainter<'_>, grid: &GridShown) {
        let on_screen = grid.spacing_pixels * self.transform.zoom;
        let stride = if on_screen >= 6.0 { 1 } else { MAJOR_EVERY };
        if on_screen * (stride as f32) < 6.0 {
            return;
        }

        let image = self.transform.image_rect(grid.width_pixels, grid.height_pixels);
        let style = |index: i64| match index {
            0 => (GRID_ORIGIN, 1.0),
            index if index % MAJOR_EVERY == 0 => (GRID_MAJOR, 1.0),
            _ => (GRID_MINOR, 0.5),
        };

        painter.push_clip(image);
        for line in grid.columns.iter().filter(|line| line.index % stride == 0) {
            let (colour, width) = style(line.index);

            painter.push_line(
                self.view(PixelPoint::new(line.position_pixels, 0.0)),
                self.view(PixelPoint::new(line.position_pixels, grid.height_pixels)),
                width,
                colour,
            );
        }

        for line in grid.rows.iter().filter(|line| line.index % stride == 0) {
            let (colour, width) = style(line.index);

            painter.push_line(
                self.view(PixelPoint::new(0.0, line.position_pixels)),
                self.view(PixelPoint::new(grid.width_pixels, line.position_pixels)),
                width,
                colour,
            );
        }

        for line in grid.rows.iter().filter(|line| line.index % MAJOR_EVERY == 0) {
            let label = line.index.to_string();
            let start = self.view(PixelPoint::new(0.0, line.position_pixels));
            let width = painter.measure(&label, 10.0);
            let pill = PointRect::new(start.x.max(self.canvas.x) + 3.0, start.y - 8.0, width + 6.0, 16.0);

            painter.push_box(pill, 3.0, GRID_LABEL_BACK, TRANSPARENT);
            painter.push_text_in_box(
                PointRect::new(pill.x + 3.0, pill.y, width + 1.0, pill.height),
                &label,
                10.0,
                GRID_LABEL,
            );
        }

        painter.pop_clip();

        if self.state.snaps_to_grid
            && !self.off_grid
            && let Some(hover) = self.hover
            && let Some(snap) =
                snapped_to_grid(grid, self.transform.to_pixels(hover), HIT_RADIUS_POINTS / self.transform.zoom)
        {
            painter.push_disc(self.view(snap), 4.0, TRANSPARENT, ACCENT);
        }
    }

    fn push_loupe(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown, at: PixelPoint, ring: Rgba) {
        let radius = LOUPE_RADIUS_POINTS;
        let left = self.view(at).x > self.canvas.x + self.canvas.width / 2.0;
        let centre = RegionPoint {
            x: if left { self.canvas.x + radius + 14.0 } else { self.canvas.max_x() - radius - 14.0 },
            y: self.canvas.y + radius + 14.0,
        };
        let scale = self.transform.zoom * LOUPE_SCALE;
        let square = PointRect::new(centre.x - radius, centre.y - radius, 2.0 * radius, 2.0 * radius);
        let picture = PointRect::new(
            centre.x - at.x * scale,
            centre.y - at.y * scale,
            reference.width_pixels * scale,
            reference.height_pixels * scale,
        );

        painter.push_disc(centre, radius, LOUPE_BACK, TRANSPARENT);
        painter.push_clip(square);
        painter.push_masked_picture(
            picture,
            reference.picture,
            PictureMask::Circle { centre, radius_points: radius },
            None,
        );
        painter.push_disc(centre, 9.0, TRANSPARENT, ring);
        painter.push_line(
            RegionPoint { x: centre.x - 12.0, y: centre.y },
            RegionPoint { x: centre.x + 12.0, y: centre.y },
            1.0,
            WHITE,
        );
        painter.push_line(
            RegionPoint { x: centre.x, y: centre.y - 12.0 },
            RegionPoint { x: centre.x, y: centre.y + 12.0 },
            1.0,
            WHITE,
        );
        painter.pop_clip();
        painter.push_disc(centre, radius, TRANSPARENT, ACCENT);
    }

    fn push_cut_out(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown) {
        let Some(part) = &self.snapshot.part else {
            self.push_message(painter, "No Part", "Add a part with Add ▸ Part in the 3D view, then trace it here.");
            return;
        };
        if !part.is_mesh {
            self.push_message(
                painter,
                "Not a Mesh",
                &format!("{} is an object without a surface. Select a mesh part to trace it.", part.name),
            );
            return;
        }

        if reference.background_hidden {
            self.push_cutout_picture(painter, reference);
        } else {
            self.push_picture(painter, reference, 1.0);
        }

        if let Some(grid) = self.snapshot.grid.as_ref().filter(|_| self.state.shows_grid) {
            self.push_grid(painter, grid);
        }

        for other in self.snapshot.other_outlines.iter().filter(|other| !other.points.is_empty()) {
            painter.push_polyline(&outline_view_points(&self.transform, other), 1.25, OTHER_OUTLINE);
        }

        if self.state.outline_select.is_some() {
            self.push_selecting(painter);
        }

        self.push_outline(painter);
    }

    fn preview_lasso_mode(&self) -> CutoutMode {
        match (self.overlay.lasso_mode, self.shift_held, self.option_held) {
            (Some(mode), _, _) => mode,
            (None, true, _) => CutoutMode::Add,
            (None, false, true) => CutoutMode::Subtract,
            (None, false, false) => CutoutMode::Replace,
        }
    }

    fn push_selecting(&self, painter: &mut ReferencePainter<'_>) {
        let overlay = self.overlay;
        let mode = self.preview_lasso_mode();
        let tint = lasso_tint(mode);

        if !overlay.lasso.is_empty() {
            let mut points: Vec<RegionPoint> = overlay.lasso.iter().map(|point| self.view(*point)).collect();

            if !overlay.lasso_dragged
                && let Some(hover) = self.hover
            {
                points.push(hover);
            }

            painter.push_dashed_polyline(&points, 2.0, tint);

            if !overlay.lasso_dragged {
                for point in &overlay.lasso {
                    painter.push_disc(self.view(*point), 3.0, tint, TRANSPARENT);
                }
            }
        }
        if let Some((start, end)) = overlay.box_corners {
            let (first, second) = (self.view(start), self.view(end));
            let rect = PointRect::new(
                first.x.min(second.x),
                first.y.min(second.y),
                (first.x - second.x).abs(),
                (first.y - second.y).abs(),
            );

            painter.push_box(rect, 0.0, with_alpha(ACCENT, 0.08), TRANSPARENT);
            painter.push_rect_outline(rect, 2.0, ACCENT, true);
        }

        let has_cutout = self.snapshot.outline.as_ref().is_some_and(|outline| outline.closed);
        let text = match (self.state.outline_select, mode, has_cutout) {
            (Some(OutlineSelect::Box), _, _) => "Drag a box around the subject",
            (_, CutoutMode::Add, true) => "Add to the cut-out — loop around what it missed",
            (_, CutoutMode::Subtract, true) => "Subtract from the cut-out — loop around what to remove",
            (_, _, true) => "Draw a loop around the subject — hold ⇧ to add to the cut-out, ⌥ to subtract",
            (_, _, false) => "Draw a loop around the subject — drag, or click points and press Return",
        };

        painter.push_pill(self.canvas, text);
    }

    fn push_outline(&self, painter: &mut ReferencePainter<'_>) {
        let Some(outline) = self.snapshot.outline.as_ref().filter(|outline| !outline.points.is_empty()) else { return };

        painter.push_polyline(&outline_view_points(&self.transform, outline), 2.0, TRACE);

        if !outline.closed
            && !self.overlay.dragging_point
            && let (Some(hover), Some(last)) = (self.hover, outline.points.last())
        {
            painter.push_dashed_line(self.view(last.anchor), hover, 1.0, with_alpha(TRACE, 0.6));
            if outline.points.len() >= 3
                && distance_points(self.view(outline.points[0].anchor), hover) <= HIT_RADIUS_POINTS
            {
                painter.push_disc(self.view(outline.points[0].anchor), 9.0, TRANSPARENT, ACCENT);
            }
        }
        if let Some(point) =
            self.overlay.selected_point.and_then(|index| outline.points.get(index)).filter(|point| !point.is_corner())
        {
            for handle in [point.handle_in, point.handle_out] {
                let knob = self.view(point.anchor.plus(handle));

                painter.push_line(self.view(point.anchor), knob, 1.0, ACCENT);
                painter.push_disc(knob, 3.5, ACCENT, TRANSPARENT);
            }
        }

        for (index, point) in outline.points.iter().enumerate() {
            let centre = self.view(point.anchor);
            let fill = if Some(index) == self.overlay.selected_point { TRACE } else { WHITE };

            if point.is_corner() {
                painter.push_square(centre, ANCHOR_RADIUS_POINTS, fill, TRACE);
            } else {
                painter.push_disc(centre, ANCHOR_RADIUS_POINTS, fill, TRACE);
            }
        }
    }

    fn push_align(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown) {
        let Some(guides) = guides_of(reference, self.snapshot.aligned_height_metres) else { return };

        let rect = self.transform.image_rect(reference.width_pixels, reference.height_pixels);
        let colour = if reference.guides.is_none() { SECONDARY_LABEL } else { ACCENT };
        let y_of = |pixel_y: f32| self.view(PixelPoint::new(0.0, pixel_y)).y;
        let x_of = |pixel_x: f32| self.view(PixelPoint::new(pixel_x, 0.0)).x;

        painter.push_picture(rect, reference.picture, if reference.guides.is_none() { 0.7 } else { 1.0 });
        for (label, row) in [("Top", guides.top), ("Ground", guides.bottom)] {
            let y = y_of(row);

            painter.push_line(
                RegionPoint { x: rect.x - 12.0, y },
                RegionPoint { x: rect.max_x() + 12.0, y },
                2.0,
                colour,
            );
            painter.push_badge(RegionPoint { x: rect.x - 12.0, y }, label, colour);
        }

        let centre_x = x_of(guides.center);

        painter.push_dashed_line(
            RegionPoint { x: centre_x, y: y_of(guides.top) - 12.0 },
            RegionPoint { x: centre_x, y: y_of(guides.bottom) + 12.0 },
            1.5,
            colour,
        );
        painter.push_badge(
            RegionPoint { x: centre_x + 8.0, y: (y_of(guides.top) + y_of(guides.bottom)) / 2.0 },
            &format!("{:.2} m", guides.height_metres),
            colour,
        );
    }

    fn push_width_bar(&self, painter: &mut ReferencePainter<'_>, start: RegionPoint, end: RegionPoint, colour: Rgba) {
        let (along_x, along_y) = (end.x - start.x, end.y - start.y);
        let length = along_x.hypot(along_y).max(1.0);
        let (tick_x, tick_y) = (-along_y / length * HIT_RADIUS_POINTS, along_x / length * HIT_RADIUS_POINTS);

        for (width, tint) in [(4.0, SHADOW), (2.0, colour)] {
            painter.push_line(start, end, width, tint);
            for point in [start, end] {
                painter.push_line(
                    RegionPoint { x: point.x - tick_x, y: point.y - tick_y },
                    RegionPoint { x: point.x + tick_x, y: point.y + tick_y },
                    width,
                    tint,
                );
            }
        }
    }

    fn push_joint_label(&self, painter: &mut ReferencePainter<'_>, text: &str, at: RegionPoint) {
        let width = painter.measure(text, widget_text_points());
        let rect = PointRect::new(at.x + 10.0, at.y - 8.5, width + 10.0, 17.0);

        painter.push_box(rect, 4.0, LABEL_BACK, TRANSPARENT);
        painter.push_text_in_box(
            PointRect::new(rect.x + 5.0, rect.y, width + 1.0, rect.height),
            text,
            widget_text_points(),
            WHITE,
        );
    }

    fn push_joint(&self, painter: &mut ReferencePainter<'_>, joint: &JointShown, at: PixelPoint) {
        let centre = self.view(at);
        let active = self.state.active_joint.as_deref() == Some(joint.name.as_str());
        let hovered = self.overlay.hovered_joint.as_deref() == Some(joint.name.as_str());
        let radius = if active {
            7.0
        } else if hovered {
            6.0
        } else {
            4.5
        };
        let colour = joint_colour(joint.side);
        let fill = if joint.placed { colour } else { UNPLACED_JOINT };
        let ring = match (active, joint.placed) {
            (true, _) => ACCENT,
            (false, true) => PLACED_JOINT_RING,
            (false, false) => colour,
        };

        painter.push_disc(centre, radius, fill, ring);
    }

    fn push_rig(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown) {
        self.push_cutout_picture(painter, reference);
        if let Some(grid) = self.snapshot.grid.as_ref().filter(|_| self.state.shows_grid) {
            self.push_grid(painter, grid);
        }
        if !self.snapshot.has_skeleton {
            painter.push_pill(self.canvas, "Add a skeleton in Properties, then drag its joints onto the person");
            return;
        }

        for joint in &self.snapshot.joints {
            let Some(parent) = joint.parent.as_deref().and_then(|parent| self.snapshot.joint(parent)) else { continue };
            let (Some(child_mark), Some(parent_mark)) = (joint.mark, parent.mark) else { continue };

            painter.push_line(self.view(child_mark), self.view(parent_mark), 5.0, SHADOW);
            painter.push_line(
                self.view(child_mark),
                self.view(parent_mark),
                2.5,
                with_alpha(joint_colour(joint.side), 0.9),
            );
        }

        for joint in &self.snapshot.joints {
            if let Some([first, second]) = joint.width {
                self.push_width_bar(painter, self.view(first), self.view(second), joint_colour(joint.side));
            }
        }

        if self.state.measuring_widths {
            if let Some([first, second]) = self.snapshot.suggested_edges {
                self.push_width_bar(painter, self.view(first), self.view(second), SUGGESTED_WIDTH);
            }
            if let Some(first) = self.overlay.first_edge {
                let start = self.view(first);

                self.push_width_bar(painter, start, self.hover.unwrap_or(start), ACCENT);
            }
        }

        for joint in &self.snapshot.joints {
            if let Some(mark) = joint.mark {
                self.push_joint(painter, joint, mark);
            }
        }

        if let Some(joint) = self.overlay.dragging_joint.as_deref().and_then(|name| self.snapshot.joint(name))
            && let Some(mark) = joint.mark
        {
            self.push_loupe(painter, reference, mark, joint_colour(joint.side));
        }

        self.push_rig_hint(painter, reference);
    }

    fn push_rig_hint(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown) {
        let active = self.state.active_joint.as_deref().and_then(|name| self.snapshot.joint(name));
        let hovered = self.overlay.hovered_joint.as_deref().and_then(|name| self.snapshot.joint(name));

        if self.state.measuring_widths {
            let text = match active {
                Some(joint) if self.overlay.first_edge.is_none() => {
                    format!("Click one edge of the body at the {}", joint.title.to_lowercase())
                }
                Some(joint) => format!("Now click the other edge at the {}", joint.title.to_lowercase()),
                None => "Every joint on this view has a width — click a joint to measure it again".to_owned(),
            };

            painter.push_pill(self.canvas, &text);

            return;
        }

        let requested = self.snapshot.next_joint.as_ref().filter(|next| {
            Some(next.joint.as_str()) == self.state.active_joint.as_deref()
                && next.reference == reference.id
                && hovered.is_none()
        });

        match (requested, hovered.or(active)) {
            (Some(next), _) => {
                painter.push_pill(self.canvas, &format!("{} — or click its ring if the guess is right", next.prompt))
            }
            (None, Some(joint)) if joint.mark.is_some() => {
                if let Some(mark) = joint.mark {
                    self.push_joint_label(painter, &joint.title, self.view(mark));
                }
            }
            (None, _) => match active {
                Some(joint) => painter.push_pill(
                    self.canvas,
                    &format!("Click where the {} is to mark it on this view", joint.title.to_lowercase()),
                ),
                None if self.snapshot.cutouts.is_empty() => painter.push_pill(
                    self.canvas,
                    "Cut this view out first (Cut Out) — joints are placed far more exactly without the background",
                ),
                None => {}
            },
        }
    }

    fn push_net(&self, painter: &mut ReferencePainter<'_>, reference: &ReferenceShown) {
        self.push_cutout_picture(painter, reference);
        if let Some(grid) = self.snapshot.grid.as_ref().filter(|_| self.state.shows_grid) {
            self.push_grid(painter, grid);
        }
        if !self.snapshot.has_skeleton {
            painter.push_pill(
                self.canvas,
                "Add a skeleton and measure its widths in Joints mode, then wrap the bones here",
            );
            return;
        }
        if self.snapshot.cage_handles.is_empty() {
            painter.push_pill(
                self.canvas,
                "Wrap in Net from the sidebar: each measured bone gets a cage to drag onto the body's edges",
            );
            return;
        }

        let mut bones: Vec<&str> = self.snapshot.cage_handles.iter().map(|handle| handle.bone.as_str()).collect();

        bones.sort_unstable();
        bones.dedup();
        for bone in bones {
            self.push_bone_net(painter, bone);
        }

        if let Some(handle) = &self.overlay.dragging_handle {
            let side = self.snapshot.joint(&handle.bone).map(|joint| joint.side).unwrap_or_default();

            self.push_loupe(painter, reference, handle.at, joint_colour(side));
        }
        if let Some(bone) = &self.state.active_bone {
            let title = self.snapshot.joint(bone).map_or_else(|| bone.clone(), |joint| joint.title.to_lowercase());

            painter.push_pill(self.canvas, &format!("Drag the {title} net's points onto the body's edges"));
        }
    }

    fn push_bone_net(&self, painter: &mut ReferencePainter<'_>, bone: &str) {
        let active = self.state.active_bone.as_deref() == Some(bone);
        let side = self.snapshot.joint(bone).map(|joint| joint.side).unwrap_or_default();
        let colour = with_alpha(joint_colour(side), if active { 1.0 } else { 0.55 });
        let width = if active { 2.5 } else { 1.5 };
        let handles: Vec<&CageHandleShown> =
            self.snapshot.cage_handles.iter().filter(|handle| handle.bone == bone).collect();
        let mut sides: Vec<&str> = handles.iter().map(|handle| handle.side.as_str()).collect();

        sides.sort_unstable();
        sides.dedup();
        for side_name in sides {
            let mut along: Vec<&&CageHandleShown> = handles.iter().filter(|handle| handle.side == side_name).collect();

            along.sort_by_key(|handle| handle.ring);
            painter.push_polyline(&along.iter().map(|handle| self.view(handle.at)).collect::<Vec<_>>(), width, colour);
        }

        let mut rings: Vec<usize> = handles.iter().map(|handle| handle.ring).collect();

        rings.sort_unstable();
        rings.dedup();
        for ring in rings {
            let pair: Vec<&&CageHandleShown> = handles.iter().filter(|handle| handle.ring == ring).collect();

            if let [first, second] = pair.as_slice() {
                painter.push_line(self.view(first.at), self.view(second.at), width, colour);
            }
        }

        if active {
            for handle in &handles {
                painter.push_square(self.view(handle.at), 3.5, WHITE, colour);
            }
        }
    }

    pub fn push_canvas(&self, painter: &mut ReferencePainter<'_>) {
        painter.push_box(self.canvas, 0.0, CANVAS, TRANSPARENT);
        painter.push_clip(self.canvas);

        match self.reference() {
            None => {
                self.push_message(painter, "No References", "Import a front and a side drawing to work on them here.")
            }
            Some(reference) => match self.state.mode.as_str() {
                CUT_OUT_MODE => self.push_cut_out(painter, reference),
                ALIGN_MODE => self.push_align(painter, reference),
                RIG_MODE => self.push_rig(painter, reference),
                NET_MODE => self.push_net(painter, reference),
                _ => self.push_picture(painter, reference, 1.0),
            },
        }

        painter.pop_clip();
    }
}
