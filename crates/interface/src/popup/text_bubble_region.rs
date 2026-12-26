use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::PointRect;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::popup_colours::{bubble_inner, bubble_outline, menu_text, menu_text_dimmed, rgba_from_hex};
use crate::popup::popup_painter::{ICON_POINTS, LaidOutPopup, PopupPainter};

const PADDING_X_POINTS: f32 = 8.0;
const PADDING_Y_POINTS: f32 = 6.0;
const LINE_HEIGHT_POINTS: f32 = 16.0;
const LINE_GAP_POINTS: f32 = 2.0;
const ICON_GAP_POINTS: f32 = 6.0;
const BUBBLE_RADIUS_POINTS: f32 = 4.0;
const UNBOUNDED_WIDTH_POINTS: f32 = 10_000.0;

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct TextBubbleSpec {
    pub lines: Vec<String>,
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(default)]
    pub icon_tint: Option<u32>,
    #[serde(default)]
    pub max_width_points: Option<f32>,
}

pub struct TextBubbleRegion {
    spec: TextBubbleSpec,
    shown_lines: Vec<String>,
    width_points: f32,
    laid_out: Option<LaidOutPopup>,
}

fn wrapped_lines(atlas: &mut TextMeasure, text: &str, room_points: f32) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };

        if !current.is_empty() && atlas.measure_width_points(&candidate, widget_text_points()) > room_points {
            lines.push(std::mem::replace(&mut current, word.to_owned()));
        } else {
            current = candidate;
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }

    lines
}

impl TextBubbleRegion {
    pub fn new(spec: TextBubbleSpec, atlas: &mut TextMeasure) -> Self {
        let icon_room = if spec.icon.is_some() { ICON_POINTS + ICON_GAP_POINTS } else { 0.0 };
        let room =
            spec.max_width_points.map_or(UNBOUNDED_WIDTH_POINTS, |width| width - 2.0 * PADDING_X_POINTS - icon_room);
        let shown_lines: Vec<String> = spec.lines.iter().flat_map(|line| wrapped_lines(atlas, line, room)).collect();
        let widest = shown_lines
            .iter()
            .map(|line| atlas.measure_width_points(line, widget_text_points()))
            .fold(0.0_f32, f32::max);
        let width_points = (widest + icon_room + 2.0 * PADDING_X_POINTS).ceil();

        Self { spec, shown_lines, width_points, laid_out: None }
    }

    pub fn shown_lines(&self) -> &[String] {
        &self.shown_lines
    }

    pub fn size_points(&self) -> (f32, f32) {
        let count = self.shown_lines.len().max(1) as f32;
        let height = 2.0 * PADDING_Y_POINTS + count * LINE_HEIGHT_POINTS + (count - 1.0) * LINE_GAP_POINTS;

        (self.width_points, height)
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            let laid_out = self.lay_out(atlas);

            self.laid_out = Some(laid_out);
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    fn lay_out(&self, atlas: &mut TextMeasure) -> LaidOutPopup {
        let (width, height) = self.size_points();
        let mut painter = PopupPainter::new(atlas);
        let mut left = PADDING_X_POINTS;

        painter.panel(PointRect::new(0.0, 0.0, width, height), BUBBLE_RADIUS_POINTS, bubble_inner(), bubble_outline());
        if let Some(icon) = &self.spec.icon {
            let tint = self.spec.icon_tint.map_or(menu_text(), rgba_from_hex);
            let first_line = PointRect::new(left, PADDING_Y_POINTS, ICON_POINTS, LINE_HEIGHT_POINTS);

            painter.icon_centred_in(first_line, icon, ICON_POINTS, tint);
            left += ICON_POINTS + ICON_GAP_POINTS;
        }

        for (index, line) in self.shown_lines.iter().enumerate() {
            let top = PADDING_Y_POINTS + index as f32 * (LINE_HEIGHT_POINTS + LINE_GAP_POINTS);
            let rect = PointRect::new(0.0, top, width, LINE_HEIGHT_POINTS);
            let colour: Rgba = if index == 0 || self.spec.icon.is_some() { menu_text() } else { menu_text_dimmed() };

            painter.text_in(rect, left, line, colour);
        }

        painter.finish()
    }
}
