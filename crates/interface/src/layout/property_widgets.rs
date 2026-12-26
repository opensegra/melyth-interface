use crate::fields::panel_field::PanelField;
use crate::hit_path::hit_list::{HitAction, WidgetId, WidgetKind};
use crate::hit_path::menu_choice::parse_operation_choices;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::WidgetColours;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::PointRect;

use crate::components::column_heading::takes_split_heading;
use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::layout_colours::{DRAG_SHADOW_ALPHA, TRANSPARENT, emboss_under};
use crate::layout::layout_pass::{BoxPaint, HitSpec, LayoutPass};
use crate::layout::node_size_estimate::{RowSlicer, grid_row_count};
use crate::layout::shown_value_text::{
    chosen_option_index, element_number_of, element_suffix, number_of, write_number_text, write_shown_number_text,
};
use crate::layout::widget_identity::{widget_id_of, widget_id_of_element};
use crate::layout::widget_look::{WidgetFlags, WidgetLook, off_state_icon_tint};
use crate::layout::widget_shape_presets::{menu_arrow_text_room_points, menu_chevron, number_arrow_polygon};
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::interface_theme::text_caret::text_caret_colour;

const CHECKMARK_ICON: &str = "CHECKMARK";
const NUMBER_HANDLE_HEIGHT_FACTOR: f32 = 0.7;
const NUMBER_HANDLE_WIDTH_SHARE: f32 = 3.0;
const TEXT_CURSOR_WIDTH_LINES: f32 = 2.0;
const ID_POINTER_CLEAR_ICON: &str = "PANEL_CLOSE";
const ID_POINTER_CLEAR_ELEMENT: u8 = 1;
const PLACEHOLDER_ALPHA: f32 = 0.33;
const EMBOSSED_ICON_INSET_FACTOR: f32 = 4.0;
const EMBOSSLESS_ICON_INSET_FACTOR: f32 = 2.0;
const ICON_PADDING_FACTOR: f32 = 2.0;
const ICON_ONLY_POPOVER_SLACK_POINTS: f32 = 2.0;
const SELECTION_RIGHT_SLACK_POINTS: f32 = 2.0;
pub const DISABLED_COLOUR_ALPHA_FACTOR: f32 = 0.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetEmboss {
    On,
    Off,
}

pub struct LabelWithIcon<'paint> {
    pub label: &'paint str,
    pub icon: Option<&'paint str>,
    pub rect: PointRect,
    pub alignment: TextAlignment,
    pub text_colour: Rgba,
    pub icon_tint: Rgba,
    pub emboss: WidgetEmboss,
}

impl<'paint> LabelWithIcon<'paint> {
    pub fn embossed(
        label: &'paint str,
        icon: Option<&'paint str>,
        rect: PointRect,
        alignment: TextAlignment,
        colour: Rgba,
    ) -> Self {
        Self { label, icon, rect, alignment, text_colour: colour, icon_tint: colour, emboss: WidgetEmboss::On }
    }

    pub fn embossless(
        label: &'paint str,
        icon: Option<&'paint str>,
        rect: PointRect,
        alignment: TextAlignment,
        colour: Rgba,
    ) -> Self {
        Self { label, icon, rect, alignment, text_colour: colour, icon_tint: colour, emboss: WidgetEmboss::Off }
    }

    pub fn tinted(mut self, icon_tint: Rgba) -> Self {
        self.icon_tint = icon_tint;

        self
    }
}

struct IdPointerLook<'node> {
    placeholder: &'node str,
    icon: &'node str,
}

pub struct PropertyNode<'node> {
    pub field: &'node PanelField,
    pub path: &'node str,
    pub label: &'node str,
    pub control: &'node PropertyControl,
    pub icon: Option<&'node str>,
    pub enabled: bool,
}

#[derive(Clone, Copy)]
struct VectorShape<'node> {
    length: u8,
    precision: u8,
    unit: Option<&'node str>,
}

struct NumberCell<'cell> {
    rect: PointRect,
    widget: WidgetId,
    label: &'cell str,
    slider_factor: Option<f32>,
    neighbours: AlignedNeighbours,
    enabled: bool,
}

impl LayoutPass<'_> {
    pub fn place_property(
        &mut self,
        property: &PropertyNode<'_>,
        rect: PointRect,
        split_here: bool,
        neighbours: AlignedNeighbours,
    ) {
        let is_toggle = matches!(property.control, PropertyControl::Toggle);
        let is_icon_only = property.label.is_empty() && property.icon.is_some();
        let splits = split_here && !is_icon_only && (is_toggle || !property.label.is_empty());
        let takes_heading = splits && takes_split_heading(property.control, property.label, property.icon);
        let heading = if takes_heading { self.heading.take() } else { None };

        if !splits {
            self.paint_property_value(property, rect, true, neighbours);
            return;
        }

        let space = self.metrics.column_space;
        let label_width = ((rect.width - space) * self.metrics.split_factor).floor().max(0.0);
        let value_rect = PointRect::new(
            rect.x + label_width + space,
            rect.y,
            (rect.width - label_width - space).max(0.0),
            rect.height,
        );

        let label_column = PointRect::new(rect.x, rect.y, label_width, rect.height);

        match heading {
            Some(heading) => self.paint_heading(&heading, property.enabled, label_column),
            _ if !is_toggle => self.paint_split_labels(property, label_column),
            _ => {}
        }

        self.paint_property_value(property, value_rect, is_toggle, neighbours);
    }

    fn paint_heading(&mut self, heading: &str, enabled: bool, label_column: PointRect) {
        let colour = if enabled { self.theme.text } else { self.theme.text_dimmed };
        let pixel = self.metrics.pixel;
        let row = PointRect::new(
            label_column.x + pixel,
            label_column.y,
            (label_column.width - 2.0 * pixel).max(0.0),
            self.metrics.unit,
        );

        self.push_text(heading, row, TextAlignment::Right, colour);
    }

    fn paint_split_labels(&mut self, property: &PropertyNode<'_>, label_column: PointRect) {
        let colour = if property.enabled { self.theme.text } else { self.theme.text_dimmed };
        let unit = self.metrics.unit;
        let pixel = self.metrics.pixel;
        let text_x = label_column.x + pixel;
        let text_width = (label_column.width - 2.0 * pixel).max(0.0);
        let PropertyControl::Vector { length, .. } = property.control else {
            let row = PointRect::new(text_x, label_column.y, text_width, unit);

            self.push_text(property.label, row, TextAlignment::Right, colour);

            return;
        };

        let mut label_text = std::mem::take(&mut self.scratch_text);

        for element in 0..usize::from(*length) {
            let row = PointRect::new(text_x, label_column.y + element as f32 * unit, text_width, unit);
            if self.is_hidden(row) {
                continue;
            }

            label_text.clear();
            if element == 0 {
                label_text.push_str(property.label);
                label_text.push(' ');
            }

            label_text.push_str(element_suffix(element));
            self.push_text(&label_text, row, TextAlignment::Right, colour);
        }

        self.scratch_text = label_text;
    }

    fn paint_property_value(
        &mut self,
        property: &PropertyNode<'_>,
        rect: PointRect,
        shows_label: bool,
        neighbours: AlignedNeighbours,
    ) {
        let shown = self.shown_value_of(property.path);
        let label = if shows_label { property.label } else { "" };

        match property.control {
            PropertyControl::Toggle => match property.icon {
                Some(icon) if property.label.is_empty() => self.paint_icon_toggle(property, icon, shown, rect),
                _ => self.paint_checkbox(property, label, shown, rect),
            },
            PropertyControl::Number { precision, unit, .. } => {
                let mut number_text = std::mem::take(&mut self.scratch_text);

                write_shown_number_text(&mut number_text, shown, *precision, unit.as_deref());
                self.scratch_text = number_text;

                let widget = widget_id_of(property.path);
                let cell =
                    NumberCell { rect, widget, label, slider_factor: None, neighbours, enabled: property.enabled };

                self.paint_number_cell(&cell);
                self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Number);
            }
            PropertyControl::Slider { minimum, maximum, precision, unit } => {
                let mut number_text = std::mem::take(&mut self.scratch_text);

                write_shown_number_text(&mut number_text, shown, *precision, unit.as_deref());
                self.scratch_text = number_text;

                let range = maximum - minimum;
                let slider_factor = number_of(shown)
                    .map(|number| if range > 0.0 { ((number - minimum) / range).clamp(0.0, 1.0) as f32 } else { 0.0 });
                let widget = widget_id_of(property.path);
                let cell = NumberCell { rect, widget, label, slider_factor, neighbours, enabled: property.enabled };

                self.paint_number_cell(&cell);
                self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Slider);
            }
            PropertyControl::Choice { options, expanded: false } => {
                self.paint_menu_button(property, options, shown, rect, neighbours);
            }
            PropertyControl::Choice { options, expanded: true } => {
                self.paint_option_row(property, options, shown, rect, neighbours);
            }
            PropertyControl::ChoiceGrid { options, columns } => {
                self.paint_choice_grid(property, options, *columns, shown, rect, neighbours);
            }
            PropertyControl::Colour { has_alpha } => self.paint_swatch(property, *has_alpha, shown, rect, neighbours),
            PropertyControl::ColourWheel => self.paint_colour_wheel(property, shown, rect),
            PropertyControl::PaletteSwatch { is_active } => {
                self.paint_palette_swatch(property, *is_active, shown, rect);
            }
            PropertyControl::Vector { length, precision, unit, .. } => {
                let shape = VectorShape { length: *length, precision: *precision, unit: unit.as_deref() };
                self.paint_vector(property, label, shape, shown, rect, neighbours);
            }
            PropertyControl::Text | PropertyControl::Search { .. } => {
                self.paint_text_field(property, shown, rect, neighbours);
            }
            PropertyControl::IconView { options, pictures } => {
                self.paint_icon_view(property, options, pictures, shown, rect, neighbours);
            }
            PropertyControl::IdPointer { placeholder, icon } => {
                let pointer = IdPointerLook { placeholder, icon };
                self.paint_id_pointer(property, &pointer, shown, rect, neighbours);
            }
        }
    }

    fn widget_flags(&self, widget: WidgetId, enabled: bool, selected_by_value: bool) -> WidgetFlags {
        WidgetFlags {
            hovered: enabled && self.is_hovered(widget),
            selected: selected_by_value || (enabled && self.is_pressed(widget)),
            disabled: !enabled || self.inactive,
        }
    }

    pub fn paint_widget_box(
        &mut self,
        rect: PointRect,
        look: &WidgetLook,
        colours: &WidgetColours,
        neighbours: AlignedNeighbours,
    ) {
        let emboss = emboss_under(neighbours.below, look.outline);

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

    pub fn push_property_hit(
        &mut self,
        property: &PropertyNode<'_>,
        shown: &ShownValue,
        element: Option<u8>,
        rect: PointRect,
        widget: WidgetId,
        kind: WidgetKind,
    ) {
        let action = match property.control {
            PropertyControl::Choice { options, .. } if property.path.is_empty() => {
                HitAction::ChooseOperation { choices: parse_operation_choices(options) }
            }
            _ => HitAction::SetProperty {
                field: property.field.clone(),
                control: property.control.clone(),
                current: shown.clone(),
                element,
            },
        };

        let named = if property.path.is_empty() { operator_menu_id(property.control) } else { None };

        self.push_hit(HitSpec {
            rect,
            widget,
            kind,
            control_id: named.as_deref().unwrap_or(property.path),
            tooltip: property.label,
            action,
            enabled: property.enabled,
        });
    }

    fn paint_checkbox(&mut self, property: &PropertyNode<'_>, label: &str, shown: &ShownValue, rect: PointRect) {
        let theme = self.theme;
        let widget = widget_id_of(property.path);
        let checked = matches!(shown, ShownValue::Flag(true));
        let look = WidgetLook::resolve(&theme.option, self.widget_flags(widget, property.enabled, checked));
        let delta = ((rect.height - 2.0 * self.metrics.pixel) / 6.0).floor();
        let side = (rect.height - 2.0 * delta).max(0.0);
        let square = PointRect::new(rect.x, rect.y + delta, side, side);

        self.push_round_box(BoxPaint {
            rect: square,
            radius: theme.option.roundness * side,
            corners: RoundedCorners::ALL,
            fill_top: look.fill_top(),
            fill_bottom: look.fill_bottom(),
            outline: look.outline,
            emboss: emboss_under(false, look.outline),
        });
        if checked {
            self.push_icon(square, CHECKMARK_ICON, look.mark);
        }

        let label_x = square.max_x() + delta * 0.9;
        let label_rect = PointRect::new(label_x, rect.y, (rect.max_x() - label_x).max(0.0), rect.height);

        self.push_text(label, label_rect, TextAlignment::Left, look.text);

        self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Toggle);
    }

    fn paint_number_cell(&mut self, cell: &NumberCell<'_>) {
        if self.is_editing(cell.widget) {
            self.paint_editing_field(cell.rect, cell.neighbours);
            return;
        }

        let theme = self.theme;
        let colours = if cell.slider_factor.is_some() { &theme.slider } else { &theme.number };
        let flags = self.widget_flags(cell.widget, cell.enabled, false);
        let look = WidgetLook::resolve(colours, flags);
        let rect = cell.rect;

        if self.is_dragging(cell.widget) {
            self.paint_drag_shadow(rect, colours.roundness * self.metrics.unit);
        }

        match (cell.slider_factor, flags.hovered) {
            (Some(factor), _) => self.paint_slider_body(rect, factor, &look, colours, cell.neighbours),
            (None, true) => self.paint_number_zones(rect, &look, colours, cell.neighbours),
            (None, false) => self.paint_widget_box(rect, &look, colours, cell.neighbours),
        }

        let padding = self.metrics.number_padding_factor * rect.height;
        let text_rect = PointRect::new(rect.x + padding, rect.y, (rect.width - 2.0 * padding).max(0.0), rect.height);
        let number_text = std::mem::take(&mut self.scratch_text);

        if cell.label.is_empty() {
            self.push_text(&number_text, text_rect, TextAlignment::Center, look.text);
        } else {
            let number_width = self.atlas.measure_width_points(&number_text, self.metrics.text_size);
            let label_width = (text_rect.width - number_width - self.metrics.text_padding * 0.5).max(0.0);

            self.push_text(&number_text, text_rect, TextAlignment::Right, look.text);

            let label_rect = PointRect::new(text_rect.x, rect.y, label_width, rect.height);

            self.push_text(cell.label, label_rect, TextAlignment::Left, look.text);
        }

        self.scratch_text = number_text;
    }

    fn paint_number_zones(
        &mut self,
        rect: PointRect,
        look: &WidgetLook,
        colours: &WidgetColours,
        neighbours: AlignedNeighbours,
    ) {
        let pixel = self.metrics.pixel;
        let stitched = neighbours.stitched_rect(rect, pixel);
        let radius = colours.roundness * self.metrics.unit;
        let corners = neighbours.rounded_corners();
        let handle_width =
            (stitched.width / NUMBER_HANDLE_WIDTH_SHARE).min(stitched.height * NUMBER_HANDLE_HEIGHT_FACTOR);
        let left_zone = PointRect::new(stitched.x, stitched.y, handle_width + pixel, stitched.height);
        let right_start = stitched.max_x() - handle_width - pixel;
        let right_zone = PointRect::new(right_start, stitched.y, stitched.max_x() - right_start, stitched.height);
        let middle_start = stitched.x + handle_width - pixel;
        let middle_end = stitched.max_x() - handle_width + pixel;
        let left_corners = RoundedCorners(corners.0 & (RoundedCorners::TOP_LEFT.0 | RoundedCorners::BOTTOM_LEFT.0));
        let right_corners = RoundedCorners(corners.0 & (RoundedCorners::TOP_RIGHT.0 | RoundedCorners::BOTTOM_RIGHT.0));

        self.push_zone_fill(left_zone, radius, left_corners, look);
        self.push_zone_fill(
            PointRect::new(middle_start, stitched.y, (middle_end - middle_start).max(0.0), stitched.height),
            0.0,
            RoundedCorners::NONE,
            look,
        );
        self.push_zone_fill(right_zone, radius, right_corners, look);
        self.push_polygon(number_arrow_polygon(left_zone, true, look.text));
        self.push_polygon(number_arrow_polygon(right_zone, false, look.text));
        self.push_round_box(BoxPaint {
            rect: stitched,
            radius,
            corners,
            fill_top: TRANSPARENT,
            fill_bottom: TRANSPARENT,
            outline: look.outline,
            emboss: emboss_under(neighbours.below, look.outline),
        });
    }

    fn push_zone_fill(&mut self, rect: PointRect, radius: f32, corners: RoundedCorners, look: &WidgetLook) {
        self.push_round_box(BoxPaint {
            rect,
            radius,
            corners,
            fill_top: look.fill_top(),
            fill_bottom: look.fill_bottom(),
            outline: TRANSPARENT,
            emboss: None,
        });
    }

    fn paint_drag_shadow(&mut self, rect: PointRect, radius: f32) {
        const SHADOW_STEPS: usize = 3;
        const SHADOW_REACH_POINTS: f32 = 3.0;

        for step in (0..SHADOW_STEPS).rev() {
            let spread = SHADOW_REACH_POINTS * (step + 1) as f32 / SHADOW_STEPS as f32;
            let alpha = DRAG_SHADOW_ALPHA * (1.0 - step as f32 / SHADOW_STEPS as f32);
            let ring =
                PointRect::new(rect.x - spread, rect.y - spread, rect.width + 2.0 * spread, rect.height + 2.0 * spread);

            self.push_round_box(BoxPaint {
                rect: ring,
                radius: radius + spread,
                corners: RoundedCorners::ALL,
                fill_top: Rgba::new(0.0, 0.0, 0.0, alpha),
                fill_bottom: Rgba::new(0.0, 0.0, 0.0, alpha),
                outline: TRANSPARENT,
                emboss: None,
            });
        }
    }

    fn paint_slider_body(
        &mut self,
        rect: PointRect,
        factor: f32,
        look: &WidgetLook,
        colours: &WidgetColours,
        neighbours: AlignedNeighbours,
    ) {
        let stitched = neighbours.stitched_rect(rect, self.metrics.pixel);
        let radius = colours.roundness * self.metrics.unit;
        let corners = neighbours.rounded_corners();
        let filled_width = factor * stitched.width;
        let least_width = 2.0 * radius;

        self.push_round_box(BoxPaint {
            rect: stitched,
            radius,
            corners,
            fill_top: look.fill_top(),
            fill_bottom: look.fill_bottom(),
            outline: TRANSPARENT,
            emboss: emboss_under(neighbours.below, look.outline),
        });
        if filled_width > 0.0 {
            let left_corners = RoundedCorners(corners.0 & (RoundedCorners::TOP_LEFT.0 | RoundedCorners::BOTTOM_LEFT.0));
            let (fill_width, fill_corners, shown_share) = if filled_width > stitched.width - radius {
                (filled_width.min(stitched.width), corners, 1.0)
            } else if filled_width > least_width {
                (filled_width, left_corners, 1.0)
            } else {
                (least_width, left_corners, filled_width / least_width)
            };
            let (fill_top, fill_bottom) = look.mark_fills();
            let shown = |colour: Rgba| Rgba { alpha: colour.alpha * shown_share, ..colour };

            self.push_round_box(BoxPaint {
                rect: PointRect::new(stitched.x, stitched.y, fill_width, stitched.height),
                radius,
                corners: fill_corners,
                fill_top: shown(fill_top),
                fill_bottom: shown(fill_bottom),
                outline: TRANSPARENT,
                emboss: None,
            });
        }

        self.push_round_box(BoxPaint {
            rect: stitched,
            radius,
            corners,
            fill_top: TRANSPARENT,
            fill_bottom: TRANSPARENT,
            outline: look.outline,
            emboss: None,
        });
    }

    pub(super) fn paint_editing_field(&mut self, rect: PointRect, neighbours: AlignedNeighbours) {
        let theme = self.theme;
        let states = self.states;
        let editing = &states.editing;
        let look = WidgetLook::resolve(&theme.text_field, WidgetFlags { selected: true, ..WidgetFlags::default() });
        let padding = self.metrics.text_padding;
        let text_rect = PointRect::new(rect.x + padding, rect.y, (rect.width - 2.0 * padding).max(0.0), rect.height);
        let size_points = self.metrics.text_size;
        let pixel = self.metrics.pixel;
        let cursor_byte = byte_index_of_char(&editing.text, editing.cursor_chars);
        let cursor_x = text_rect.x + self.atlas.measure_width_points(&editing.text[..cursor_byte], size_points);

        self.paint_widget_box(rect, &look, &theme.text_field, neighbours);
        if let Some(selection_start) = editing.selection_start_chars.filter(|start| *start != editing.cursor_chars) {
            let start_byte = byte_index_of_char(&editing.text, selection_start);
            let start_x = text_rect.x + self.atlas.measure_width_points(&editing.text[..start_byte], size_points);
            let selection_left = start_x.min(cursor_x);
            let selection_right = start_x.max(cursor_x).min(rect.max_x() - SELECTION_RIGHT_SLACK_POINTS);
            let selection_rect = PointRect::new(
                selection_left,
                rect.y + pixel,
                (selection_right - selection_left).max(0.0),
                (rect.height - 2.0 * pixel).max(0.0),
            );

            self.push_flat_box(selection_rect, 0.0, RoundedCorners::NONE, theme.text_field.item);
        }

        self.push_clipped_text(&editing.text, text_rect.x, text_rect, look.text);
        self.push_vertical_line(
            cursor_x,
            rect.y + pixel,
            rect.max_y() - pixel,
            TEXT_CURSOR_WIDTH_LINES * pixel,
            text_caret_colour(),
        );
    }

    fn paint_icon_view(
        &mut self,
        property: &PropertyNode<'_>,
        options: &[ChoiceOption],
        pictures: &[u64],
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let theme = self.theme;
        let widget = widget_id_of(property.path);
        let look = WidgetLook::resolve(&theme.menu, self.widget_flags(widget, property.enabled, false));
        let picture = chosen_option_index(options, shown).and_then(|index| pictures.get(index)).copied();

        self.paint_widget_box(rect, &look, &theme.menu, neighbours);
        if let Some(picture) = picture {
            self.paint_picture(picture, rect);
        }

        self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Menu);
    }

    fn paint_menu_button(
        &mut self,
        property: &PropertyNode<'_>,
        options: &[ChoiceOption],
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let theme = self.theme;
        let widget = widget_id_of(property.path);
        let look = WidgetLook::resolve(&theme.menu, self.widget_flags(widget, property.enabled, false));
        let chosen = chosen_option_index(options, shown).and_then(|index| options.get(index));
        let mut text_x = rect.x + self.metrics.text_padding;

        self.paint_widget_box(rect, &look, &theme.menu, neighbours);
        if let Some(icon) = property.icon.filter(|_| property.label.is_empty()) {
            let icon_rect = self.icon_rect_at(self.icon_left_x(rect, WidgetEmboss::On), rect);
            let wears_arrow = rect.width >= rect.height + ICON_ONLY_POPOVER_SLACK_POINTS;

            self.push_icon(icon_rect, icon, look.text);
            if wears_arrow {
                self.paint_menu_arrow(rect, look.mark);
            }

            self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Menu);

            return;
        }
        if let Some(icon) = chosen.and_then(|option| option.icon.as_deref()) {
            let icon_rect = self.icon_rect_at(self.icon_left_x(rect, WidgetEmboss::On), rect);

            self.push_icon(icon_rect, icon, look.text);
            text_x = self.text_x_after_icon(rect);
        }

        self.paint_menu_arrow(rect, look.mark);

        let chosen_label = match (chosen, shown) {
            (Some(option), _) => option.label.as_str(),
            (None, ShownValue::Choice(identifier)) => identifier.as_str(),
            _ => "",
        };
        let text_room = menu_arrow_text_room_points(rect.height);
        let text_rect = PointRect::new(text_x, rect.y, (rect.max_x() - text_room - text_x).max(0.0), rect.height);

        self.push_text(chosen_label, text_rect, TextAlignment::Left, look.text);

        self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Menu);
    }

    pub fn icon_rect_at(&self, x: f32, rect: PointRect) -> PointRect {
        let side = self.metrics.icon_size;

        PointRect::new(x, rect.y + 0.5 * (rect.height - side), side, side)
    }

    pub fn icon_left_x(&self, rect: PointRect, emboss: WidgetEmboss) -> f32 {
        let factor = match emboss {
            WidgetEmboss::On => EMBOSSED_ICON_INSET_FACTOR,
            WidgetEmboss::Off => EMBOSSLESS_ICON_INSET_FACTOR,
        };

        rect.x + factor * self.metrics.scale_roots.ui_scale_factor
    }

    pub fn text_x_after_icon(&self, rect: PointRect) -> f32 {
        let taken = self.metrics.icon_size + ICON_PADDING_FACTOR * self.metrics.scale_roots.ui_scale_factor;

        rect.x + taken.round()
    }

    fn paint_menu_arrow(&mut self, rect: PointRect, colour: Rgba) {
        if let Some(chevron) = menu_chevron(rect, colour) {
            self.push_menu_chevron(chevron);
        }
    }

    fn paint_choice_grid(
        &mut self,
        property: &PropertyNode<'_>,
        options: &[ChoiceOption],
        columns: u8,
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let rows = grid_row_count(options.len(), columns);
        let columns = usize::from(columns).max(1);
        let band_height = (rect.height / rows as f32).floor();

        for (row, band_options) in options.chunks(columns).enumerate() {
            let top = rect.y + row as f32 * band_height;
            let height = if row + 1 == rows { rect.max_y() - top } else { band_height };
            let band = PointRect::new(rect.x, top, rect.width, height);

            self.paint_option_band(property, band_options, row * columns, shown, band, neighbours.in_column(row, rows));
        }
    }

    fn paint_option_row(
        &mut self,
        property: &PropertyNode<'_>,
        options: &[ChoiceOption],
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        self.paint_option_band(property, options, 0, shown, rect, neighbours);
    }

    fn paint_option_band(
        &mut self,
        property: &PropertyNode<'_>,
        options: &[ChoiceOption],
        first_element: usize,
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let theme = self.theme;
        let chosen = chosen_option_index(options, shown);
        let count = options.len();
        let mut slicer = RowSlicer::new(rect.width, count as f32);
        let mut x = rect.x;

        for (index, option) in options.iter().enumerate() {
            let width = slicer.next_width(1.0, index + 1 == count);
            let option_rect = PointRect::new(x, rect.y, width, rect.height);

            x += width;
            let Ok(element) = u8::try_from(first_element + index) else { break };

            let widget = widget_id_of_element(property.path, element);
            let usable = property.enabled && option.arrives.is_none();
            let flags = self.widget_flags(widget, usable, chosen == Some(index));
            let look = WidgetLook::resolve(&theme.radio, flags);

            self.paint_widget_box(option_rect, &look, &theme.radio, neighbours.in_row(index, count));

            let painted = LabelWithIcon::embossed(
                &option.label,
                option.icon.as_deref(),
                option_rect,
                TextAlignment::Center,
                look.text,
            )
            .tinted(off_state_icon_tint(&look, flags));

            self.paint_label_with_icon(&painted);

            match &option.arrives {
                Some(issue) => {
                    let tooltip = arriving_option_tooltip(option, issue);
                    self.push_hit(HitSpec {
                        rect: option_rect,
                        widget,
                        kind: WidgetKind::Toggle,
                        control_id: property.path,
                        tooltip: &tooltip,
                        action: HitAction::ShowTooltip,
                        enabled: true,
                    });
                }
                None => {
                    self.push_property_hit(
                        property,
                        shown,
                        Some(element),
                        option_rect,
                        widget,
                        WidgetKind::ChoiceOption,
                    );
                    if let (Some(tooltip), None) = (&option.tooltip, &self.tooltip_override)
                        && let Some(pushed) = self.hits.targets.last_mut()
                    {
                        pushed.tooltip = Some(tooltip.clone());
                    }
                }
            }
        }
    }

    pub fn paint_label_with_icon(&mut self, painted: &LabelWithIcon<'_>) {
        let padding = self.metrics.text_padding;
        let rect = painted.rect;
        let Some(icon_name) = painted.icon else {
            let text_rect =
                PointRect::new(rect.x + padding, rect.y, (rect.width - 2.0 * padding).max(0.0), rect.height);

            self.push_text(painted.label, text_rect, painted.alignment, painted.text_colour);

            return;
        };

        if painted.label.is_empty() {
            let icon_rect = self.icon_rect_at(rect.x + 0.5 * (rect.width - self.metrics.icon_size), rect);

            self.push_icon(icon_rect, icon_name, painted.icon_tint);

            return;
        }

        let icon_rect = self.icon_rect_at(self.icon_left_x(rect, painted.emboss), rect);

        self.push_icon(icon_rect, icon_name, painted.icon_tint);

        let text_x = self.text_x_after_icon(rect);
        let text_rect = PointRect::new(text_x, rect.y, (rect.max_x() - padding - text_x).max(0.0), rect.height);

        self.push_text(painted.label, text_rect, painted.alignment, painted.text_colour);
    }

    fn paint_vector(
        &mut self,
        property: &PropertyNode<'_>,
        label: &str,
        shape: VectorShape<'_>,
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let VectorShape { length, precision, unit: shown_unit } = shape;
        let unit = self.metrics.unit;
        let count = usize::from(length);
        let mut y = rect.y;

        if !label.is_empty() {
            let label_rect = PointRect::new(rect.x, y, rect.width, unit);
            let colour = if property.enabled { self.theme.text } else { self.theme.text_dimmed };

            if !self.is_hidden(label_rect) {
                self.push_text(label, label_rect, TextAlignment::Left, colour);
            }

            y += unit;
        }

        for element in 0..length {
            let index = usize::from(element);
            let cell_rect = PointRect::new(rect.x, y + index as f32 * unit, rect.width, unit);
            if self.is_hidden(cell_rect) {
                continue;
            }

            let mut number_text = std::mem::take(&mut self.scratch_text);

            match element_number_of(shown, index) {
                Some(number) => write_number_text(&mut number_text, number, precision, shown_unit),
                None => number_text.clear(),
            }

            self.scratch_text = number_text;

            let widget = widget_id_of_element(property.path, element);
            let cell_label = if label.is_empty() { "" } else { element_suffix(index) };
            let cell = NumberCell {
                rect: cell_rect,
                widget,
                label: cell_label,
                slider_factor: None,
                neighbours: neighbours.in_column(index, count),
                enabled: property.enabled,
            };

            self.paint_number_cell(&cell);
            self.push_property_hit(property, shown, Some(element), cell_rect, widget, WidgetKind::Number);
        }
    }

    fn paint_text_field(
        &mut self,
        property: &PropertyNode<'_>,
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let widget = widget_id_of(property.path);

        if self.is_editing(widget) {
            self.paint_editing_field(rect, neighbours);
        } else {
            let theme = self.theme;
            let look = WidgetLook::resolve(&theme.text_field, self.widget_flags(widget, property.enabled, false));

            self.paint_widget_box(rect, &look, &theme.text_field, neighbours);

            let shown_text = match shown {
                ShownValue::Text(text) => text.as_str(),
                _ => "",
            };

            let painted = LabelWithIcon::embossed(shown_text, property.icon, rect, TextAlignment::Left, look.text);

            self.paint_label_with_icon(&painted);
        }

        let reported = self.typed_so_far(widget, shown);

        self.push_property_hit(property, &reported, None, rect, widget, WidgetKind::TextField);
    }

    fn typed_so_far(&self, widget: WidgetId, shown: &ShownValue) -> ShownValue {
        if self.is_editing(widget) {
            return ShownValue::Text(self.states.editing.text.clone());
        }

        shown.clone()
    }

    fn paint_id_pointer(
        &mut self,
        property: &PropertyNode<'_>,
        pointer: &IdPointerLook<'_>,
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let widget = widget_id_of(property.path);
        let name = match shown {
            ShownValue::Text(text) => text.as_str(),
            _ => "",
        };

        if self.is_editing(widget) {
            let reported = self.typed_so_far(widget, shown);

            self.paint_editing_field(rect, neighbours);
            self.push_property_hit(property, &reported, None, rect, widget, WidgetKind::TextField);

            return;
        }

        let theme = self.theme;
        let look = WidgetLook::resolve(&theme.text_field, self.widget_flags(widget, property.enabled, false));
        let clear_width = if name.is_empty() { 0.0 } else { rect.height };
        let field = PointRect { width: (rect.width - clear_width).max(0.0), ..rect };
        let icon_rect = self.icon_rect_at(self.icon_left_x(field, WidgetEmboss::On), field);
        let text_x = self.text_x_after_icon(field);
        let text_rect =
            PointRect::new(text_x, rect.y, (field.max_x() - self.metrics.text_padding - text_x).max(0.0), rect.height);
        let (text, text_colour) = if name.is_empty() {
            (pointer.placeholder, Rgba { alpha: look.text.alpha * PLACEHOLDER_ALPHA, ..look.text })
        } else {
            (name, look.text)
        };

        self.paint_widget_box(rect, &look, &theme.text_field, neighbours);
        self.push_icon(icon_rect, pointer.icon, look.text);
        self.push_text(text, text_rect, TextAlignment::Left, text_colour);
        self.push_property_hit(property, shown, None, rect, widget, WidgetKind::TextField);

        if clear_width > 0.0 {
            let clear_rect = PointRect::new(field.max_x(), rect.y, clear_width, rect.height);
            let clear_icon = self.icon_rect_at(clear_rect.x + 0.5 * (clear_width - self.metrics.icon_size), clear_rect);
            let clear_widget = widget_id_of_element(property.path, ID_POINTER_CLEAR_ELEMENT);

            self.push_icon(clear_icon, ID_POINTER_CLEAR_ICON, look.text);
            self.push_property_hit(
                property,
                shown,
                Some(ID_POINTER_CLEAR_ELEMENT),
                clear_rect,
                clear_widget,
                WidgetKind::Button,
            );
        }
    }
}

fn byte_index_of_char(text: &str, char_count: usize) -> usize {
    text.char_indices().nth(char_count).map_or(text.len(), |(byte_index, _)| byte_index)
}

pub fn arriving_option_tooltip(option: &ChoiceOption, issue: &str) -> String {
    match &option.tooltip {
        Some(tooltip) => format!("{tooltip}\nArrives in {issue}"),
        None => format!("{}: arrives in {issue}", option.label),
    }
}

fn operator_menu_id(control: &PropertyControl) -> Option<String> {
    let PropertyControl::Choice { options, .. } = control else {
        return None;
    };

    let first = options.first()?;
    let (namespace, _) = first.identifier.rsplit_once('.')?;
    let shared = options
        .iter()
        .all(|option| option.identifier.strip_prefix(namespace).is_some_and(|rest| rest.starts_with('.')));

    shared.then(|| namespace.to_owned())
}
