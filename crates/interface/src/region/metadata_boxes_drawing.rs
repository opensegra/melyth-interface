use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, RoundBox, RoundedCorners, StyledTextRun, TextFace, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_measure::TextMeasure;

const MARGIN_SHARE: f32 = 0.125;
const BACK_OPACITY: f32 = 0.6;
const UPRIGHT_QUARTER_TURNS: u8 = 0;
const NO_OUTLINE: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);

struct LinePitch {
    size_points: f32,
    margin_points: f32,
    descent_points: f32,
    step_points: f32,
}

pub struct MetadataPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub back: Rgba,
    pub text: Rgba,
}

impl MetadataPainter<'_> {
    fn pitch(&self) -> LinePitch {
        let size_points = self.theme.text_size_points * reference_scale_roots().ui_scale_factor;
        let metrics = self.atlas.line_metrics_in(TextFace::Monospace, size_points);
        let height_points = metrics.ascent_points - metrics.descent_points;
        let margin_points = MARGIN_SHARE * height_points;

        LinePitch {
            size_points,
            margin_points,
            descent_points: metrics.descent_points,
            step_points: height_points + margin_points,
        }
    }

    fn width_of(&mut self, text: &str, pitch: &LinePitch) -> f32 {
        self.atlas.measure_width_points_in(TextFace::Monospace, text, pitch.size_points)
    }

    fn wrapped(&mut self, text: &str, room_points: f32, pitch: &LinePitch) -> Vec<String> {
        let mut lines = Vec::new();

        for paragraph in text.split('\n') {
            let mut current = String::new();

            for word in paragraph.split_whitespace() {
                let candidate = if current.is_empty() { word.to_owned() } else { format!("{current} {word}") };

                if !current.is_empty() && self.width_of(&candidate, pitch) > room_points {
                    lines.push(std::mem::replace(&mut current, word.to_owned()));
                } else {
                    current = candidate;
                }
            }

            lines.push(current);
        }

        lines
    }

    fn push_back(&mut self, rect: PointRect) {
        let fill = Rgba { alpha: self.back.alpha * BACK_OPACITY, ..self.back };

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: fill,
            fill_bottom: fill,
            outline: NO_OUTLINE,
            emboss: None,
        }));
    }

    fn push_line(&mut self, text: &str, x: f32, y: f32, pitch: &LinePitch) {
        if text.is_empty() {
            return;
        }

        let run = TextRun {
            baseline_origin: RegionPoint { x, y },
            text: text.to_owned(),
            size_points: pitch.size_points,
            colour: self.text,
            clip: None,
            style: TextStyle::Plain,
        };

        self.draw.push(DrawItem::StyledText(StyledTextRun {
            run,
            face: TextFace::Monospace,
            quarter_turns: UPRIGHT_QUARTER_TURNS,
        }));
    }

    fn paint_above(&mut self, picture: PointRect, boxes: &MetadataBoxes, pitch: &LinePitch) {
        let room_points = picture.width - 2.0 * pitch.margin_points;
        let note = boxes.note.as_ref().map(|note| self.wrapped(note, room_points, pitch)).unwrap_or_default();
        let has_first_line = boxes.top_left.is_some() || boxes.top_right.is_some();
        let count = usize::from(has_first_line) + boxes.top_lines.len() + note.len();

        if count == 0 {
            return;
        }

        let height = count as f32 * pitch.step_points;
        let rect = PointRect::new(picture.x, picture.y - height, picture.width, height);
        let baseline_of =
            |line: usize| rect.y + pitch.margin_points + pitch.descent_points + (line + 1) as f32 * pitch.step_points;
        let left = rect.x + pitch.margin_points;

        self.push_back(rect);

        if let Some(text) = &boxes.top_left {
            self.push_line(text, left, baseline_of(0), pitch);
        }
        if let Some(text) = &boxes.top_right {
            let x = rect.max_x() - pitch.margin_points - self.width_of(text, pitch);

            self.push_line(text, x, baseline_of(0), pitch);
        }

        for (index, text) in boxes.top_lines.iter().chain(&note).enumerate() {
            self.push_line(text, left, baseline_of(usize::from(has_first_line) + index), pitch);
        }
    }

    fn paint_below(&mut self, picture: PointRect, boxes: &MetadataBoxes, pitch: &LinePitch) {
        let count = boxes.bottom_lines.len() + usize::from(!boxes.bottom_row.is_empty());

        if count == 0 {
            return;
        }

        let rect = PointRect::new(picture.x, picture.max_y(), picture.width, count as f32 * pitch.step_points);
        let baseline_of =
            |line: usize| rect.max_y() - pitch.margin_points + pitch.descent_points - line as f32 * pitch.step_points;
        let mut x = rect.x + pitch.margin_points;

        self.push_back(rect);

        for (index, text) in boxes.bottom_lines.iter().enumerate() {
            self.push_line(text, x, baseline_of(index), pitch);
        }
        for text in &boxes.bottom_row {
            self.push_line(text, x, baseline_of(boxes.bottom_lines.len()), pitch);
            x += self.width_of(text, pitch) + self.theme.widget_unit_points;
        }
    }

    pub fn paint(&mut self, picture: PointRect, boxes: &MetadataBoxes) {
        if boxes.is_empty() {
            return;
        }

        let pitch = self.pitch();

        self.paint_above(picture, boxes, &pitch);
        self.paint_below(picture, boxes, &pitch);
    }
}
