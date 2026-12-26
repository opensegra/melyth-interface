use crate::hit_path::hit_list::{HitAction, WidgetId, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use melyth_actions::grease_pencil_data_action::LayerDropPlace;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, RoundedCorners, StyledTextRun, TextFace, TextRun};
use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::components::column_heading::headed_children;
use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::curve_widget_painting::CurveWidget;
use crate::layout::icon_buttons::is_embossless_icon;
use crate::layout::icon_classes::{IDLE_ICON_ALPHA, typed_icon_colour};
use crate::layout::label_with_icon::LabelWithIcon;
use crate::layout::layout_colours::{
    alert_fill, box_inner, box_outline, emboss_under, pulldown_item_selected, pulldown_text_selected,
};
use crate::layout::layout_leaf::is_layout_leaf;
use crate::layout::layout_pass::{BoxPaint, HitSpec, LayoutPass};
use crate::layout::node_size_estimate::{
    RowSlicer, column_space, estimate_height, estimate_width, fixed_width, row_space, splits_in_row,
};
use crate::layout::property_widgets::PropertyNode;
use crate::layout::template_widget_placement::RampWidget;
use crate::layout::widget_identity::widget_id_of;
use crate::layout::widget_look::{DISABLED_ALPHA_FACTOR, WidgetFlags, WidgetLook};
use crate::layout::widget_shape_presets::menu_chevron;
use crate::panels::panel_row::PanelRow;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const INACTIVE_ALPHA_FACTOR: f32 = 0.5;
const UPWARD_QUARTER_TURNS: u8 = 3;
const LANDING_LINE_PIXELS: f32 = 2.0;
const TOOLBAR_ICON_FACTOR: f32 = 2.0;
const TOOLBAR_COLUMN_FACTOR: f32 = 1.25;
pub const TURNED_LABEL_PADDING_POINTS: f32 = 8.0;

pub fn faded(colour: Rgba) -> Rgba {
    Rgba { alpha: colour.alpha * INACTIVE_ALPHA_FACTOR, ..colour }
}

pub struct StackedPlacement {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub space: f32,
    pub aligned: bool,
    pub neighbours: AlignedNeighbours,
}

impl LayoutPass<'_> {
    pub fn place_stacked_nodes(&mut self, nodes: &[PanelRow], placement: &StackedPlacement) -> f32 {
        let metrics = self.metrics;
        let property_split = self.property_split;
        let count = nodes.len();
        let mut cursor_y = placement.y;

        for (index, node) in nodes.iter().enumerate() {
            let height = estimate_height(node, property_split, property_split, &metrics);
            let neighbours =
                if placement.aligned { placement.neighbours.in_column(index, count) } else { AlignedNeighbours::NONE };
            let rect = PointRect::new(placement.x, cursor_y, placement.width, height);

            self.place_node(node, rect, property_split, neighbours);
            cursor_y += height;

            if index + 1 < count {
                cursor_y += placement.space;
            }
        }

        cursor_y - placement.y
    }

    pub fn place_node(&mut self, node: &PanelRow, rect: PointRect, split_here: bool, neighbours: AlignedNeighbours) {
        if self.is_hidden(rect) {
            return;
        }

        let starts = (self.draw.items.len(), self.hits.targets.len());

        match node {
            PanelRow::Property { field, label, control, icon, enabled } => {
                let property = PropertyNode {
                    field,
                    path: field.path(),
                    label,
                    control,
                    icon: icon.as_deref(),
                    enabled: *enabled,
                };
                self.place_property(&property, rect, split_here, neighbours);
            }
            PanelRow::Operator { operation, label, icon: Some(icon), enabled }
                if label.is_empty() && is_embossless_icon(Some(icon)) =>
            {
                self.paint_embossless_operator(operation, icon, *enabled, rect);
            }
            PanelRow::Operator { operation, label, icon, enabled } => {
                self.paint_operator(operation, label, icon.as_deref(), *enabled, rect, neighbours);
            }
            PanelRow::Label { text, icon } => {
                self.paint_styled_label(text, icon.as_deref(), LabelAlignment::Left, LabelTone::Normal, rect);
            }
            PanelRow::StyledLabel { text, icon, alignment, tone } => {
                self.paint_styled_label(text, icon.as_deref(), *alignment, *tone, rect);
            }
            PanelRow::Separator | PanelRow::FlexibleSpace => {}
            PanelRow::Picture { picture, .. } => self.paint_picture(*picture, rect),
            PanelRow::Scope { shape, .. } => self.paint_scope(shape, rect),
            PanelRow::Progress { text, fraction } => self.paint_progress(text, *fraction, rect),
            PanelRow::ColourRamp { control_id, stops, active, enabled } => {
                let ramp = RampWidget { control_id, stops, active: *active, enabled: *enabled };
                self.paint_colour_ramp(&ramp, rect);
            }
            PanelRow::CurveMapping { control_id, curves, active_curve, view, enabled } => {
                let curve =
                    CurveWidget { control_id, curves, active_curve: *active_curve, view: *view, enabled: *enabled };
                self.paint_curve_mapping(&curve, rect);
            }
            PanelRow::Row { children, aligned } => {
                let row_neighbours = if *aligned { neighbours } else { AlignedNeighbours::NONE };
                self.place_row(children, rect, *aligned, row_neighbours);
            }
            PanelRow::Bar { children } => self.place_row(children, rect, false, AlignedNeighbours::NONE),
            PanelRow::Presented { look, children } => {
                let within = look.within(self.presented);
                let outer = std::mem::replace(&mut self.presented, within);

                match children.as_slice() {
                    [only] => self.place_node(only, rect, split_here, neighbours),
                    _ => self.place_plain_stack(children, rect),
                }

                self.presented = outer;
            }
            PanelRow::Column { children, aligned, heading } => {
                let placement = StackedPlacement {
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    space: column_space(*aligned, &self.metrics),
                    aligned: *aligned,
                    neighbours,
                };
                match heading {
                    Some(heading) => {
                        let headed = headed_children(children, heading, self.property_split);
                        let outer = std::mem::replace(&mut self.heading, headed.split_heading);

                        self.place_stacked_nodes(&headed.children, &placement);
                        self.heading = outer;
                    }
                    None => {
                        self.place_stacked_nodes(children, &placement);
                    }
                }
            }
            PanelRow::Shown { children, .. } => {
                let placement = StackedPlacement {
                    x: rect.x,
                    y: rect.y,
                    width: rect.width,
                    space: column_space(false, &self.metrics),
                    aligned: false,
                    neighbours: AlignedNeighbours::NONE,
                };
                self.place_stacked_nodes(children, &placement);
            }
            PanelRow::Split { factor, children } => self.place_split(*factor, children, rect),
            PanelRow::Tooltip { text, children } => {
                let outer = self.tooltip_override.replace(text.clone());

                match children.as_slice() {
                    [only] => self.place_node(only, rect, split_here, neighbours),
                    _ => self.place_plain_stack(children, rect),
                }

                self.tooltip_override = outer;
            }
            PanelRow::Pulldown { children } => {
                let outer = std::mem::replace(&mut self.pulldown, true);

                match children.as_slice() {
                    [only] => self.place_node(only, rect, split_here, neighbours),
                    _ => self.place_plain_stack(children, rect),
                }

                self.pulldown = outer;
            }
            PanelRow::Inactive { children } => {
                let outer = std::mem::replace(&mut self.inactive, true);

                self.place_plain_stack(children, rect);
                self.inactive = outer;
            }
            PanelRow::ActiveWhen { children, .. } | PanelRow::EnabledWhen { children, .. } => {
                self.place_plain_stack(children, rect)
            }
            PanelRow::Boxed { children } => self.place_box(children, rect),
            PanelRow::Indented { levels, children } => {
                let indent = f32::from(*levels) * self.metrics.sub_panel_indent;
                let inner = PointRect { x: rect.x + indent, width: (rect.width - indent).max(0.0), ..rect };

                self.place_plain_stack(children, inner);
            }
        }

        if self.recorded.is_some() && is_layout_leaf(node) {
            self.record_leaf(node, rect, (split_here, neighbours), starts);
        }
    }

    fn place_plain_stack(&mut self, children: &[PanelRow], rect: PointRect) {
        let placement = StackedPlacement {
            x: rect.x,
            y: rect.y,
            width: rect.width,
            space: column_space(false, &self.metrics),
            aligned: false,
            neighbours: AlignedNeighbours::NONE,
        };

        self.place_stacked_nodes(children, &placement);
    }

    pub fn place_row(&mut self, children: &[PanelRow], rect: PointRect, aligned: bool, neighbours: AlignedNeighbours) {
        let metrics = self.metrics;
        let property_split = self.property_split;
        let space = row_space(aligned, &metrics);
        let count = children.len();
        if count == 0 {
            return;
        }

        let fixed_widths: Vec<Option<f32>> = children.iter().map(|child| fixed_width(child, &metrics)).collect();
        let fixed_total: f32 = fixed_widths.iter().flatten().sum();
        let total_width: f32 = children
            .iter()
            .zip(&fixed_widths)
            .filter(|(_, fixed)| fixed.is_none())
            .map(|(child, _)| estimate_width(child, &metrics))
            .sum();
        let available = (rect.width - space * (count - 1) as f32 - fixed_total).max(0.0);
        let last_flexible = fixed_widths.iter().rposition(Option::is_none);
        let spacer_count = children.iter().filter(|child| matches!(child, PanelRow::FlexibleSpace)).count();
        let spacer_width = (available - total_width).max(0.0) / spacer_count.max(1) as f32;
        let mut slicer = RowSlicer::new(available, total_width);
        let mut x = rect.x;
        let mut split_left = property_split;

        for (index, (child, fixed)) in children.iter().zip(&fixed_widths).enumerate() {
            let width = match (fixed, child) {
                (Some(width), _) => *width,
                (None, PanelRow::FlexibleSpace) => spacer_width,
                (None, _) if spacer_count > 0 => estimate_width(child, &metrics).min(available),
                (None, _) => slicer.next_width(estimate_width(child, &metrics), last_flexible == Some(index)),
            };
            let splits = split_left && splits_in_row(child);
            let height = estimate_height(child, splits, property_split, &metrics);
            let child_neighbours = if aligned { neighbours.in_row(index, count) } else { AlignedNeighbours::NONE };

            split_left &= !splits;
            self.place_node(child, PointRect::new(x, rect.y, width, height), splits, child_neighbours);
            x += width + space;
        }
    }

    fn place_split(&mut self, factor: f32, children: &[PanelRow], rect: PointRect) {
        let metrics = self.metrics;
        let count = children.len();
        if count == 0 {
            return;
        }

        let outer_property_split = std::mem::replace(&mut self.property_split, false);
        let percentage = if factor > 0.0 { factor } else { 1.0 / count as f32 };
        let available = rect.width - (count - 1) as f32 * metrics.column_space;
        let first_width = (available * percentage).floor().max(0.0);
        let mut carried_fraction = 0.0;
        let mut column_width = first_width;
        let mut x = rect.x;

        for (index, child) in children.iter().enumerate() {
            let height = estimate_height(child, false, false, &metrics);

            self.place_node(child, PointRect::new(x, rect.y, column_width, height), false, AlignedNeighbours::NONE);
            x += column_width + metrics.column_space;

            if index + 1 < count {
                let exact = carried_fraction + (available - first_width) / (count - 1) as f32;

                carried_fraction = exact - exact.floor();
                column_width = exact.floor().max(0.0);
            }
        }

        self.property_split = outer_property_split;
    }

    fn place_box(&mut self, children: &[PanelRow], rect: PointRect) {
        let metrics = self.metrics;
        let radius = self.theme.regular.roundness * metrics.unit;

        self.push_round_box(BoxPaint {
            rect,
            radius,
            corners: RoundedCorners::ALL,
            fill_top: box_inner(),
            fill_bottom: box_inner(),
            outline: box_outline(),
            emboss: emboss_under(false, box_outline()),
        });

        let placement = StackedPlacement {
            x: rect.x + metrics.box_space,
            y: rect.y + metrics.box_space,
            width: (rect.width - 2.0 * metrics.box_space).max(0.0),
            space: metrics.column_space,
            aligned: false,
            neighbours: AlignedNeighbours::NONE,
        };

        self.place_stacked_nodes(children, &placement);
    }

    fn paint_operator(
        &mut self,
        operation: &PressedOperation,
        label: &str,
        icon: Option<&str>,
        enabled: bool,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let control_id = operation.control_id();
        let id = control_id.as_str();
        let theme = self.theme;
        let widget = widget_id_of(id);
        let presented = self.presented;
        let shown_selected = presented.pressed == Some(true) || presented.default_action || presented.alert;
        let flags = WidgetFlags {
            hovered: enabled && self.is_hovered(widget),
            selected: enabled && (self.is_pressed(widget) || shown_selected),
            disabled: !enabled || self.inactive,
            standing: None,
        };
        let colours = match (presented.tab, presented.opens_menu, presented.toolbar_item) {
            (true, _, _) => &theme.tab,
            (false, true, _) => &theme.pulldown,
            (false, false, true) => &theme.toolbar_item,
            (false, false, false) => &theme.tool,
        };
        let mut look = WidgetLook::resolve(colours, flags);

        if presented.alert {
            look.inner = Rgba { alpha: look.inner.alpha, ..alert_fill() };
        }
        if presented.dimmed {
            look.text.alpha *= DISABLED_ALPHA_FACTOR;
            look.mark.alpha *= DISABLED_ALPHA_FACTOR;
        }

        let emboss = emboss_under(neighbours.below, look.outline);

        if self.pulldown {
            self.paint_pulldown_item(label, icon, rect, flags, look.text);
            self.push_hit(HitSpec {
                rect,
                widget,
                kind: WidgetKind::Button,
                control_id: id,
                tooltip: label,
                action: HitAction::RunOperator { operation: operation.clone() },
                enabled,
            });

            return;
        }

        if self.is_editing(widget) {
            self.paint_editing_field(rect, neighbours);
            self.push_hit(HitSpec {
                rect,
                widget,
                kind: WidgetKind::TextField,
                control_id: id,
                tooltip: label,
                action: HitAction::RunOperator { operation: operation.clone() },
                enabled,
            });

            return;
        }

        let boxless = presented.flat == Some(true) || presented.opens_menu;
        let shows_box = !boxless || flags.hovered || flags.selected;

        if shows_box {
            self.push_round_box(BoxPaint {
                rect: neighbours.stitched_rect(rect, self.metrics.pixel),
                radius: colours.roundness * self.metrics.unit,
                corners: neighbours.rounded_corners(),
                fill_top: look.fill_top(),
                fill_bottom: look.fill_bottom(),
                outline: look.outline,
                emboss,
            });
        }

        match presented.text_quarter_turns {
            _ if presented.toolbar_item => {
                self.paint_toolbar_label(label, icon, rect, (look.text, !flags.hovered && !flags.selected));
            }
            0 => {
                let alignment = if presented.text_left { TextAlignment::Left } else { TextAlignment::Center };
                let typed = icon.filter(|_| presented.typed_icon).and_then(typed_icon_colour);
                let icon_colour = typed.map_or(look.text, |colour| {
                    let is_idle = !flags.hovered && !flags.selected;
                    let alpha = if is_idle { look.text.alpha * IDLE_ICON_ALPHA } else { look.text.alpha };

                    Rgba { alpha, ..colour }
                });
                let painted = LabelWithIcon::embossed(label, icon, rect, alignment, look.text).tinted(icon_colour);

                self.paint_label_with_icon(&painted);
            }
            quarter_turns => self.push_turned_label(label, rect, quarter_turns, look.text),
        }

        if presented.arrow == Some(true)
            && let Some(chevron) = menu_chevron(rect, look.text)
        {
            self.push_menu_chevron(chevron);
        }

        self.paint_row_landing(widget, rect, look.text);
        self.push_hit(HitSpec {
            rect,
            widget,
            kind: if presented.opens_menu { WidgetKind::Menu } else { WidgetKind::Button },
            control_id: id,
            tooltip: label,
            action: HitAction::RunOperator { operation: operation.clone() },
            enabled,
        });
    }

    fn paint_row_landing(&mut self, widget: WidgetId, rect: PointRect, colour: Rgba) {
        let Some(landing) = self.states.landing.filter(|landing| landing.widget == widget) else { return };
        let thickness = LANDING_LINE_PIXELS * self.metrics.pixel;
        let line = |y: f32| PointRect::new(rect.x, y, rect.width, thickness);

        match landing.place {
            LayerDropPlace::Above => self.push_flat_box(line(rect.y), 0.0, RoundedCorners::NONE, colour),
            LayerDropPlace::Below => {
                self.push_flat_box(line(rect.max_y() - thickness), 0.0, RoundedCorners::NONE, colour);
            }
            LayerDropPlace::Into => {
                self.push_flat_box(line(rect.y), 0.0, RoundedCorners::NONE, colour);
                self.push_flat_box(line(rect.max_y() - thickness), 0.0, RoundedCorners::NONE, colour);
                self.push_flat_box(
                    PointRect::new(rect.x, rect.y, thickness, rect.height),
                    0.0,
                    RoundedCorners::NONE,
                    colour,
                );
                self.push_flat_box(
                    PointRect::new(rect.max_x() - thickness, rect.y, thickness, rect.height),
                    0.0,
                    RoundedCorners::NONE,
                    colour,
                );
            }
        }
    }

    fn paint_pulldown_item(
        &mut self,
        label: &str,
        icon: Option<&str>,
        rect: PointRect,
        flags: WidgetFlags,
        text: Rgba,
    ) {
        let lit = (flags.hovered || flags.selected) && !flags.disabled;

        if lit {
            self.push_round_box(BoxPaint {
                rect,
                radius: self.theme.menu.roundness * self.metrics.unit,
                corners: RoundedCorners::ALL,
                fill_top: pulldown_item_selected(),
                fill_bottom: pulldown_item_selected(),
                outline: pulldown_item_selected(),
                emboss: None,
            });
        }

        let colour = if lit { pulldown_text_selected() } else { text };

        let painted = LabelWithIcon::embossed(label, icon, rect, TextAlignment::Left, colour);

        self.paint_label_with_icon(&painted);
    }

    fn paint_toolbar_label(&mut self, label: &str, icon: Option<&str>, rect: PointRect, drawn: (Rgba, bool)) {
        let (colour, is_idle) = drawn;
        let side = TOOLBAR_ICON_FACTOR * self.metrics.icon_size;
        let column = (TOOLBAR_COLUMN_FACTOR * side).min(rect.width);

        if let Some(icon) = icon {
            let icon_rect = PointRect::new(
                (rect.x + 0.5 * (column - side)).round(),
                (rect.y + 0.5 * (rect.height - side)).round(),
                side,
                side,
            );

            self.push_tool_icon(icon_rect, icon, colour, is_idle);
        }
        if !label.is_empty() {
            let text_rect = PointRect::new(rect.x + column, rect.y, (rect.width - column).max(0.0), rect.height);

            self.push_text(label, text_rect, TextAlignment::Left, colour);
        }
    }

    fn push_turned_label(&mut self, label: &str, content_rect: PointRect, quarter_turns: u8, colour: Rgba) {
        let rect = self.region_rect(content_rect);
        let centre_offset = 0.5 * (self.text_ascent_points + self.text_descent_points);
        let padding = TURNED_LABEL_PADDING_POINTS;
        let baseline_origin = match quarter_turns {
            UPWARD_QUARTER_TURNS => {
                RegionPoint { x: (rect.x + 0.5 * rect.width + centre_offset).round(), y: rect.max_y() - padding }
            }
            _ => RegionPoint { x: (rect.x + 0.5 * rect.width - centre_offset).round(), y: rect.y + padding },
        };
        let run = TextRun {
            baseline_origin,
            text: label.to_owned(),
            size_points: self.metrics.text_size,
            colour,
            clip: Some(rect),
            style: self.atlas.worn_style(),
        };

        self.draw.push(DrawItem::StyledText(StyledTextRun { run, face: TextFace::Interface, quarter_turns }));
    }
}
