use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::TextEditing;
use crate::interface_widgets::text_editing::selected_char_range;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_widget::{HeaderControl, NumberFace, NumberFill, number_colours_of, widget_box_of};
use crate::layout::layout_colours::TRANSPARENT;
use crate::layout::text_icon_pad::OPERATOR_PAD;
use crate::layout::widget_look::{WidgetFlags, WidgetLook};
use melyth_foundation::interface_theme::text_caret::text_caret_colour;

const TEXT_PADDING_FACTOR: f32 = 0.425;
const STEPPER_ICON_FACTOR: f32 = 0.5;
const STEPPER_HANDLE_FACTOR: f32 = 0.7;
const STEPPER_HANDLE_SHARE: f32 = 3.0;
const LABEL_VALUE_GAP_POINTS: f32 = 4.0;
const CURSOR_WIDTH_POINTS: f32 = 2.0;
const CURSOR_INSET_POINTS: f32 = 3.0;
const SELECTION_ALPHA: f32 = 0.35;
const SELECTION_INSET_POINTS: f32 = 2.0;
const STEPPER_LEFT_ICON: &str = "LEFTARROW_THIN";
const STEPPER_RIGHT_ICON: &str = "RIGHTARROW_THIN";

pub struct PaintedNumber<'painted> {
    pub control: &'painted HeaderControl,
    pub value_text: &'painted str,
    pub editing: Option<&'painted TextEditing>,
    pub rect: PointRect,
    pub hovered: bool,
    pub held: bool,
}

fn baseline_in(rect: PointRect, theme: &InterfaceTheme, atlas: &mut TextMeasure) -> f32 {
    let metrics = atlas.line_metrics(theme.text_size_points);

    (rect.y + (rect.height + metrics.ascent_points - metrics.descent_points.abs()) / 2.0).floor()
}

fn push_tinted_text(
    list: &mut DrawList,
    text: &str,
    x: f32,
    baseline_y: f32,
    clip: PointRect,
    size_points: f32,
    colour: Rgba,
) {
    if text.is_empty() {
        return;
    }

    list.push(DrawItem::Text(TextRun {
        baseline_origin: RegionPoint { x: x.floor(), y: baseline_y },
        text: text.to_owned(),
        size_points,
        colour,
        clip: Some(clip),
        style: TextStyle::Widget,
    }));
}

fn prefix_width_of(text: &str, chars: usize, theme: &InterfaceTheme, atlas: &mut TextMeasure) -> f32 {
    let prefix: String = text.chars().take(chars).collect();

    atlas.measure_width_points(&prefix, theme.text_size_points)
}

fn push_filled_box(list: &mut DrawList, rect: PointRect, radius_points: f32, corners: RoundedCorners, fill: Rgba) {
    if rect.width <= 0.0 {
        return;
    }

    list.push(DrawItem::RoundBox(RoundBox {
        rect,
        radius_points,
        corners,
        fill_top: fill,
        fill_bottom: fill,
        outline: TRANSPARENT,
        emboss: None,
    }));
}

fn push_filled_fraction(list: &mut DrawList, rect: PointRect, fill: NumberFill, item_colour: Rgba, radius_points: f32) {
    let fraction = fill.fraction.clamp(0.0, 1.0);
    let filled_width = (rect.width * fraction).floor();
    let corners = if filled_width >= rect.width {
        RoundedCorners::ALL
    } else {
        RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::BOTTOM_LEFT.0)
    };

    push_filled_box(
        list,
        PointRect::new(rect.x, rect.y, filled_width, rect.height),
        radius_points,
        corners,
        item_colour,
    );
}

fn push_steppers(list: &mut DrawList, rect: PointRect, tint: Rgba) {
    let handle_width = (rect.width / STEPPER_HANDLE_SHARE).min(rect.height * STEPPER_HANDLE_FACTOR);
    let icon_side = rect.height * STEPPER_ICON_FACTOR;
    let icon_y = (rect.y + 0.5 * (rect.height - icon_side)).floor();
    let left = PointRect::new((rect.x + 0.5 * (handle_width - icon_side)).floor(), icon_y, icon_side, icon_side);
    let right = PointRect::new((rect.max_x() - 0.5 * (handle_width + icon_side)).floor(), icon_y, icon_side, icon_side);

    list.push(DrawItem::Icon(IconMark { rect: left, icon: STEPPER_LEFT_ICON.to_owned(), tint, is_idle_tool: false }));
    list.push(DrawItem::Icon(IconMark { rect: right, icon: STEPPER_RIGHT_ICON.to_owned(), tint, is_idle_tool: false }));
}

fn push_edited_number(
    list: &mut DrawList,
    painted: &PaintedNumber<'_>,
    editing: &TextEditing,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) {
    let colours = &theme.text_field;
    let look =
        WidgetLook::resolve(colours, WidgetFlags { hovered: false, selected: true, disabled: false, standing: None });
    let rect = painted.rect;
    let padding = TEXT_PADDING_FACTOR * rect.height;
    let text_x = rect.x + padding;
    let cursor_x =
        (text_x + prefix_width_of(&editing.text, editing.cursor_chars, theme, atlas)).min(rect.max_x() - 2.0);
    let baseline_y = baseline_in(rect, theme, atlas);

    list.push(DrawItem::RoundBox(widget_box_of(rect, painted.control.group, &look, theme, colours.roundness)));

    if let Some((start_chars, end_chars)) = selected_char_range(editing) {
        let start_x = text_x + prefix_width_of(&editing.text, start_chars, theme, atlas);
        let end_x = text_x + prefix_width_of(&editing.text, end_chars, theme, atlas);

        push_filled_box(
            list,
            PointRect::new(
                start_x,
                rect.y + SELECTION_INSET_POINTS,
                end_x - start_x,
                rect.height - 2.0 * SELECTION_INSET_POINTS,
            ),
            0.0,
            RoundedCorners::NONE,
            Rgba { alpha: SELECTION_ALPHA, ..colours.item },
        );
    }

    push_tinted_text(list, &editing.text, text_x, baseline_y, rect, theme.text_size_points, look.text);
    list.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: cursor_x, y: rect.y + CURSOR_INSET_POINTS },
        to: RegionPoint { x: cursor_x, y: rect.max_y() - CURSOR_INSET_POINTS },
        width_points: CURSOR_WIDTH_POINTS,
        colour: text_caret_colour(),
    }));
}

pub fn push_number(list: &mut DrawList, painted: &PaintedNumber<'_>, theme: &InterfaceTheme, atlas: &mut TextMeasure) {
    if let Some(editing) = painted.editing {
        push_edited_number(list, painted, editing, theme, atlas);

        return;
    }

    let control = painted.control;
    let colours = number_colours_of(control, theme);
    let hovered = painted.hovered && control.enabled;
    let flags = WidgetFlags { hovered, selected: painted.held, disabled: !control.enabled, standing: None };
    let look = WidgetLook::resolve(colours, flags);
    let rect = painted.rect;
    let padding = TEXT_PADDING_FACTOR * rect.height;
    let baseline_y = baseline_in(rect, theme, atlas);
    let value_width = atlas.measure_width_points(painted.value_text, theme.text_size_points);
    let value_x = match control.label.as_deref() {
        Some(label) if !label.is_empty() => rect.max_x() - padding - value_width,
        _ => rect.x + 0.5 * (rect.width - value_width),
    };

    let radius_points = colours.roundness * theme.widget_unit_points;

    list.push(DrawItem::RoundBox(widget_box_of(rect, control.group, &look, theme, colours.roundness)));

    if let Some(fill) = control.number_fill {
        push_filled_fraction(list, rect, fill, colours.item, radius_points);
    }

    let steps = !matches!(control.number_fill, Some(NumberFill { face: NumberFace::Slider, .. }));

    if hovered && steps {
        push_steppers(list, rect, look.text);
    }

    push_tinted_text(list, painted.value_text, value_x, baseline_y, rect, theme.text_size_points, look.text);

    if let Some(label) = control.label.as_deref() {
        let room = (value_x - LABEL_VALUE_GAP_POINTS - (rect.x + padding)).max(0.0);
        let label_clip = PointRect::new(rect.x + padding, rect.y, room, rect.height);

        push_tinted_text(list, label, rect.x + padding, baseline_y, label_clip, theme.text_size_points, look.text);
    }
}

pub fn number_width_points(control: &HeaderControl, theme: &InterfaceTheme, atlas: &mut TextMeasure) -> f32 {
    if let Some(width_points) = control.fixed_width_points {
        return width_points;
    }

    let label = control.label.as_deref().unwrap_or_default();
    let name_points = atlas.measure_width_points(label, theme.text_size_points);
    let padded = OPERATOR_PAD.padded_width_points(
        theme.widget_unit_points,
        control.label.is_some(),
        control.icon.is_some(),
        name_points,
    );

    padded.max(control.least_width_points)
}
