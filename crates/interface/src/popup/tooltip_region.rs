use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::text_style_points;
use melyth_interface_draw::draw_list::{TextFace, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::popup_painter::{LaidOutPopup, PopupPainter};
use crate::popup::tooltip_colours::{TooltipColourId, TooltipColours};
use crate::popup::tooltip_metrics::TooltipMetrics;
use crate::popup::tooltip_placement::{TooltipAnchoring, place_tooltip};
use crate::popup::tooltip_spec::{TooltipField, TooltipFieldStyle, TooltipSpec, tooltip_fields_of};
use crate::popup::tooltip_wrapping::{TooltipWrapMode, wrapped_tooltip_lines};

#[derive(Clone, Debug, Default, PartialEq)]
struct ShownTooltipField {
    lines: Vec<String>,
    suffix: String,
    suffix_offset_points: f32,
    style: TooltipFieldStyle,
    colour_id: TooltipColourId,
}

pub struct TooltipRegion {
    shown: Vec<ShownTooltipField>,
    metrics: TooltipMetrics,
    content_width_points: f32,
    content_height_points: f32,
    laid_out: Option<LaidOutPopup>,
}

fn face_of(style: TooltipFieldStyle) -> TextFace {
    match style {
        TooltipFieldStyle::Monospace => TextFace::Monospace,
        _ => TextFace::Interface,
    }
}

fn wrap_mode_of(face: TextFace) -> TooltipWrapMode {
    match face {
        TextFace::Monospace => TooltipWrapMode::Path,
        _ => TooltipWrapMode::Typographical,
    }
}

fn wrapped_lines(
    atlas: &mut TextMeasure,
    face: TextFace,
    text: &str,
    size_points: f32,
    room_points: f32,
) -> Vec<String> {
    let mut width_of = |reached: &str| -> f32 { atlas.measure_width_points_in(face, reached, size_points) };

    wrapped_tooltip_lines(text, wrap_mode_of(face), room_points, &mut width_of)
}

fn shown_field(
    field: &TooltipField,
    metrics: &TooltipMetrics,
    atlas: &mut TextMeasure,
    wrap_width_points: f32,
) -> ShownTooltipField {
    if field.style == TooltipFieldStyle::Spacer {
        return ShownTooltipField { style: field.style, colour_id: field.colour_id, ..ShownTooltipField::default() };
    }

    let face = face_of(field.style);
    let lines = wrapped_lines(atlas, face, &field.text, metrics.text_size_points, wrap_width_points);
    let last_line = lines.last().cloned().unwrap_or_default();
    let suffix_offset_points = if field.suffix.is_empty() {
        0.0
    } else {
        atlas.measure_width_points_in(face, &last_line, metrics.text_size_points)
    };

    ShownTooltipField {
        lines,
        suffix: field.suffix.clone(),
        suffix_offset_points,
        style: field.style,
        colour_id: field.colour_id,
    }
}

fn field_width_points(shown: &ShownTooltipField, metrics: &TooltipMetrics, atlas: &mut TextMeasure) -> f32 {
    let face = face_of(shown.style);
    let widest = shown
        .lines
        .iter()
        .map(|line| atlas.measure_width_points_in(face, line, metrics.text_size_points))
        .fold(0.0_f32, f32::max);

    if shown.suffix.is_empty() {
        return widest;
    }

    let suffix = atlas.measure_width_points_in(face, &shown.suffix, metrics.text_size_points);

    widest.max(shown.suffix_offset_points + suffix)
}

impl TooltipRegion {
    pub fn shown_lines(&self) -> Vec<String> {
        self.shown
            .iter()
            .flat_map(|field| {
                let mut lines = field.lines.clone();

                if let Some(last) = lines.last_mut()
                    && !field.suffix.is_empty()
                {
                    last.push_str(&field.suffix);
                }

                lines
            })
            .collect()
    }

    pub fn new(spec: &TooltipSpec, window: PointRect, atlas: &mut TextMeasure) -> Self {
        let metrics = TooltipMetrics::of_atlas(atlas, text_style_points(TextStyle::Tooltip));
        let wrap_width_points = metrics.wrap_width_points(window.width);
        let kept_style = atlas.wear_style(TextStyle::Tooltip);
        let fields = tooltip_fields_of(spec);
        let shown: Vec<ShownTooltipField> =
            fields.iter().map(|field| shown_field(field, &metrics, atlas, wrap_width_points)).collect();
        let mut content_width_points = 0.0_f32;
        let mut content_height_points = 0.0_f32;

        for field in &shown {
            content_width_points = content_width_points.max(field_width_points(field, &metrics, atlas));
            content_height_points += field.lines.len() as f32 * metrics.line_height_points;

            if field.style == TooltipFieldStyle::Spacer {
                content_height_points += metrics.spacer_points;
            }
        }

        atlas.wear_style(kept_style);

        Self { shown, metrics, content_width_points, content_height_points, laid_out: None }
    }

    pub fn metrics(&self) -> TooltipMetrics {
        self.metrics
    }

    pub fn content_points(&self) -> (f32, f32) {
        (self.content_width_points, self.content_height_points)
    }

    pub fn size_points(&self) -> (f32, f32) {
        (
            self.content_width_points + self.metrics.padding_x_span_points,
            self.content_height_points + self.metrics.padding_y_span_points,
        )
    }

    pub fn placed_at(&self, spec: &TooltipSpec, control: PointRect, window: PointRect) -> PointRect {
        let pointer = RegionPoint {
            x: spec.pointer_x_points.unwrap_or(control.x + 0.5 * control.width),
            y: spec.pointer_y_points.unwrap_or(control.max_y()),
        };
        let anchoring = TooltipAnchoring {
            control,
            pointer,
            window,
            avoids_the_control: spec.avoids_the_control,
            is_tall_label: spec.is_tall_label,
        };

        place_tooltip(&self.metrics, self.content_points(), anchoring)
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            let painted = self.paint(atlas);

            self.laid_out = Some(painted);
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    fn paint(&self, atlas: &mut TextMeasure) -> LaidOutPopup {
        let metrics = &self.metrics;
        let colours = TooltipColours::of_drawn_theme();
        let (width, height) = self.size_points();
        let kept_style = atlas.wear_style(TextStyle::Tooltip);
        let mut painter = PopupPainter::new(atlas);
        let left = metrics.inset_x_points();
        let mut top = metrics.inset_y_points();

        painter.panel(
            PointRect::new(0.0, 0.0, width, height),
            colours.roundness * metrics.unit_points,
            colours.inner,
            colours.outline,
        );

        for field in &self.shown {
            if field.style == TooltipFieldStyle::Spacer {
                top += metrics.spacer_points;

                continue;
            }

            let face = face_of(field.style);
            let colour = match field.style {
                TooltipFieldStyle::Header => colours.main,
                _ => colours.of_id(field.colour_id),
            };
            let last_line = field.lines.len().saturating_sub(1);

            for (index, line) in field.lines.iter().enumerate() {
                let line_rect = PointRect::new(
                    left,
                    top + index as f32 * metrics.line_height_points,
                    width - left,
                    metrics.line_height_points,
                );
                let baseline = painter.baseline_in(line_rect, metrics.text_size_points);

                painter.faced_text_at(face, left, baseline, line, metrics.text_size_points, colour);

                if !field.suffix.is_empty() && index == last_line {
                    painter.faced_text_at(
                        face,
                        left + field.suffix_offset_points,
                        baseline,
                        &field.suffix,
                        metrics.text_size_points,
                        colours.active,
                    );
                }
            }

            top += field.lines.len() as f32 * metrics.line_height_points;
        }

        painter.atlas.wear_style(kept_style);

        painter.finish()
    }
}
