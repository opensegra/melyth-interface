use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::layout::header_side::HeaderSide;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::text_caret::caret_colour;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::text_editors::char_advances::{CharAdvances, column_after, with_tabs_as_spaces};
use crate::text_editors::editor_header::HEADER_HEIGHT_POINTS;
use crate::text_editors::editor_painter::EditorPainter;
use crate::text_editors::language_syntax::colour_line;
use crate::text_editors::python_syntax::{LineOpening, SyntaxKind};
use crate::text_editors::text_buffer::{CharacterTextPosition, TextBuffer};
use crate::text_editors::text_editors_colours::{
    LINE_NUMBER_CURRENT, TEXT_CURRENT_LINE, footer_text, header_back, header_rule, line_number_back, line_number_text,
    syntax_comment, syntax_decorator, syntax_keyword, syntax_number, syntax_reserved, syntax_special, syntax_string,
    syntax_symbol, text_back, text_cursor, text_plain, text_selection, with_alpha,
};
use crate::text_editors::text_rows::{TextRow, TextRows};

pub const DEFAULT_TEXT_POINTS: f32 = 12.0;
pub const SMALLEST_TEXT_POINTS: f32 = 8.0;
pub const LARGEST_TEXT_POINTS: f32 = 32.0;
const LINE_SPACING_FACTOR: f32 = 0.3;
const FOOTER_HEIGHT_POINTS: f32 = 26.0;
const FOOTER_PADDING_POINTS: f32 = 8.0;
pub const SIDEBAR_WIDTH_POINTS: f32 = 280.0;
const NUMBER_COLUMN_PAD_CHARS: f32 = 1.0;
const BODY_LEFT_PAD_CHARS: f32 = 1.0;
const CURSOR_WIDTH_POINTS: f32 = 2.0;
const DEFAULT_MARGIN_COLUMN: usize = 80;
pub const LARGEST_MARGIN_COLUMN: usize = 1_024;
const MARGIN_WIDTH_POINTS: f32 = 1.0;
const MARGIN_ALPHA: f32 = 0.2;
const SCROLL_TRACK_WIDTH_POINTS: f32 = 6.0;
const SCROLL_TRACK_MARGIN_POINTS: f32 = 3.0;

pub fn line_height_of(text_points: f32) -> f32 {
    ((1.0 + LINE_SPACING_FACTOR) * text_points).floor()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextViewSettings {
    pub shows_line_numbers: bool,
    pub highlights_syntax: bool,
    pub wraps_words: bool,
    pub highlights_line: bool,
    pub runs_while_edited: bool,
    pub shows_margin: bool,
    pub margin_column: usize,
}

impl Default for TextViewSettings {
    fn default() -> Self {
        Self {
            shows_line_numbers: true,
            highlights_syntax: true,
            wraps_words: false,
            highlights_line: true,
            runs_while_edited: false,
            shows_margin: false,
            margin_column: DEFAULT_MARGIN_COLUMN,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextGeometryInputs {
    pub width_points: f32,
    pub height_points: f32,
    pub shows_footer: bool,
    pub shows_sidebar: bool,
    pub sidebar_width_points: f32,
    pub line_count: usize,
    pub settings: TextViewSettings,
    pub header_side: HeaderSide,
    pub footer_on_top: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextGeometry {
    pub header: PointRect,
    pub body: PointRect,
    pub footer: Option<PointRect>,
    pub sidebar: Option<PointRect>,
    pub gutter_width: f32,
    pub text_left: f32,
    pub text_points: f32,
    pub line_height: f32,
}

fn digit_count(line_count: usize) -> usize {
    line_count.max(1).to_string().len()
}

impl TextGeometry {
    pub fn of_region(inputs: TextGeometryInputs, advances: &CharAdvances) -> Self {
        let width = inputs.width_points.max(0.0);
        let footer_height = if inputs.shows_footer { FOOTER_HEIGHT_POINTS } else { 0.0 };
        let whole = PointRect::new(0.0, 0.0, width, inputs.height_points.max(0.0));
        let (header, below_header) = inputs.header_side.split(whole, HEADER_HEIGHT_POINTS);
        let footer_side = if inputs.footer_on_top { HeaderSide::Top } else { HeaderSide::Bottom };
        let (footer_strip, middle) = footer_side.split(below_header, footer_height);
        let middle_height = middle.height;
        let sidebar_width = if inputs.shows_sidebar { inputs.sidebar_width_points.min(0.5 * width) } else { 0.0 };
        let body = PointRect::new(0.0, middle.y, (width - sidebar_width).max(0.0), middle_height);
        let sidebar = inputs.shows_sidebar.then(|| PointRect::new(body.max_x(), body.y, sidebar_width, middle_height));
        let footer = inputs.shows_footer.then_some(footer_strip);
        let digit_width = advances.digit_width();
        let gutter_width = if inputs.settings.shows_line_numbers {
            (digit_width * (digit_count(inputs.line_count) as f32 + 2.0 * NUMBER_COLUMN_PAD_CHARS)).ceil()
        } else {
            0.0
        };
        let text_points = advances.size_points();

        Self {
            header,
            body,
            footer,
            sidebar,
            gutter_width,
            text_left: gutter_width + BODY_LEFT_PAD_CHARS * digit_width,
            text_points,
            line_height: line_height_of(text_points),
        }
    }

    pub fn row_top(&self, row: usize, scroll_y: f32) -> f32 {
        self.body.y + row as f32 * self.line_height - scroll_y
    }

    pub fn row_at(&self, y: f32, scroll_y: f32) -> isize {
        ((y - self.body.y + scroll_y) / self.line_height).floor() as isize
    }

    pub fn visible_rows(&self, scroll_y: f32, row_count: usize) -> std::ops::Range<usize> {
        let first = (scroll_y / self.line_height).floor().max(0.0) as usize;
        let last = ((scroll_y + self.body.height) / self.line_height).ceil().max(0.0) as usize + 1;

        first.min(row_count)..last.min(row_count)
    }

    pub fn text_width(&self) -> f32 {
        (self.body.width - self.text_left - SCROLL_TRACK_WIDTH_POINTS - 2.0 * SCROLL_TRACK_MARGIN_POINTS).max(0.0)
    }

    pub fn position_at(
        &self,
        point: RegionPoint,
        scroll: (f32, f32),
        buffer: &TextBuffer,
        rows: &TextRows,
        advances: &CharAdvances,
    ) -> CharacterTextPosition {
        let (scroll_x, scroll_y) = scroll;
        let found = self.row_at(point.y, scroll_y);
        if found < 0 {
            return CharacterTextPosition::new(0, 0);
        }

        let found = found as usize;
        if found >= rows.count() {
            let last = rows.row(rows.count().saturating_sub(1));
            return CharacterTextPosition::new(last.line, last.end_chars);
        }

        let row = rows.row(found);
        let text = buffer.line(row.line);
        let x = point.x - self.text_left + scroll_x;

        rows.position_in(found, advances.column_in_row(text, (row.start_chars, row.end_chars), x))
    }
}

pub struct TextBodyView<'view> {
    pub buffer: &'view TextBuffer,
    pub rows: &'view TextRows,
    pub openings: &'view [LineOpening],
    pub advances: &'view CharAdvances,
    pub settings: TextViewSettings,
    pub geometry: TextGeometry,
    pub scroll_x: f32,
    pub scroll_y: f32,
    pub has_text: bool,
    pub language: Option<SyntaxLanguage>,
    pub focused: bool,
}

fn colour_of(kind: SyntaxKind) -> Rgba {
    match kind {
        SyntaxKind::Plain => text_plain(),
        SyntaxKind::Keyword => syntax_keyword(),
        SyntaxKind::Special => syntax_special(),
        SyntaxKind::String => syntax_string(),
        SyntaxKind::Number => syntax_number(),
        SyntaxKind::Comment => syntax_comment(),
        SyntaxKind::Decorator => syntax_decorator(),
        SyntaxKind::Symbol => syntax_symbol(),
        SyntaxKind::Reserved => syntax_reserved(),
    }
}

fn span_text(characters: &[char], start: usize, end: usize, tab_width: usize) -> String {
    let start = start.min(characters.len());
    let span: String = characters[start..end.min(characters.len())].iter().collect();
    if !span.contains('\t') {
        return span;
    }

    let start_column = column_after(characters[..start].iter().copied(), 0, tab_width);

    with_tabs_as_spaces(&span, start_column, tab_width)
}

impl TextBodyView<'_> {
    fn text_x(&self) -> f32 {
        self.geometry.body.x + self.geometry.text_left - self.scroll_x
    }

    fn width_between(&self, text: &str, from_chars: usize, to_chars: usize) -> f32 {
        (self.advances.width_of_chars(text, to_chars) - self.advances.width_of_chars(text, from_chars)).max(0.0)
    }

    fn baseline_of(&self, painter: &EditorPainter<'_>, line: usize) -> f32 {
        let top = self.geometry.row_top(line, self.scroll_y);

        (top + 0.5 * (self.geometry.line_height - self.geometry.text_points)
            + painter.ascent(self.geometry.text_points))
        .round()
    }

    fn paint_selection(&self, painter: &mut EditorPainter<'_>, index: usize, row: TextRow) {
        let Some((start, end)) = self.buffer.selection() else { return };
        if row.line < start.line || row.line > end.line {
            return;
        }

        let text = self.buffer.line(row.line);
        let from_chars = if row.line == start.line { start.column_chars.max(row.start_chars) } else { row.start_chars };
        let to_chars = if row.line == end.line { end.column_chars.min(row.end_chars) } else { row.end_chars };
        if to_chars < from_chars {
            return;
        }

        let from = self.width_between(text, row.start_chars, from_chars);
        let past_the_end = row.line < end.line && to_chars == row.end_chars;
        let to = self.width_between(text, row.start_chars, to_chars)
            + if past_the_end { self.advances.advance_of(' ') } else { 0.0 };
        if to <= from {
            return;
        }

        let top = self.geometry.row_top(index, self.scroll_y);

        painter.push_fill(
            PointRect::new(self.text_x() + from, top, to - from, self.geometry.line_height),
            text_selection(),
        );
    }

    fn paint_row_text(&self, painter: &mut EditorPainter<'_>, index: usize, row: TextRow) {
        let text = self.buffer.line(row.line);
        if text.is_empty() || row.end_chars <= row.start_chars {
            return;
        }

        let baseline = self.baseline_of(painter, index);
        let characters: Vec<char> = text.chars().collect();
        let start_x = self.text_x();
        let Some(language) = self.language.filter(|_| self.settings.highlights_syntax) else {
            painter.push_mono_text(
                span_text(&characters, row.start_chars, row.end_chars, self.advances.tab_width()),
                RegionPoint { x: start_x, y: baseline },
                self.geometry.text_points,
                text_plain(),
            );
            return;
        };

        let opening = self.openings.get(row.line).copied().unwrap_or_default();
        let (spans, _) = colour_line(language, text, opening);

        for span in spans {
            let from = span.start_chars.max(row.start_chars);
            let to = span.end_chars.min(row.end_chars);
            if to <= from {
                continue;
            }

            if span.kind == SyntaxKind::Plain && characters[from..to].iter().all(|character| character.is_whitespace())
            {
                continue;
            }

            let x = start_x + self.width_between(text, row.start_chars, from);

            painter.push_mono_text(
                span_text(&characters, from, to, self.advances.tab_width()),
                RegionPoint { x, y: baseline },
                self.geometry.text_points,
                colour_of(span.kind),
            );
        }
    }

    fn paint_margin(&self, painter: &mut EditorPainter<'_>) {
        let x = self.text_x() + self.advances.digit_width() * self.settings.margin_column as f32;
        if x < self.geometry.body.x + self.geometry.text_left {
            return;
        }

        let body = self.geometry.body;

        painter.push_fill(
            PointRect::new(x.round(), body.y, MARGIN_WIDTH_POINTS, body.height),
            with_alpha(text_plain(), MARGIN_ALPHA),
        );
    }

    fn paint_cursor(&self, painter: &mut EditorPainter<'_>) {
        let cursor = self.buffer.cursor();
        let index = self.rows.row_of(cursor);
        let row = self.rows.row(index);
        let top = self.geometry.row_top(index, self.scroll_y);
        let x = self.text_x() + self.width_between(self.buffer.line(cursor.line), row.start_chars, cursor.column_chars);
        let rect = PointRect::new(
            (x - 0.5 * CURSOR_WIDTH_POINTS).round(),
            top,
            CURSOR_WIDTH_POINTS,
            self.geometry.line_height,
        );
        let colour = if self.focused {
            caret_colour(text_cursor())
        } else {
            Rgba::new(text_cursor().red, text_cursor().green, text_cursor().blue, 0.5)
        };

        painter.push_fill(rect, colour);
    }

    fn paint_line_numbers(&self, painter: &mut EditorPainter<'_>, visible: std::ops::Range<usize>) {
        let gutter = PointRect::new(
            self.geometry.body.x,
            self.geometry.body.y,
            self.geometry.gutter_width,
            self.geometry.body.height,
        );

        painter.push_fill(gutter, line_number_back());

        let right = gutter.max_x() - NUMBER_COLUMN_PAD_CHARS * self.advances.digit_width();
        let cursor_line = self.buffer.cursor().line;

        for index in visible {
            let row = self.rows.row(index);
            if !row.starts_its_line() {
                continue;
            }

            let number = (row.line + 1).to_string();
            let width: f32 = number.chars().map(|digit| self.advances.advance_of(digit)).sum();
            let colour = if row.line == cursor_line { LINE_NUMBER_CURRENT } else { line_number_text() };
            let baseline = self.baseline_of(painter, index);

            painter.push_mono_text(
                number,
                RegionPoint { x: right - width, y: baseline },
                self.geometry.text_points,
                colour,
            );
        }
    }

    fn paint_scroll_thumb(&self, painter: &mut EditorPainter<'_>) {
        let body = self.geometry.body;
        let content = self.rows.count() as f32 * self.geometry.line_height;
        if content <= body.height || body.height <= 0.0 {
            return;
        }

        let furthest = (content - body.height).max(1.0);

        painter.push_scroll_thumb(text_scroll_track(body), body.height / content, self.scroll_y / furthest);
    }
}

pub fn text_scroll_track(body: PointRect) -> PointRect {
    PointRect::new(
        body.max_x() - SCROLL_TRACK_MARGIN_POINTS - SCROLL_TRACK_WIDTH_POINTS,
        body.y + SCROLL_TRACK_MARGIN_POINTS,
        SCROLL_TRACK_WIDTH_POINTS,
        (body.height - 2.0 * SCROLL_TRACK_MARGIN_POINTS).max(0.0),
    )
}

pub fn lay_out_text_body(painter: &mut EditorPainter<'_>, view: &TextBodyView<'_>) {
    let body = view.geometry.body;
    if body.width <= 0.0 || body.height <= 0.0 {
        return;
    }

    painter.push_fill(body, text_back());
    if !view.has_text {
        return;
    }

    let visible = view.geometry.visible_rows(view.scroll_y, view.rows.count());

    painter.push_clip(body);
    if view.settings.shows_line_numbers {
        view.paint_line_numbers(painter, visible.clone());
    }

    let text_area = PointRect::new(
        body.x + view.geometry.gutter_width,
        body.y,
        (body.width - view.geometry.gutter_width).max(0.0),
        body.height,
    );

    painter.push_clip(text_area);

    let cursor = view.buffer.cursor();
    let cursor_row = view.rows.row_of(cursor);

    if view.settings.highlights_line && view.buffer.selection().is_none() {
        for index in visible.clone().filter(|index| view.rows.row(*index).line == cursor.line) {
            let top = view.geometry.row_top(index, view.scroll_y);

            painter.push_fill(
                PointRect::new(text_area.x, top, text_area.width, view.geometry.line_height),
                TEXT_CURRENT_LINE,
            );
        }
    }

    for index in visible.clone() {
        view.paint_selection(painter, index, view.rows.row(index));
    }

    for index in visible.clone() {
        view.paint_row_text(painter, index, view.rows.row(index));
    }

    if visible.contains(&cursor_row) {
        view.paint_cursor(painter);
    }

    if view.settings.shows_margin {
        view.paint_margin(painter);
    }

    painter.pop_clip();
    view.paint_scroll_thumb(painter);
    painter.pop_clip();
}

pub fn lay_out_text_footer(painter: &mut EditorPainter<'_>, footer: PointRect, caption: Option<&str>) {
    painter.push_fill(footer, header_back());
    painter.push_line(
        RegionPoint { x: footer.x, y: footer.y + 0.5 },
        RegionPoint { x: footer.max_x(), y: footer.y + 0.5 },
        1.0,
        header_rule(),
    );

    let Some(caption) = caption else { return };

    let baseline = painter.baseline_centred_in(footer, widget_text_points());

    painter.push_text(
        caption.to_owned(),
        RegionPoint { x: footer.x + FOOTER_PADDING_POINTS, y: baseline },
        widget_text_points(),
        footer_text(),
    );
}
