use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use melyth_interface_draw::point_rect::PointRect;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::popup_block_metrics::{PopupBlockMetrics, popup_block_metrics};

const DEFAULT_PRECISION: u8 = 2;

fn enabled_by_default() -> bool {
    true
}

fn closes_by_default() -> bool {
    true
}

fn precision_by_default() -> u8 {
    DEFAULT_PRECISION
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct FormSpec {
    #[serde(default)]
    pub title: Option<String>,
    pub rows: Vec<FormRow>,
    #[serde(default)]
    pub width_points: Option<f32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct FormOption {
    pub identifier: String,
    pub label: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct ChoiceCondition {
    pub control_id: String,
    pub identifier: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct FormButton {
    pub key: String,
    pub label: String,
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
    #[serde(default)]
    pub default: bool,
    #[serde(default = "closes_by_default")]
    pub closes: bool,
    #[serde(default)]
    pub disabled_while: Option<ChoiceCondition>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "row", rename_all = "snake_case")]
pub enum FormRow {
    Heading {
        text: String,
    },
    Text {
        text: String,
        #[serde(default)]
        secondary: bool,
    },
    Separator,
    Toggle {
        key: String,
        label: String,
        on: bool,
        #[serde(default = "enabled_by_default")]
        enabled: bool,
        #[serde(default)]
        arrives: Option<String>,
    },
    Choice {
        key: String,
        #[serde(default)]
        label: Option<String>,
        options: Vec<FormOption>,
        current: String,
        #[serde(default)]
        segmented: bool,
        #[serde(default = "enabled_by_default")]
        enabled: bool,
    },
    Number {
        key: String,
        label: String,
        number: f64,
        step: f64,
        #[serde(default)]
        minimum: Option<f64>,
        #[serde(default)]
        maximum: Option<f64>,
        #[serde(default)]
        integer: bool,
        #[serde(default = "precision_by_default")]
        precision: u8,
        #[serde(default = "enabled_by_default")]
        enabled: bool,
        #[serde(default)]
        arrives: Option<String>,
    },
    Buttons {
        buttons: Vec<FormButton>,
    },
    TextField {
        key: String,
        #[serde(default)]
        label: Option<String>,
        text: String,
        #[serde(default)]
        placeholder: Option<String>,
        #[serde(default = "enabled_by_default")]
        enabled: bool,
        #[serde(default)]
        focused: bool,
        #[serde(default)]
        submits: Option<String>,
    },
    Colour {
        key: String,
        label: String,
        colour: [f32; 4],
        #[serde(default)]
        has_alpha: bool,
        #[serde(default = "enabled_by_default")]
        enabled: bool,
    },
    Reading {
        key: String,
        label: String,
        reading: String,
        #[serde(default)]
        indented: bool,
    },
}

impl FormRow {
    pub fn key(&self) -> Option<&str> {
        match self {
            Self::Toggle { key, .. }
            | Self::Choice { key, .. }
            | Self::Number { key, .. }
            | Self::TextField { key, .. }
            | Self::Colour { key, .. } => Some(key),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacedRow {
    pub line: PointRect,
    pub label: Option<PointRect>,
    pub parts: Vec<PointRect>,
    pub lines: Vec<String>,
}

pub struct RowPlacement {
    pub placed: Vec<PlacedRow>,
    pub height_points: f32,
}

pub fn shown_number(number: f64, integer: bool, precision: u8) -> String {
    if integer {
        return format!("{}", number.round() as i64);
    }

    format!("{number:.prec$}", prec = usize::from(precision))
}

fn wrapped(atlas: &mut TextMeasure, text: &str, room_points: f32) -> Vec<String> {
    let mut lines = Vec::new();

    for paragraph in text.split('\n') {
        let mut current = String::new();

        for word in paragraph.split_whitespace() {
            let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };

            if !current.is_empty() && atlas.measure_width_points(&candidate, widget_text_points()) > room_points {
                lines.push(std::mem::replace(&mut current, word.to_owned()));
            } else {
                current = candidate;
            }
        }

        lines.push(current);
    }

    lines
}

const DIALOG_FIRST_SHARE: f32 = 0.3;
const DIALOG_EMPTY_SHARE: f32 = 0.07;
const DIALOG_BUTTON_COUNT: usize = 3;

fn split_buttons(rect: PointRect, count: usize, metrics: &PopupBlockMetrics) -> Vec<PointRect> {
    if count != DIALOG_BUTTON_COUNT {
        return split_parts(rect, count, metrics.button_gap_points);
    }

    let first = rect.width * DIALOG_FIRST_SHARE;
    let empty = rect.width * DIALOG_EMPTY_SHARE;
    let rest = 0.5 * (rect.width - first - empty);

    vec![
        PointRect::new(rect.x, rect.y, first, rect.height),
        PointRect::new(rect.x + first + empty, rect.y, rest, rect.height),
        PointRect::new(rect.x + first + empty + rest, rect.y, rest, rect.height),
    ]
}

fn split_parts(rect: PointRect, count: usize, gap_points: f32) -> Vec<PointRect> {
    if count == 0 {
        return Vec::new();
    }

    let width = (rect.width - gap_points * (count - 1) as f32) / count as f32;

    (0..count)
        .map(|index| PointRect::new(rect.x + index as f32 * (width + gap_points), rect.y, width, rect.height))
        .collect()
}

fn label_and_control(line: PointRect, has_label: bool, metrics: &PopupBlockMetrics) -> (Option<PointRect>, PointRect) {
    if !has_label {
        return (None, line);
    }

    let label_width = (line.width * metrics.label_share).floor();
    let label = PointRect::new(line.x, line.y, label_width - metrics.button_gap_points, line.height);
    let control = PointRect::new(line.x + label_width, line.y, line.width - label_width, line.height);

    (Some(label), control)
}

pub fn place_rows(spec: &FormSpec, width_points: f32, atlas: &mut TextMeasure) -> RowPlacement {
    let metrics = popup_block_metrics();
    let margin = metrics.block_margin_points;
    let inner_width = width_points - 2.0 * margin;
    let title_points = if spec.title.is_some() { metrics.row_points + metrics.row_gap_points } else { 0.0 };
    let mut top = margin + title_points;
    let mut placed = Vec::with_capacity(spec.rows.len());

    for row in &spec.rows {
        let lines = match row {
            FormRow::Text { text, .. } => wrapped(atlas, text, inner_width),
            _ => Vec::new(),
        };
        let height = match row {
            FormRow::Text { .. } => lines.len().max(1) as f32 * metrics.row_points,
            FormRow::Separator => metrics.separator_points,
            _ => metrics.row_points,
        };
        let line = PointRect::new(margin, top, inner_width, height);
        let (label, parts) = match row {
            FormRow::Toggle { .. } => (None, vec![line]),
            FormRow::Choice { label, options, segmented, .. } => {
                let (label_rect, control) = label_and_control(line, label.is_some(), &metrics);
                let parts = if *segmented { split_parts(control, options.len(), 0.0) } else { vec![control] };

                (label_rect, parts)
            }
            FormRow::Number { .. } => {
                let (label_rect, control) = label_and_control(line, true, &metrics);

                (label_rect, vec![control])
            }
            FormRow::Buttons { buttons } => (None, split_buttons(line, buttons.len(), &metrics)),
            FormRow::TextField { label, .. } => {
                let (label_rect, control) = label_and_control(line, label.is_some(), &metrics);

                (label_rect, vec![control])
            }
            FormRow::Colour { .. } => {
                let (label_rect, control) = label_and_control(line, true, &metrics);

                (label_rect, vec![control])
            }
            _ => (None, Vec::new()),
        };

        placed.push(PlacedRow { line, label, parts, lines });
        top += height + metrics.row_gap_points;
    }

    let height_points = top - metrics.row_gap_points + margin;

    RowPlacement { placed, height_points }
}
