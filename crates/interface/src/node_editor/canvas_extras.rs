use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::widget_identity::widget_id_of;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, PictureId, PictureMark};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::node_editor::backdrop_snapshot::{BackdropSnapshot, CompositorGizmoShape};
use crate::node_editor::canvas_gesture::SweepKind;
use crate::node_editor::node_editor_colours::{
    BOX_SELECT_EDGE, BOX_SELECT_FILL, CHECKER_DARK, CHECKER_LIGHT, PREVIEW_OUTLINE, TRANSPARENT, WIRE_INVALID, faded,
    muted_text, node_active_colour, node_selected_colour, node_text,
};
use crate::node_editor::node_editor_snapshot::{DrawnNode, WarningLevel, ZoneShape};
use crate::node_editor::node_metrics::PREVIEW_OUTLINE_VIEW_UNITS;
use crate::node_editor::node_painter::NodePainter;
use crate::node_editor::node_row_widgets::DETAILS_ZOOM_FLOOR;
use crate::node_editor::node_view::NodeView;
use crate::operations::node_editor_operator::{NodeEditorOperator, PathTool};
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::names::name_words::words_after;

pub const BACKDROP_FIT_PADDING_POINTS: f32 = 32.0;
const PREVIEW_PADDING: f32 = 3.0;
const CHECKER_SQUARE_POINTS: f32 = 8.0;
const CUT_PATH: Rgba = Rgba::new(1.0, 0.3, 0.3, 1.0);
const PATH_DASH_POINTS: f32 = 5.0;
const PATH_GAP_POINTS: f32 = 3.0;
const GIZMO_LINE: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.9);
const GIZMO_GRABBED: Rgba = Rgba::new(1.0, 0.8, 0.3, 1.0);
const CIRCLE_SEGMENTS: usize = 48;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackdropPlacement {
    pub image_rect: PointRect,
    pub width_pixels: f32,
    pub height_pixels: f32,
}

impl BackdropPlacement {
    pub fn of(
        backdrop: &BackdropSnapshot,
        canvas: PointRect,
        zoom: f32,
        offset: [f32; 2],
        pixels_per_point: f32,
    ) -> Self {
        let scale = pixels_per_point.max(1.0);
        let width = backdrop.width_pixels as f32 * zoom / scale;
        let height = backdrop.height_pixels as f32 * zoom / scale;
        let middle_x = canvas.x + 0.5 * canvas.width + offset[0] / scale;
        let middle_y = canvas.y + 0.5 * canvas.height - offset[1] / scale;

        Self {
            image_rect: PointRect::new(middle_x - 0.5 * width, middle_y - 0.5 * height, width, height),
            width_pixels: backdrop.width_pixels as f32,
            height_pixels: backdrop.height_pixels as f32,
        }
    }

    pub fn points_per_pixel(&self) -> f32 {
        self.image_rect.width.abs() / self.width_pixels.max(1.0)
    }

    fn points_per_row(&self) -> f32 {
        self.image_rect.height.abs() / self.height_pixels.max(1.0)
    }

    pub fn point(&self, pixel: [f32; 2]) -> RegionPoint {
        RegionPoint {
            x: self.image_rect.x + pixel[0] * self.points_per_pixel(),
            y: self.image_rect.max_y() - pixel[1] * self.points_per_row(),
        }
    }

    pub fn pixel(&self, point: RegionPoint) -> [f32; 2] {
        [
            (point.x - self.image_rect.x) / self.points_per_pixel().max(f32::EPSILON),
            (self.image_rect.max_y() - point.y) / self.points_per_row().max(f32::EPSILON),
        ]
    }
}

pub fn fitted_backdrop_zoom(backdrop: &BackdropSnapshot, canvas: PointRect, pixels_per_point: f32) -> f32 {
    let across = (canvas.width - BACKDROP_FIT_PADDING_POINTS) / (backdrop.width_pixels.max(1) as f32);
    let down = (canvas.height - BACKDROP_FIT_PADDING_POINTS) / (backdrop.height_pixels.max(1) as f32);

    (across.min(down) * pixels_per_point.max(1.0)).max(0.01)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SweepShape {
    pub kind: SweepKind,
    pub points: Vec<RegionPoint>,
}

fn dashed(points: &[RegionPoint]) -> Vec<(RegionPoint, RegionPoint)> {
    let mut pieces = Vec::new();
    let mut drawing = true;
    let mut left = PATH_DASH_POINTS;

    for pair in points.windows(2) {
        let (mut from, to) = (pair[0], pair[1]);
        let mut length = (to.x - from.x).hypot(to.y - from.y);

        while length > 0.0 {
            let step = left.min(length);
            let t = step / length;
            let next = RegionPoint { x: from.x + (to.x - from.x) * t, y: from.y + (to.y - from.y) * t };

            if drawing {
                pieces.push((from, next));
            }

            length -= step;
            left -= step;
            from = next;

            if left <= 0.0 {
                drawing = !drawing;
                left = if drawing { PATH_DASH_POINTS } else { PATH_GAP_POINTS };
            }
        }
    }

    pieces
}

impl NodePainter<'_> {
    pub fn paint_polygon_fill(&mut self, outline: &[RegionPoint], fill: Rgba) {
        if outline.len() < 3 {
            return;
        }

        let top = outline.iter().map(|point| point.y).fold(f32::MAX, f32::min);
        let bottom = outline.iter().map(|point| point.y).fold(f32::MIN, f32::max);
        let mut y = top.floor() + 0.5;

        while y < bottom {
            let mut crossings: Vec<f32> = Vec::new();

            for index in 0..outline.len() {
                let from = outline[index];
                let to = outline[(index + 1) % outline.len()];

                if (from.y <= y && to.y > y) || (to.y <= y && from.y > y) {
                    crossings.push(from.x + (y - from.y) / (to.y - from.y) * (to.x - from.x));
                }
            }

            crossings.sort_by(f32::total_cmp);
            for pair in crossings.as_chunks::<2>().0 {
                self.push_line(RegionPoint { x: pair[0], y }, RegionPoint { x: pair[1], y }, 1.0, fill);
            }

            y += 1.0;
        }
    }

    fn paint_outline(&mut self, outline: &[RegionPoint], width_points: f32, colour: Rgba, closed: bool) {
        for pair in outline.windows(2) {
            self.push_line(pair[0], pair[1], width_points, colour);
        }

        if closed && let (Some(first), Some(last)) = (outline.first(), outline.last()) {
            self.push_line(*last, *first, width_points, colour);
        }
    }

    pub fn paint_zones(&mut self, zones: &[ZoneShape], view: &NodeView) {
        let shapes: Vec<Vec<RegionPoint>> = zones
            .iter()
            .map(|zone| zone.outline.iter().map(|point| view.region_point(point[0], point[1])).collect())
            .collect();

        for (zone, outline) in zones.iter().zip(&shapes) {
            self.paint_polygon_fill(outline, zone.drawn_colour());
        }

        for (zone, outline) in zones.iter().zip(&shapes) {
            let stroke = if zone.invalid { WIRE_INVALID } else { Rgba { alpha: 1.0, ..zone.drawn_colour() } };
            self.paint_outline(outline, view.zoom.max(1.0), stroke, true);
        }
    }

    pub fn paint_picture(&mut self, rect: PointRect, picture: PictureId) {
        self.draw.push(DrawItem::Picture(PictureMark { rect, picture, tint: Rgba::new(1.0, 1.0, 1.0, 1.0) }));
    }

    pub fn paint_preview(&mut self, node: &DrawnNode, view: &NodeView) {
        let Some(picture) = node.preview.filter(|_| node.show_preview) else { return };

        let inner = node.rect.width - 4.0 * PREVIEW_PADDING;
        if inner <= 0.0 {
            return;
        }

        let rect = view.region_rect_of_band(
            node.rect.left + 2.0 * PREVIEW_PADDING,
            node.rect.top + inner + PREVIEW_PADDING,
            inner,
            inner,
        );

        let outline_width = PREVIEW_OUTLINE_VIEW_UNITS * view.zoom;
        let outlined = PointRect::new(
            rect.x - outline_width,
            rect.y - outline_width,
            rect.width + 2.0 * outline_width,
            rect.height + 2.0 * outline_width,
        );

        self.paint_alpha_checker(rect);
        self.paint_picture(rect, picture);
        self.push_rounded(
            outlined,
            self.metrics().preview_corner_radius_points() * view.zoom,
            TRANSPARENT,
            PREVIEW_OUTLINE,
        );
    }

    fn paint_alpha_checker(&mut self, rect: PointRect) {
        let side = CHECKER_SQUARE_POINTS;
        let columns = (rect.width / side).ceil().max(1.0) as usize;
        let rows = (rect.height / side).ceil().max(1.0) as usize;

        for row in 0..rows {
            for column in 0..columns {
                let x = rect.x + column as f32 * side;
                let y = rect.y + row as f32 * side;
                let square =
                    PointRect::new(x, y, side.min(rect.max_x() - x).max(0.0), side.min(rect.max_y() - y).max(0.0));
                let light = (row + column) % 2 == 0;

                self.push_flat_box(square, if light { CHECKER_LIGHT } else { CHECKER_DARK });
            }
        }
    }

    pub fn paint_preview_toggle(
        &mut self,
        node: &DrawnNode,
        rect: PointRect,
        header: PointRect,
        slot: usize,
        zoom: f32,
    ) {
        let icon = self.header_icon_rect(rect, header, slot, zoom);
        let toggle = icon;
        let operator = NodeEditorOperator::PreviewToggleOf { node: node.identifier };
        let control_id = operator.operator_id();

        self.push_icon(icon, if node.show_preview { "HIDE_OFF" } else { "HIDE_ON" }, node_text());
        self.push_hit(HitTarget {
            rect: toggle,
            widget: widget_id_of(&control_id),
            kind: WidgetKind::Toggle,
            control_id: control_id.clone(),
            tooltip: Some("Node Preview: show or hide this node's preview".to_owned()),
            action: HitAction::RunOperator { operation: operator.into() },
            enabled: true,
            ..HitTarget::default()
        });
    }

    pub fn paint_node_notes(&mut self, node: &DrawnNode, view: &NodeView, timings: bool, named_attributes: bool) {
        let row_height = self.metrics().row_height_points();
        let rect = view.region_rect(&node.rect);
        let size = widget_text_points() * view.zoom;
        let mut lines: Vec<String> = Vec::new();

        if timings && let Some(milliseconds) = node.timing_ms {
            lines.push(if milliseconds < 1.0 { "< 1 ms".to_owned() } else { format!("{milliseconds:.0} ms") });
        }
        if named_attributes && !node.named_attributes.is_empty() {
            lines.push(node.named_attributes.join(", "));
        }

        let line_height = row_height * view.zoom * 0.8;
        let count = lines.len() as f32;

        for (index, line) in lines.iter().enumerate() {
            let y = rect.y - line_height * (count - index as f32) - 0.5 * line_height;
            let line_rect = PointRect::new(rect.x - rect.width, y, 2.0 * rect.width, line_height);

            self.push_text(line, line_rect, size, TextAlignment::Right, muted_text());
        }

        let Some(level) = node.worst_warning else { return };

        let side = row_height * view.zoom * 0.6;
        let icon = PointRect::new(
            rect.max_x() - side - 4.0 * view.zoom,
            rect.y + 0.5 * (row_height * view.zoom - side),
            side,
            side,
        );
        let name = match level {
            WarningLevel::Error => "CANCEL",
            WarningLevel::Warning => "ERROR",
            WarningLevel::Info => "INFO",
        };

        self.push_icon(icon, name, node_text());
    }

    pub fn paint_reroute_label(&mut self, node: &DrawnNode, view: &NodeView, shows_auto: bool) {
        let text = if node.label.is_empty() {
            if shows_auto { node.auto_label.clone().unwrap_or_default() } else { String::new() }
        } else {
            node.label.clone()
        };
        let Some(socket) = node.sockets.first() else { return };
        if text.is_empty() || view.zoom <= DETAILS_ZOOM_FLOOR {
            return;
        }

        let centre = view.region_point(socket.tree_point[0], socket.tree_point[1]);
        let height = self.metrics().row_height_points() * view.zoom;
        let rect = PointRect::new(centre.x - 100.0 * view.zoom, centre.y - 1.25 * height, 200.0 * view.zoom, height);

        self.push_text(&text, rect, widget_text_points() * view.zoom, TextAlignment::Center, muted_text());
    }

    pub fn paint_sweep(&mut self, sweep: &SweepShape) {
        match sweep.kind {
            SweepKind::Box => {
                if let (Some(first), Some(last)) = (sweep.points.first(), sweep.points.last()) {
                    let rect = crate::node_editor::canvas_gesture::box_rect(*first, *last);
                    self.push_rounded(rect, 0.0, BOX_SELECT_FILL, BOX_SELECT_EDGE);
                }
            }
            SweepKind::Lasso => {
                self.paint_polygon_fill(&sweep.points, BOX_SELECT_FILL);
                self.paint_outline(&sweep.points, 1.0, BOX_SELECT_EDGE, true);
            }
            SweepKind::Circle => {}
            SweepKind::Path(tool) => {
                let colour = if tool == PathTool::CutLinks { CUT_PATH } else { node_active_colour() };
                for (from, to) in dashed(&sweep.points) {
                    self.push_line(from, to, 1.5, colour);
                }
            }
        }
    }

    pub fn paint_circle(&mut self, centre: RegionPoint, radius: f32) {
        let points: Vec<RegionPoint> = (0..=CIRCLE_SEGMENTS)
            .map(|step| {
                let angle = std::f32::consts::TAU * step as f32 / CIRCLE_SEGMENTS as f32;

                RegionPoint { x: centre.x + radius * angle.cos(), y: centre.y + radius * angle.sin() }
            })
            .collect();

        for (index, pair) in points.windows(2).enumerate() {
            if index % 2 == 0 {
                self.push_line(pair[0], pair[1], 1.0, node_active_colour());
            }
        }
    }

    pub fn paint_gizmo(&mut self, gizmo: &CompositorGizmoShape, placement: &BackdropPlacement, grabbed: Option<&str>) {
        let colour = if grabbed.is_some() { GIZMO_GRABBED } else { GIZMO_LINE };

        if let Some(cage) = &gizmo.cage {
            let outline: Vec<RegionPoint> = cage.outline.iter().map(|pixel| placement.point(*pixel)).collect();

            self.paint_outline(&outline, 1.5, colour, true);

            let radius = cage.handle_radius_points.max(3.0);
            let mut handles: Vec<RegionPoint> = Vec::new();

            if cage.center_handle {
                handles.push(placement.point(cage.center));
            }

            let grabs_a_middle_scale = grabbed
                .and_then(|handle| words_after(handle, &["scale"], '_'))
                .is_some_and(|rest| rest.starts_with('m'));

            if cage.corner_handles || grabs_a_middle_scale {
                handles.extend(outline.iter().copied());
            }
            if let Some(rotate) = cage.rotate_handle {
                handles.push(placement.point(rotate));
            }

            for handle in handles {
                let rect = PointRect::new(handle.x - radius, handle.y - radius, 2.0 * radius, 2.0 * radius);
                self.push_rounded(rect, radius, faded(colour, 0.3), colour);
            }
        }

        for cross in &gizmo.crosses {
            let centre = placement.point(cross.position);
            let across = cross.radii[0] * placement.points_per_pixel();
            let down = cross.radii[1] * placement.points_per_row();
            let shown = if grabbed == Some(cross.handle.as_str()) { GIZMO_GRABBED } else { GIZMO_LINE };

            self.push_line(
                RegionPoint { x: centre.x - across, y: centre.y },
                RegionPoint { x: centre.x + across, y: centre.y },
                1.5,
                shown,
            );
            self.push_line(
                RegionPoint { x: centre.x, y: centre.y - down },
                RegionPoint { x: centre.x, y: centre.y + down },
                1.5,
                shown,
            );
        }
    }

    pub fn paint_readout(&mut self, readout: &str, canvas: PointRect) {
        let size = self.theme.text_size_points;
        let width = self.measure(readout, size) + 16.0;
        let rect = PointRect::new(canvas.x + 0.5 * (canvas.width - width), canvas.max_y() - 40.0, width, 24.0);

        self.push_rounded(rect, 4.0, Rgba::new(0.1, 0.1, 0.1, 0.85), node_selected_colour());
        self.push_text(readout, rect, size, TextAlignment::Center, node_text());
    }
}
