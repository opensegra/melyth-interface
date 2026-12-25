use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;

use crate::animation_editors::animation_command::AnimationEditorCommand;
use crate::animation_editors::animation_editor_paths::KEY_SLIDER_FACTOR;
use crate::animation_editors::animation_snapshot::KeySliderFacts;
use crate::animation_editors::canvas_controls::{KEY_SLIDER, TEXT_ACTION};
use crate::animation_editors::editor_colours::{overlay_back, overlay_edge};
use crate::animation_editors::editor_painter::EditorPainter;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const PANEL_PADDING_POINTS: f32 = 8.0;
const PANEL_GAP_POINTS: f32 = 8.0;
const PANEL_RADIUS_POINTS: f32 = 6.0;
const SLIDER_WIDTH_POINTS: f32 = 160.0;
const FACTOR_TEXT_WIDTH_POINTS: f32 = 40.0;
const BUTTON_PADDING_POINTS: f32 = 10.0;

pub fn lay_out_key_slider(painter: &mut EditorPainter<'_>, slider: &KeySliderFacts, area: PointRect) {
    let unit = painter.theme.widget_unit_points;
    let title_width = painter.measure(&slider.title).ceil();
    let cancel_width = painter.measure("Cancel").ceil() + 2.0 * BUTTON_PADDING_POINTS;
    let apply_width = painter.measure("Apply").ceil() + 2.0 * BUTTON_PADDING_POINTS;
    let content_width = title_width
        + SLIDER_WIDTH_POINTS
        + FACTOR_TEXT_WIDTH_POINTS
        + cancel_width
        + apply_width
        + 4.0 * PANEL_GAP_POINTS;
    let panel_width = content_width + 2.0 * PANEL_PADDING_POINTS;
    let panel_height = unit + 2.0 * PANEL_PADDING_POINTS;
    let panel = PointRect::new(
        (area.x + 0.5 * (area.width - panel_width)).floor().max(area.x),
        area.y + PANEL_PADDING_POINTS,
        panel_width,
        panel_height,
    );
    let row_y = panel.y + PANEL_PADDING_POINTS;

    painter.push_outlined_box(panel, PANEL_RADIUS_POINTS, overlay_back(), overlay_edge());

    let mut x = panel.x + PANEL_PADDING_POINTS;

    painter.push_text(
        &slider.title,
        PointRect::new(x, row_y, title_width, unit),
        TextAlignment::Left,
        painter.theme.text,
    );
    x += title_width + PANEL_GAP_POINTS;

    place_factor_slider(painter, slider, PointRect::new(x, row_y, SLIDER_WIDTH_POINTS, unit));
    x += SLIDER_WIDTH_POINTS + PANEL_GAP_POINTS;

    let factor_text = format!("{:.2}", slider.factor);

    painter.push_text(
        &factor_text,
        PointRect::new(x, row_y, FACTOR_TEXT_WIDTH_POINTS, unit),
        TextAlignment::Left,
        painter.theme.text,
    );
    x += FACTOR_TEXT_WIDTH_POINTS + PANEL_GAP_POINTS;

    place_text_button(
        painter,
        AnimationEditorCommand::CancelKeySlider,
        "Cancel",
        PointRect::new(x, row_y, cancel_width, unit),
    );
    x += cancel_width + PANEL_GAP_POINTS;
    place_text_button(
        painter,
        AnimationEditorCommand::ApplyKeySlider,
        "Apply",
        PointRect::new(x, row_y, apply_width, unit),
    );
}

fn place_factor_slider(painter: &mut EditorPainter<'_>, slider: &KeySliderFacts, rect: PointRect) {
    let minimum = slider.minimum.to_string();
    let maximum = slider.maximum.to_string();
    let texts = [("minimum", minimum.as_str()), ("maximum", maximum.as_str())];

    painter.show_value(KEY_SLIDER_FACTOR, ShownValue::Real(slider.factor));
    painter.place_table_control(KEY_SLIDER, &texts, None, rect);
}

fn place_text_button(painter: &mut EditorPainter<'_>, command: AnimationEditorCommand, label: &str, rect: PointRect) {
    painter.place_table_control(TEXT_ACTION, &[("label", label)], Some(command.into()), rect);
}
