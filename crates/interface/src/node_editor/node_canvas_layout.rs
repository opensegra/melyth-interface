use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::node_editor::canvas_extras::{BackdropPlacement, SweepShape};
use crate::node_editor::canvas_gesture::DraggedLink;
use crate::node_editor::link_curve::{LinkLook, link_look};
use crate::node_editor::node_editor_colours::{
    TRANSPARENT, canvas_back, faded, frame_body_colour, grid_dot, grid_levels, muted_collapsed_outline, muted_text,
    node_active_colour, node_backdrop_colour, node_body_colour, node_header_colour, node_outline, node_selected_colour,
    node_text, notice_text, socket_colour, socket_outline,
};
use crate::node_editor::node_editor_snapshot::{DrawnNode, DrawnSocket, NodeEditorSnapshot, NodeShape, ZoneShape};
use crate::node_editor::node_metrics::{FILL_PADDING_VIEW_UNITS, NodeMetrics};
use crate::node_editor::node_painter::NodePainter;
use crate::node_editor::node_row_widgets::{DETAILS_ZOOM_FLOOR, RowFrame};
use crate::node_editor::node_view::NodeView;
use melyth_action_values::rigging::driver::node_socket::SocketShape;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const GRID_LEVEL_SCALE: f32 = 5.0;
const GRID_DOT_SIZE_FACTOR: f32 = 1.5;
const GRID_SMALLEST_DOT_PIXELS: f32 = 2.0;
const GRID_ALPHA_CUTOFF: f32 = 0.01;
const LINE_HALF_WIDTH: f32 = 0.664;
const LINE_HALF_HEIGHT: f32 = 1.24;
const NOTICE_MARGIN_POINTS: f32 = 10.0;
const CRUMB_ICON_POINTS: f32 = 16.0;
const CRUMB_GAP_POINTS: f32 = 6.0;
const CRUMB_SEPARATOR_ICON: &str = "RIGHTARROW";
const GROUP_OFFSET_X_PIXELS: f32 = 3.6;
const GROUP_OFFSET_Y_PIXELS: f32 = 2.4;
const GROUP_FRONT_SHARE: f32 = 0.8;
const GROUP_BACK_SHARE: f32 = 0.9;
const GROUP_COLLAPSED_DIM: f32 = 0.2;
const GROUP_FRONT_SELECTED_OUTLINE: f32 = 0.5;
const GROUP_BACK_SELECTED_OUTLINE: f32 = 0.7;
const GROUP_FRONT_PLAIN_OUTLINE: f32 = 1.0;
const GROUP_BACK_PLAIN_OUTLINE: f32 = 1.1;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CanvasOverlay {
    pub sweep: Option<SweepShape>,
    pub circle: Option<(RegionPoint, f32)>,
    pub dragged_link: Option<DraggedLink>,
    pub insert_link: Option<usize>,
    pub grabbed_handle: Option<String>,
    pub readout: Option<String>,
    pub annotations: Vec<LineSegment>,
}

pub struct CanvasLook {
    pub shows_wire_colours: bool,
    pub shows_context_path: bool,
    pub shows_reroute_labels: bool,
    pub shows_timings: bool,
    pub shows_named_attributes: bool,
    pub shows_preview_toggles: bool,
    pub shows_previews: bool,
    pub backdrop: Option<BackdropPlacement>,
    pub shows_gizmo: bool,
}

fn crumb_icon_rect(x: f32, top: f32, row_height: f32) -> PointRect {
    PointRect::new(x, top + 0.5 * (row_height - CRUMB_ICON_POINTS), CRUMB_ICON_POINTS, CRUMB_ICON_POINTS)
}

fn grown_by(rect: PointRect, padding: f32) -> PointRect {
    PointRect::new(rect.x - padding, rect.y - padding, rect.width + 2.0 * padding, rect.height + 2.0 * padding)
}

fn overlaps(first: PointRect, second: PointRect) -> bool {
    first.x <= second.max_x() && second.x <= first.max_x() && first.y <= second.max_y() && second.y <= first.max_y()
}

fn scaled_rgb(colour: Rgba, share: f32) -> Rgba {
    Rgba::new(
        (colour.red * share).clamp(0.0, 1.0),
        (colour.green * share).clamp(0.0, 1.0),
        (colour.blue * share).clamp(0.0, 1.0),
        colour.alpha,
    )
}

fn opaque(colour: Rgba) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, 1.0)
}

pub fn zone_colour_at(zones: &[ZoneShape], tree_x: f32, tree_y: f32) -> Option<Rgba> {
    zones.iter().rev().find(|zone| encloses(&zone.outline, tree_x, tree_y)).map(ZoneShape::drawn_colour)
}

fn encloses(outline: &[[f32; 2]], tree_x: f32, tree_y: f32) -> bool {
    let mut inside = false;

    for index in 0..outline.len() {
        let from = outline[index];
        let to = outline[(index + 1) % outline.len()];
        let crosses = (from[1] > tree_y) != (to[1] > tree_y);

        if crosses && tree_x < from[0] + (tree_y - from[1]) / (to[1] - from[1]) * (to[0] - from[0]) {
            inside = !inside;
        }
    }

    inside
}

fn node_outline_colour(node: &DrawnNode, zone_colour: Option<Rgba>) -> Rgba {
    if node.selected && node.active {
        return node_active_colour();
    }
    if node.selected {
        return node_selected_colour();
    }
    if node.collapsed && node.muted {
        return muted_collapsed_outline(node.drawn_header_colour());
    }

    zone_colour.map(opaque).unwrap_or(node_outline())
}

impl NodePainter<'_> {
    pub fn metrics(&self) -> NodeMetrics {
        NodeMetrics::of_theme(self.theme)
    }

    fn paint_grid_level(&mut self, view: &NodeView, spacing: f32, dot_points: f32, colour: Rgba) {
        let canvas = view.canvas;
        if spacing <= 0.0 {
            return;
        }

        let half = 0.5 * dot_points;
        let start_x = view.offset_x.rem_euclid(spacing);
        let start_y = view.offset_y.rem_euclid(spacing);
        let mut x = start_x;

        while x < canvas.width {
            let mut y = start_y;

            while y < canvas.height {
                let dot = PointRect::new(canvas.x + x - half, canvas.y + y - half, dot_points, dot_points);

                self.push_rounded(dot, half, colour, TRANSPARENT);
                y += spacing;
            }

            x += spacing;
        }
    }

    fn paint_grid(&mut self, view: &NodeView) {
        let metrics = self.metrics();
        let smallest_dot = GRID_SMALLEST_DOT_PIXELS * metrics.pixel_points();
        let largest_dot = GRID_DOT_SIZE_FACTOR * smallest_dot;
        let minimum_step = metrics.grid_step_points();
        let view_level = (minimum_step / view.zoom).ln() / GRID_LEVEL_SCALE.ln();
        let largest_level = view_level as i32;

        let levels = grid_levels();

        for level_offset in 0..=levels {
            let level = largest_level - level_offset as i32;
            if level < 0 {
                break;
            }

            let level_scale = GRID_LEVEL_SCALE.powi(level);
            let precise_dot = smallest_dot * level_scale * view.zoom;
            let drawn_dot = precise_dot.clamp(smallest_dot, largest_dot).ceil();
            let alpha = (precise_dot / drawn_dot).powi(2);
            if alpha < GRID_ALPHA_CUTOFF {
                break;
            }

            let lifted_alpha = ((1.0 + GRID_ALPHA_CUTOFF) * alpha - GRID_ALPHA_CUTOFF).clamp(0.0, 1.0);
            let level_fade = if level_offset == levels { 1.0 - (view_level - view_level.floor()) } else { 1.0 };

            self.paint_grid_level(
                view,
                minimum_step * level_scale * view.zoom,
                drawn_dot,
                faded(grid_dot(), lifted_alpha * level_fade),
            );
        }
    }

    fn paint_node_outline(&mut self, rect: PointRect, radius: f32, colour: Rgba) {
        let pixel = self.metrics().pixel_points();
        let grown = PointRect::new(rect.x - pixel, rect.y - pixel, rect.width + 2.0 * pixel, rect.height + 2.0 * pixel);

        self.push_rounded(grown, radius + pixel, TRANSPARENT, colour);
    }

    fn paint_frame(&mut self, node: &DrawnNode, view: &NodeView) {
        let metrics = self.metrics();
        let rect = view.region_rect(&node.rect);
        let radius = metrics.corner_radius_points() * view.zoom;
        let body = node.custom_colour.unwrap_or(frame_body_colour());

        self.push_rounded(rect, radius, body, TRANSPARENT);
        self.paint_node_outline(rect, radius, node_outline_colour(node, None));

        let label = PointRect::new(rect.x, rect.y, rect.width, metrics.row_height_points() * view.zoom);

        self.push_text(&node.title, label, widget_text_points() * view.zoom, TextAlignment::Center, node_text());
    }

    fn paint_diamond(&mut self, centre: RegionPoint, radius: f32, fill: Rgba) {
        let steps = (2.0 * radius).ceil().max(2.0) as usize;

        for step in 0..=steps {
            let y = centre.y - radius + 2.0 * radius * step as f32 / steps as f32;
            let half = radius - (y - centre.y).abs();
            if half <= 0.0 {
                continue;
            }

            self.push_line(
                RegionPoint { x: centre.x - half, y },
                RegionPoint { x: centre.x + half, y },
                2.0 * radius / steps as f32 + 0.5,
                fill,
            );
        }
    }

    fn paint_socket(&mut self, socket: &DrawnSocket, view: &NodeView) {
        let metrics = self.metrics();
        let centre = view.region_point(socket.tree_point[0], socket.tree_point[1]);
        let radius = metrics.socket_radius_points() * view.zoom;
        let pixel = metrics.pixel_points();
        let fill = socket_colour(&socket.socket_type);
        let bounds = PointRect::new(centre.x - radius, centre.y - radius, 2.0 * radius, 2.0 * radius);

        match socket.shape {
            SocketShape::Diamond | SocketShape::DiamondDot => {
                self.paint_diamond(centre, radius + pixel, socket_outline());
                self.paint_diamond(centre, radius - pixel, fill);

                if socket.shape == SocketShape::DiamondDot {
                    let dot = radius * 0.3;
                    let dot_rect = PointRect::new(centre.x - dot, centre.y - dot, 2.0 * dot, 2.0 * dot);

                    self.push_rounded(dot_rect, dot, socket_outline(), TRANSPARENT);
                }
            }
            SocketShape::Line => {
                let line = PointRect::new(
                    centre.x - radius * LINE_HALF_WIDTH,
                    centre.y - radius * LINE_HALF_HEIGHT,
                    2.0 * radius * LINE_HALF_WIDTH,
                    2.0 * radius * LINE_HALF_HEIGHT,
                );
                self.push_rounded(line, 0.0, fill, socket_outline());
            }
            SocketShape::List | SocketShape::VolumeGrid => {
                let inset =
                    PointRect::new(bounds.x + 0.3 * radius, bounds.y, bounds.width - 0.6 * radius, bounds.height);
                self.push_rounded(inset, 0.3 * radius, fill, socket_outline());
            }
            SocketShape::Circle if socket.multi_input && socket.is_input => {
                let extra = metrics.multi_input_gap_points() * 0.5 * socket.link_count as f32 * view.zoom;
                let tall = PointRect::new(bounds.x, bounds.y - 0.5 * extra, bounds.width, bounds.height + extra);

                self.push_rounded(tall, radius, fill, socket_outline());
            }
            SocketShape::Circle => self.push_rounded(bounds, radius, fill, socket_outline()),
        }
    }

    pub fn header_icon_rect(&self, rect: PointRect, header: PointRect, slot: usize, zoom: f32) -> PointRect {
        let metrics = self.metrics();
        let side = metrics.header_icon_points() * zoom;
        let right = rect.max_x() - metrics.icon_run_inset_points() * zoom - slot as f32 * side;

        PointRect::new(right - side, header.y + 0.5 * (header.height - side), side, side)
    }

    fn paint_node_header(
        &mut self,
        node: &DrawnNode,
        rect: PointRect,
        header: PointRect,
        zoom: f32,
        shows_preview_toggle: bool,
    ) {
        let metrics = self.metrics();
        let size = widget_text_points() * zoom;
        let chevron_side = metrics.header_icon_points() * zoom;
        let chevron_x = rect.x
            + metrics.chevron_inset_points() * zoom
            + if node.collapsed { metrics.collapsed_chevron_offset_points() * zoom } else { 0.0 };
        let chevron_middle = if node.collapsed { rect.y + 0.5 * rect.height } else { header.y + 0.5 * header.height };
        let chevron = PointRect::new(chevron_x, chevron_middle - 0.5 * chevron_side, chevron_side, chevron_side);
        let text_colour = if node.muted { muted_text() } else { node_text() };
        let mut slot = 0;

        self.push_icon(chevron, if node.collapsed { "RIGHTARROW" } else { "DOWNARROW_HLT" }, text_colour);

        if node.syncs_sockets {
            self.push_icon(self.header_icon_rect(rect, header, slot, zoom), "FILE_REFRESH", text_colour);
            slot += 1;
        }
        if shows_preview_toggle {
            self.paint_preview_toggle(node, rect, header, slot, zoom);
            slot += 1;
        }
        if let Some(on) = node.viewer_active {
            self.push_icon(
                self.header_icon_rect(rect, header, slot, zoom),
                if on { "HIDE_OFF" } else { "HIDE_ON" },
                text_colour,
            );
            slot += 1;
        }

        let title_right = if slot == 0 {
            rect.max_x() - metrics.icon_run_inset_points() * zoom
        } else {
            self.header_icon_rect(rect, header, slot - 1, zoom).x
        };

        if node.collapsed {
            let margin = metrics.collapsed_title_margin_points() * zoom;
            let title = PointRect::new(rect.x + margin, rect.y, (rect.width - 2.0 * margin).max(0.0), rect.height);

            self.push_text(&node.title, title, size, TextAlignment::Center, text_colour);

            return;
        }

        let title_x = rect.x + metrics.title_inset_points() * zoom;
        let title = PointRect::new(title_x, header.y, (title_right - title_x).max(0.0), header.height);

        self.push_text(&node.title, title, size, TextAlignment::Left, text_colour);
    }

    fn paint_group_indicator(&mut self, node: &DrawnNode, rect: PointRect, radius: f32, fill: Rgba, outline: Rgba) {
        let metrics = self.metrics();
        let pixel = metrics.pixel_points();
        let step_x = GROUP_OFFSET_X_PIXELS * pixel;
        let step_y = GROUP_OFFSET_Y_PIXELS * pixel;
        let dim = if node.collapsed { GROUP_COLLAPSED_DIM } else { 0.0 };
        let outline_shares = if node.selected {
            [GROUP_FRONT_SELECTED_OUTLINE, GROUP_BACK_SELECTED_OUTLINE]
        } else {
            [GROUP_FRONT_PLAIN_OUTLINE, GROUP_BACK_PLAIN_OUTLINE]
        };
        let copies = [
            (4.0 * step_x, step_y - 2.0 * pixel, step_y + 3.0 * pixel, GROUP_FRONT_SHARE, outline_shares[0]),
            (2.0 * step_x, -2.0 * pixel, step_y + 3.0 * pixel, GROUP_BACK_SHARE, outline_shares[1]),
        ];

        for (inset, top_offset, height, fill_share, outline_share) in copies {
            let copy = PointRect::new(
                rect.x + inset,
                rect.max_y() + top_offset,
                (rect.width - 2.0 * inset).max(0.0),
                height.max(0.0),
            );

            self.push_round_box(RoundBox {
                rect: copy,
                radius_points: radius,
                corners: RoundedCorners(RoundedCorners::BOTTOM_LEFT.0 | RoundedCorners::BOTTOM_RIGHT.0),
                fill_top: scaled_rgb(fill, fill_share - dim),
                fill_bottom: scaled_rgb(fill, fill_share - dim),
                outline: scaled_rgb(outline, outline_share - dim),
                emboss: None,
            });
        }
    }

    fn paint_node(
        &mut self,
        node: &DrawnNode,
        frame: &RowFrame<'_>,
        zone_colour: Option<Rgba>,
        shows_preview_toggle: bool,
    ) {
        let metrics = self.metrics();
        let view = frame.view;
        let zoom = view.zoom;
        let rect = view.region_rect(&node.rect);
        if !overlaps(rect, frame.visible) {
            return;
        }

        if node.shape == NodeShape::Reroute {
            if node.selected {
                let centre =
                    view.region_point(node.rect.left + 0.5 * node.rect.width, node.rect.top - 0.5 * node.rect.height);
                let radius = (metrics.socket_radius_points() + 2.0) * zoom;
                let ring = PointRect::new(centre.x - radius, centre.y - radius, 2.0 * radius, 2.0 * radius);

                self.push_rounded(ring, radius, node_outline_colour(node, zone_colour), TRANSPARENT);
            }

            for socket in &node.sockets {
                self.paint_socket(socket, view);
            }

            return;
        }

        let radius = metrics.corner_radius_points() * zoom;
        let padding = FILL_PADDING_VIEW_UNITS * zoom;
        let fill_radius = radius + padding;
        let header_height = (metrics.row_height_points() * zoom).min(rect.height);
        let header = PointRect::new(rect.x, rect.y, rect.width, header_height);
        let class_colour = node.custom_colour.filter(|_| node.collapsed).unwrap_or_else(|| node.drawn_header_colour());
        let body_fill =
            node_body_colour(node.custom_colour.unwrap_or(node_backdrop_colour()), node.muted, node.selected);
        let header_fill = node_header_colour(class_colour, node_backdrop_colour().alpha, node.muted, node.selected);
        let padded_header = grown_by(header, padding);
        let padded_body = grown_by(rect, padding);

        if node.group.is_some() {
            let beneath = if node.collapsed { header_fill } else { body_fill };

            self.paint_group_indicator(node, padded_body, fill_radius, beneath, node_outline_colour(node, zone_colour));
        }
        if node.collapsed {
            self.push_rounded(padded_body, fill_radius, header_fill, TRANSPARENT);
        } else {
            self.push_rounded(padded_body, fill_radius, body_fill, TRANSPARENT);
            self.push_round_box(RoundBox {
                rect: padded_header,
                radius_points: fill_radius,
                corners: RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0),
                fill_top: header_fill,
                fill_bottom: header_fill,
                outline: TRANSPARENT,
                emboss: None,
            });
        }

        self.paint_node_outline(rect, radius, node_outline_colour(node, zone_colour));
        self.paint_node_header(node, rect, header, zoom, shows_preview_toggle);
        if !node.collapsed {
            for row in &node.rows {
                self.paint_node_row(node, row, frame);
            }
        }
        if zoom > DETAILS_ZOOM_FLOOR {
            for socket in &node.sockets {
                self.paint_socket(socket, view);
            }
        }
    }

    fn paint_overlay(&mut self, overlay: &CanvasOverlay, zoom: f32) {
        for line in &overlay.annotations {
            self.push_line(line.from, line.to, line.width_points, line.colour);
        }

        if let Some(dragged) = &overlay.dragged_link {
            let colour = socket_colour(&dragged.socket_type);
            let look = LinkLook {
                start_colour: colour,
                end_colour: colour,
                width_points: 2.0 * zoom.max(0.5),
                dash_length_points: 0.0,
                dash_gap_opacity: 1.0,
            };

            self.paint_link(dragged.start, dragged.end, &look);
        }
        if let Some(sweep) = &overlay.sweep {
            self.paint_sweep(sweep);
        }
        if let Some((centre, radius)) = overlay.circle {
            self.paint_circle(centre, radius);
        }
        if let Some(readout) = &overlay.readout {
            self.paint_readout(readout, self.draw_canvas);
        }
    }

    fn paint_context_path(&mut self, snapshot: &NodeEditorSnapshot, canvas: PointRect) {
        let size = self.theme.text_size_points;
        let row_height = self.metrics().row_height_points();
        let top = canvas.y + NOTICE_MARGIN_POINTS;
        let mut x = canvas.x + NOTICE_MARGIN_POINTS;

        for (index, crumb) in snapshot.context_path.iter().enumerate() {
            if index > 0 {
                self.push_icon(crumb_icon_rect(x, top, row_height), CRUMB_SEPARATOR_ICON, node_text());
                x += CRUMB_ICON_POINTS + CRUMB_GAP_POINTS;
            }

            self.push_icon(crumb_icon_rect(x, top, row_height), &crumb.icon, node_text());
            x += CRUMB_ICON_POINTS + CRUMB_GAP_POINTS;

            let width = self.measure(&crumb.title, size).ceil();

            self.push_text(
                &crumb.title,
                PointRect::new(x, top, width, row_height),
                size,
                TextAlignment::Left,
                node_text(),
            );
            x += width + 2.0 * CRUMB_GAP_POINTS;
        }
    }

    fn paint_notice(&mut self, notice: &str, canvas: PointRect) {
        let row_height = self.metrics().row_height_points();
        let rect = PointRect::new(
            canvas.x + NOTICE_MARGIN_POINTS,
            canvas.max_y() - NOTICE_MARGIN_POINTS - row_height,
            canvas.width - 2.0 * NOTICE_MARGIN_POINTS,
            row_height,
        );

        self.push_text(notice, rect, self.theme.text_size_points, TextAlignment::Left, notice_text());
    }
}

pub fn lay_out_canvas(
    painter: &mut NodePainter<'_>,
    snapshot: &NodeEditorSnapshot,
    frame: &RowFrame<'_>,
    overlay: &CanvasOverlay,
    look: &CanvasLook,
) {
    let view = frame.view;
    let canvas = view.canvas;
    if canvas.width <= 0.0 || canvas.height <= 0.0 {
        return;
    }

    painter.draw_canvas = canvas;
    painter.push_flat_box(canvas, canvas_back());
    painter.push_clip(canvas);
    painter.paint_grid(view);
    if let (Some(placement), Some(backdrop)) = (look.backdrop, snapshot.backdrop) {
        painter.paint_picture(placement.image_rect, backdrop.picture);
    }

    painter.paint_zones(&snapshot.zones, view);
    for node in snapshot.nodes.iter().filter(|node| node.shape == NodeShape::Frame) {
        painter.paint_frame(node, view);
    }

    let selected_nodes: Vec<i32> =
        snapshot.nodes.iter().filter(|node| node.selected).map(|node| node.identifier).collect();

    for (index, link) in snapshot.links.iter().enumerate() {
        let start = view.region_point(link.from[0], link.from[1]);
        let end = view.region_point(link.to[0], link.to[1]);
        let bounds =
            PointRect::new(start.x.min(end.x), start.y.min(end.y), (end.x - start.x).abs(), (end.y - start.y).abs());
        if !overlaps(bounds, frame.visible) {
            continue;
        }

        let on_selected = selected_nodes.contains(&link.from_node) || selected_nodes.contains(&link.to_node);
        let mut shown = link_look(link, view.zoom, look.shows_wire_colours, on_selected, painter.metrics());

        if overlay.insert_link == Some(index) {
            shown.start_colour = node_active_colour();
            shown.end_colour = node_active_colour();
        }

        painter.paint_link(start, end, &shown);
    }

    for node in snapshot.nodes.iter().filter(|node| node.shape != NodeShape::Frame) {
        let zone_colour = zone_colour_at(
            &snapshot.zones,
            node.rect.left + 0.5 * node.rect.width,
            node.rect.top - 0.5 * node.rect.height,
        );

        painter.paint_node(node, frame, zone_colour, look.shows_preview_toggles);
        if node.shape == NodeShape::Reroute {
            painter.paint_reroute_label(node, view, look.shows_reroute_labels);
            continue;
        }
        if look.shows_previews {
            painter.paint_preview(node, view);
        }

        painter.paint_node_notes(node, view, look.shows_timings, look.shows_named_attributes);
    }

    painter.paint_overlay(overlay, view.zoom);
    if let (Some(placement), Some(gizmo), true) = (look.backdrop, &snapshot.gizmo, look.shows_gizmo) {
        painter.paint_gizmo(gizmo, &placement, overlay.grabbed_handle.as_deref());
    }
    if look.shows_context_path {
        painter.paint_context_path(snapshot, canvas);
    }
    if let Some(notice) = &snapshot.notice {
        painter.paint_notice(notice, canvas);
    }

    painter.pop_clip();
}
