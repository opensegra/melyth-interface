use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::TextEditing;
use crate::interface_widgets::text_editing::selected_char_range;
use melyth_foundation::interface_theme::text_caret::caret_colour;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::popup_colours::{
    FIELD_INNER_HOVER, button_outline, field_inner, menu_item_selected, menu_text, with_alpha,
};
use crate::popup::popup_painter::PopupPainter;
use melyth_foundation::interface_draw_list::rgba::Rgba;

pub const TEXT_FIELD_INSET_POINTS: f32 = 6.0;
const FIELD_RADIUS_POINTS: f32 = 4.0;
const CURSOR_WIDTH_POINTS: f32 = 1.0;
const SELECTION_ALPHA: f32 = 0.6;

#[derive(Clone, Debug, PartialEq)]
pub struct FieldEditing {
    pub row: usize,
    pub editing: TextEditing,
}

fn prefix_of(text: &str, chars: usize) -> String {
    text.chars().take(chars).collect()
}

pub fn paint_edited_field(painter: &mut PopupPainter, rect: PointRect, editing: &TextEditing) {
    let left = rect.x + TEXT_FIELD_INSET_POINTS;
    let baseline = painter.baseline_in(rect, widget_text_points());
    let metrics = painter.atlas.line_metrics(widget_text_points());
    let top = baseline - metrics.ascent_points;
    let bottom = baseline - metrics.descent_points;

    painter.round_box(rect, FIELD_RADIUS_POINTS, FIELD_INNER_HOVER, menu_item_selected());
    painter.clip_push(rect);

    if let Some((start, end)) = selected_char_range(editing) {
        let from = left + painter.measure(&prefix_of(&editing.text, start), widget_text_points());
        let to = left + painter.measure(&prefix_of(&editing.text, end), widget_text_points());
        let selection = PointRect::new(from, top, (to - from).max(0.0), bottom - top);

        painter.round_box(
            selection,
            0.0,
            with_alpha(menu_item_selected(), SELECTION_ALPHA),
            with_alpha(menu_item_selected(), 0.0),
        );
    }

    painter.text_at(left, baseline, &editing.text, widget_text_points(), menu_text());

    let cursor_x = left + painter.measure(&prefix_of(&editing.text, editing.cursor_chars), widget_text_points());

    painter.line(
        RegionPoint { x: cursor_x, y: top },
        RegionPoint { x: cursor_x, y: bottom },
        CURSOR_WIDTH_POINTS,
        caret_colour(menu_text()),
    );
    painter.clip_pop();
}

pub fn paint_resting_field(painter: &mut PopupPainter, rect: PointRect, shown: &str, colour: Rgba, hovered: bool) {
    let fill = if hovered { FIELD_INNER_HOVER } else { field_inner() };

    painter.round_box(rect, FIELD_RADIUS_POINTS, fill, button_outline());
    painter.clip_push(rect);
    painter.text_in(rect, rect.x + TEXT_FIELD_INSET_POINTS, shown, colour);
    painter.clip_pop();
}
