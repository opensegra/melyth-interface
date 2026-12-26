use crate::glyph_atlas::text_style_look::text_style_points;
use crate::hit_path::hit_list::{HitAction, WidgetKind};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnColour;
use melyth_interface_draw::draw_list::{RoundedCorners, TextStyle};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::layout_colours::TRANSPARENT;
use crate::layout::layout_pass::{BoxPaint, HitSpec, LayoutPass};
use crate::layout::node_placement::StackedPlacement;
use crate::layout::node_size_estimate::{estimate_stacked_height, estimate_width};
use crate::layout::widget_identity::widget_id_of;
use crate::panels::panel_property_split::drawn_property_split;
use crate::panels::panel_row::{PanelLayout, PanelRow};
use melyth_action_values::sequencer::strip::effect::TextAlignment;

static PROPERTIES_MATCH: DrawnColour = DrawnColour::new("properties.match");
static PREFERENCES_MATCH: DrawnColour = DrawnColour::new("preferences.match");
static ACTIVE_PANEL_OUTLINE: DrawnColour = DrawnColour::new("user_interface.panel_active");

const OPEN_PANEL_ICON: &str = "DOWNARROW_HLT";
const CLOSED_PANEL_ICON: &str = "RIGHTARROW";
const GRIP_ICON: &str = "GRIP";
const GRIP_ALPHA: f32 = 0.5;
const GRIP_REACH_UNITS: f32 = 1.5;
const GRIP_INSET_UNITS: f32 = 1.15;
const GRIP_LIFT_FACTOR: f32 = 0.15;
const GRIP_FADE_UNITS: f32 = 5.0;
const HEADER_END_UNITS: f32 = 1.0;
const PANEL_ICON_ALPHA: f32 = 0.8;
const NARROW_HEADER_UNITS: f32 = 4.0;
const NARROW_FADE_UNITS: f32 = 3.0;

pub fn narrow_header_fade(header_width: f32, unit: f32) -> f32 {
    if header_width >= NARROW_HEADER_UNITS * unit {
        return 1.0;
    }

    ((header_width - unit) / (NARROW_FADE_UNITS * unit)).max(0.0)
}

impl LayoutPass<'_> {
    pub fn place_panels(&mut self, panels: &[PanelLayout], region_width: f32) -> f32 {
        let metrics = self.metrics;
        let mut y = 0.0;

        for panel in panels {
            let shows_background = !panel.hides_header;
            let (x, width) = if shows_background {
                (metrics.panel_margin_x, region_width - (2.0 * metrics.panel_margin_x).round())
            } else {
                (0.0, region_width)
            };

            y += self.place_panel(panel, PointRect::new(x, y, width.max(0.0), 0.0), 0);

            if shows_background {
                y += metrics.panel_margin_y;
            }
        }

        y
    }

    fn panel_property_split(&self, panel: &PanelLayout) -> bool {
        drawn_property_split(&panel.id).unwrap_or(self.property_split)
    }

    fn panel_body_height(&self, panel: &PanelLayout) -> f32 {
        let metrics = &self.metrics;
        let property_split = self.panel_property_split(panel);
        let content_height = estimate_stacked_height(&panel.body, metrics.template_space, property_split, metrics);

        if content_height > 0.0 { content_height + 2.0 * metrics.panel_space } else { 0.0 }
    }

    fn place_panel(&mut self, panel: &PanelLayout, slot: PointRect, depth: u32) -> f32 {
        let metrics = self.metrics;
        let header_height = if panel.hides_header { 0.0 } else { metrics.panel_header };
        if panel.closed && !panel.hides_header {
            let header_rect = PointRect::new(slot.x, slot.y, slot.width, header_height);

            if !self.is_hidden(header_rect) {
                self.paint_panel_backdrop(panel, header_rect, header_height, depth);
                self.paint_panel_header(panel, header_rect, depth);
            }

            return header_height;
        }

        let body_height = self.panel_body_height(panel);
        let body_top = slot.y + header_height;
        let children_top = body_top + body_height;
        let children_height = self.measure_panels_height(&panel.children);
        let panel_rect = PointRect::new(slot.x, slot.y, slot.width, header_height + body_height + children_height);

        if !self.is_hidden(panel_rect) {
            self.paint_panel_backdrop(panel, panel_rect, header_height, depth);
            if !panel.hides_header {
                self.paint_panel_header(panel, PointRect::new(slot.x, slot.y, slot.width, header_height), depth);
            }
            if body_height > 0.0 {
                let placement = StackedPlacement {
                    x: slot.x + metrics.panel_space,
                    y: body_top + metrics.panel_space,
                    width: (slot.width - 2.0 * metrics.panel_space).max(0.0),
                    space: metrics.template_space,
                    aligned: false,
                    neighbours: AlignedNeighbours::NONE,
                };
                let property_split = self.panel_property_split(panel);
                let region_property_split = std::mem::replace(&mut self.property_split, property_split);

                self.place_stacked_nodes(&panel.body, &placement);
                self.property_split = region_property_split;
            }

            let mut child_top = children_top;

            for child in &panel.children {
                child_top += self.place_panel(child, PointRect::new(slot.x, child_top, slot.width, 0.0), depth + 1);
            }
        }

        panel_rect.height
    }

    fn measure_panels_height(&self, panels: &[PanelLayout]) -> f32 {
        panels.iter().map(|panel| self.measure_panel_height(panel)).sum()
    }

    fn measure_panel_height(&self, panel: &PanelLayout) -> f32 {
        let header_height = if panel.hides_header { 0.0 } else { self.metrics.panel_header };
        if panel.closed && !panel.hides_header {
            return header_height;
        }

        header_height + self.panel_body_height(panel) + self.measure_panels_height(&panel.children)
    }

    fn paint_panel_backdrop(&mut self, panel: &PanelLayout, panel_rect: PointRect, header_height: f32, depth: u32) {
        if panel.hides_header {
            return;
        }

        let theme = self.theme;
        let metrics = self.metrics;
        let radius = metrics.panel_radius;
        let is_open = !panel.closed;
        let body_rect = PointRect::new(
            panel_rect.x,
            panel_rect.y + header_height,
            panel_rect.width,
            panel_rect.height - header_height,
        );
        let bottom_corners = RoundedCorners(RoundedCorners::BOTTOM_LEFT.0 | RoundedCorners::BOTTOM_RIGHT.0);

        if depth > 0 {
            if is_open && body_rect.height > metrics.sub_panel_padding {
                let padding = metrics.sub_panel_padding;
                let sub_rect = PointRect::new(
                    body_rect.x + padding,
                    body_rect.y,
                    (body_rect.width - 2.0 * padding).max(0.0),
                    body_rect.height - padding,
                );

                self.push_flat_box(sub_rect, radius, bottom_corners, theme.panel_sub_back);
            }

            return;
        }
        if is_open {
            self.push_flat_box(body_rect, radius, bottom_corners, theme.panel_back);
        }

        let header_corners = if is_open {
            RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0)
        } else {
            RoundedCorners::ALL
        };
        let header_rect = PointRect::new(panel_rect.x, panel_rect.y, panel_rect.width, header_height);

        let header_back = self.searched_header_back(&panel.id).unwrap_or(theme.panel_header);

        self.push_flat_box(header_rect, radius, header_corners, header_back);

        let is_active = self.states.active_panels.contains(&widget_id_of(&panel.id));
        let outline = if is_active { ACTIVE_PANEL_OUTLINE.rgba() } else { theme.panel_outline };

        self.push_round_box(BoxPaint {
            rect: panel_rect,
            radius,
            corners: RoundedCorners::ALL,
            fill_top: TRANSPARENT,
            fill_bottom: TRANSPARENT,
            outline,
            emboss: None,
        });
    }

    fn searched_header_back(&self, panel_id: &str) -> Option<Rgba> {
        let searched = &self.states.searched;
        if !searched.matching.contains(&widget_id_of(panel_id)) {
            return None;
        }

        Some(if searched.in_preferences { PREFERENCES_MATCH.rgba() } else { PROPERTIES_MATCH.rgba() })
    }

    fn paint_panel_header(&mut self, panel: &PanelLayout, header_rect: PointRect, depth: u32) {
        let metrics = self.metrics;
        let title_colour = self.theme.panel_title;
        let is_sub_panel = depth > 0;
        let indent = if is_sub_panel { metrics.sub_panel_indent } else { 0.0 };
        let widget_x = header_rect.x + indent;
        let icon_side = metrics.icon_size;
        let icon_lift = if panel.closed { 0.17 } else { 0.14 };
        let icon_rect = PointRect::new(
            widget_x + header_rect.height * 0.2,
            header_rect.max_y() - header_rect.height * icon_lift - icon_side,
            icon_side,
            icon_side,
        );
        let icon = if panel.closed { CLOSED_PANEL_ICON } else { OPEN_PANEL_ICON };

        let icon_alpha = PANEL_ICON_ALPHA * narrow_header_fade(header_rect.width, metrics.unit);

        self.push_icon(icon_rect, icon, Rgba { alpha: icon_alpha, ..title_colour });

        let items_x = header_rect.x + metrics.unit + indent;
        let items_y = header_rect.max_y() - metrics.unit - 2.0 * metrics.pixel;
        let spacer = panel.header.iter().position(|node| matches!(node, PanelRow::Separator));
        let (left_items, right_items) = match spacer {
            Some(index) => (&panel.header[..index], &panel.header[index + 1..]),
            None => (&panel.header[..], &[][..]),
        };
        let right_end = header_rect.max_x() - metrics.unit * HEADER_END_UNITS;
        let right_width = self.measure_header_items_width(right_items);
        let widget = widget_id_of(&panel.id);
        let grip = if depth == 0 && self.reordering.shows_grip() { self.reorder_grip_reach(header_rect) } else { None };
        let past_items =
            header_rect.max_x() - if right_width > 0.0 { right_width + metrics.unit * HEADER_END_UNITS } else { 0.0 };
        let toggle_end = grip.map_or(past_items, |reach| past_items.min(reach.x));

        self.push_hit(HitSpec {
            rect: PointRect { width: (toggle_end - header_rect.x).max(0.0), ..header_rect },
            widget,
            kind: WidgetKind::PanelHeader,
            control_id: &panel.id,
            tooltip: &panel.title,
            action: HitAction::TogglePanel { id: panel.id.clone() },
            enabled: true,
        });

        if let Some(reach) = grip {
            self.place_reorder_grip(panel, header_rect, reach, title_colour);
        }

        let items_width = self.place_header_items(left_items, items_x, items_y);

        self.place_header_items(right_items, right_end - right_width, items_y);

        let title_x = widget_x + items_width + metrics.unit * 1.1;
        let title_end = header_rect.max_x() - if is_sub_panel { 0.0 } else { metrics.unit } - right_width;
        let title_rect = PointRect::new(
            title_x,
            header_rect.y,
            (title_end - title_x).max(0.0),
            header_rect.height + 2.0 * metrics.pixel,
        );

        if is_sub_panel {
            self.push_text(&panel.title, title_rect, TextAlignment::Left, title_colour);
        } else {
            self.push_panel_title(&panel.title, title_rect, title_colour);
        }
    }

    fn push_panel_title(&mut self, title: &str, title_rect: PointRect, colour: Rgba) {
        let title_points = text_style_points(TextStyle::PanelTitle);
        let line = self.atlas.line_metrics(title_points);
        let kept_style = self.atlas.wear_style(TextStyle::PanelTitle);
        let kept_points = std::mem::replace(&mut self.metrics.text_size, title_points);
        let kept_ascent = std::mem::replace(&mut self.text_ascent_points, line.ascent_points);
        let kept_descent = std::mem::replace(&mut self.text_descent_points, line.descent_points);

        self.push_text(title, title_rect, TextAlignment::Left, colour);

        self.atlas.wear_style(kept_style);
        self.metrics.text_size = kept_points;
        self.text_ascent_points = kept_ascent;
        self.text_descent_points = kept_descent;
    }

    fn place_reorder_grip(&mut self, panel: &PanelLayout, header_rect: PointRect, reach: PointRect, colour: Rgba) {
        let metrics = self.metrics;
        let side = metrics.icon_size;
        let spot = PointRect::new(
            header_rect.max_x() - metrics.unit * GRIP_INSET_UNITS,
            header_rect.max_y() - GRIP_LIFT_FACTOR * header_rect.height - side,
            side,
            side,
        );
        let narrow = (header_rect.width - metrics.unit) / (metrics.unit * (GRIP_FADE_UNITS - 1.0));
        let faded = if header_rect.width < metrics.unit * GRIP_FADE_UNITS { narrow.max(0.0) } else { 1.0 };

        self.push_icon(spot, GRIP_ICON, Rgba { alpha: GRIP_ALPHA * faded, ..colour });

        let grip_id = format!("{}.reorder", panel.id);

        self.push_hit(HitSpec {
            rect: reach,
            widget: widget_id_of(&grip_id),
            kind: WidgetKind::Button,
            control_id: &grip_id,
            tooltip: "Move: drag to put this panel in another place",
            action: HitAction::DragArea { control_id: panel.id.clone() },
            enabled: true,
        });
    }

    fn reorder_grip_reach(&self, header_rect: PointRect) -> Option<PointRect> {
        let metrics = self.metrics;
        let width = metrics.unit * GRIP_REACH_UNITS;
        let left = header_rect.max_x() - width;

        if left <= header_rect.x + metrics.unit {
            return None;
        }

        Some(PointRect::new(left, header_rect.y, width, header_rect.height))
    }

    fn place_header_items(&mut self, nodes: &[PanelRow], x: f32, y: f32) -> f32 {
        let unit = self.metrics.unit;
        let space = self.metrics.template_space;
        let mut cursor_x = x;

        for (index, node) in nodes.iter().enumerate() {
            if index > 0 {
                cursor_x += space;
            }

            let width = self.measure_header_item_width(node);

            self.place_node(node, PointRect::new(cursor_x, y, width, unit), false, AlignedNeighbours::NONE);
            cursor_x += width;
        }

        cursor_x - x
    }

    fn measure_header_items_width(&mut self, nodes: &[PanelRow]) -> f32 {
        let space = self.metrics.template_space;
        let widths: f32 = nodes.iter().map(|node| self.measure_header_item_width(node)).sum();

        widths + space * nodes.len().saturating_sub(1) as f32
    }

    fn measure_header_item_width(&mut self, node: &PanelRow) -> f32 {
        let metrics = self.metrics;
        let unit = metrics.unit;
        let text_margin = (unit * 1.5).ceil();
        let size_points = metrics.text_size;

        match node {
            PanelRow::Property { label, control, .. } => {
                let label_width = self.atlas.measure_width_points(label, size_points);
                match control {
                    PropertyControl::Toggle if label.is_empty() => unit - unit / 4.0,
                    PropertyControl::Toggle => label_width + text_margin + unit / 5.0,
                    PropertyControl::Number { .. } | PropertyControl::Slider { .. } if label.is_empty() => unit * 4.0,
                    PropertyControl::Number { .. } | PropertyControl::Slider { .. } => {
                        label_width + text_margin + unit * 3.0
                    }
                    PropertyControl::Choice { options, expanded } => {
                        let widest = options
                            .iter()
                            .map(|option| self.atlas.measure_width_points(&option.label, size_points))
                            .fold(0.0, f32::max);
                        let option_width = widest + text_margin + unit / 4.0;

                        if *expanded { option_width * options.len() as f32 } else { option_width }
                    }
                    _ => label_width + text_margin,
                }
            }
            PanelRow::Operator { label, icon, .. } => {
                if label.is_empty() {
                    unit
                } else {
                    let margin_factor = if icon.is_some() { 1.75 } else { 1.5 };
                    self.atlas.measure_width_points(label, size_points) + (unit * margin_factor).ceil()
                }
            }
            PanelRow::Label { text, .. } | PanelRow::StyledLabel { text, .. } => {
                self.atlas.measure_width_points(text, size_points) + text_margin
            }
            PanelRow::Tooltip { children, .. } => {
                children.iter().map(|child| self.measure_header_item_width(child)).fold(0.0, f32::max)
            }
            _ => estimate_width(node, &metrics),
        }
    }
}
