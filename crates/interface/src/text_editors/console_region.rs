use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, TextEditing};
use crate::hit_path::region_event::{
    CursorShape, KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, insert_typed_text, selected_char_range};
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::{HeaderSide, in_strip_rows};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::text_caret::caret_colour;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_strip::HeaderStrip;
use crate::text_editors::char_advances::CharAdvances;
use crate::text_editors::console_scrollback::{
    ScrollbackSelection, ScrollbackSpot, ShownRow, spot_at, wrapped_row_spans,
};
use crate::text_editors::console_snapshot::{ConsoleLineKind, ConsoleSnapshot};

use crate::layout::header_strip::arrives_tooltip;
use crate::text_editors::editor_header::{
    HEADER_HEIGHT_POINTS, HeaderRelease, HeaderSpec, HeaderStates, lay_out_header,
};
use crate::text_editors::editor_painter::{EditorPainter, shown_line_text};
use crate::text_editors::editor_scroll_bar::{ScrollerBar, scroll_bar_width_points};
use crate::text_editors::header_press::HeaderPress;
use crate::text_editors::text_buffer::INDENT_COLUMNS;
use crate::text_editors::text_editors_colours::{
    DISABLED_ALPHA, console_back, console_cursor_colour, console_error_colour, console_info_colour,
    console_input_colour, console_output_colour, console_select_colour, with_alpha,
};
use crate::text_editors::text_editors_operators::{CONSOLE_CONTEXT_MENU, CONSOLE_PROMPT_CONTROL, ConsoleOperator};
use crate::text_editors::text_part_tree::adopt_text_sections;
use crate::tree::node_id::TreePartId;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_foundation::interface_theme::space_colours::SpaceKind;

const CONSOLE_ICON: &str = "CONSOLE";
const CONSOLE_PROMPT_TITLE: &str = "Python Console";
pub const DEFAULT_CONSOLE_FONT_SIZE_POINTS: f32 = 14.0;
const SMALLEST_FONT_SIZE_POINTS: f32 = 1.0;
const LARGEST_FONT_SIZE_POINTS: f32 = 256.0;
const TEXT_TO_LINE_HEIGHT: f32 = 0.8;
const CONSOLE_MARGIN_UNSCALED_POINTS: f32 = 4.0;
const CURSOR_LINES_EACH_SIDE: f32 = 1.0;

fn colour_of(kind: ConsoleLineKind) -> Rgba {
    match kind {
        ConsoleLineKind::Output => console_output_colour(),
        ConsoleLineKind::Input => console_input_colour(),
        ConsoleLineKind::Info => console_info_colour(),
        ConsoleLineKind::Error => console_error_colour(),
    }
}

fn text_points_of(line_height: f32) -> f32 {
    TEXT_TO_LINE_HEIGHT * line_height
}

fn line_height_of(font_size_points: f32) -> f32 {
    font_size_points * reference_scale_roots().ui_scale_factor
}

fn console_margin_points() -> f32 {
    CONSOLE_MARGIN_UNSCALED_POINTS * reference_scale_roots().ui_scale_factor
}

fn cursor_width_points() -> f32 {
    2.0 * CURSOR_LINES_EACH_SIDE * f32::from(reference_scale_roots().pixel_size_lines)
}

#[derive(Clone)]
pub struct ConsoleRegion {
    header_scroll: HeaderStrip,
    shows_menus: bool,
    header_side: HeaderSide,
    part_tree: SectionedPartTree,
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: ConsoleSnapshot,
    input: TextEditing,
    history: Vec<String>,
    history_index: Option<usize>,
    font_size_points: f32,
    pending_zoom_points: f32,
    advances: CharAdvances,
    view: RegionView,
    scroll_from_bottom: f32,
    scroller: ScrollerBar,
    content_height: f32,
    shown_rows: Vec<ShownRow>,
    prompt_shown: String,
    prompt_rows: Vec<(usize, usize)>,
    prompt_rows_for: Option<(f32, f32)>,
    selection: Option<ScrollbackSelection>,
    selecting: bool,
    focused: bool,
    header: HeaderStates,
    presses: Vec<HeaderPress>,
    header_hits: HitList,
    pointer: Option<RegionPoint>,
    theme: DrawnTheme,
    laid_out: Option<LaidOutRegion>,
    painted: bool,
}

impl Default for ConsoleRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl ConsoleRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header_scroll.tree()]
    }

    pub fn new() -> Self {
        Self {
            header_scroll: HeaderStrip::default(),
            shows_menus: true,
            header_side: HeaderSide::Top,
            part_tree: SectionedPartTree::new(TreePartId::CONSOLE),
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: ConsoleSnapshot::default(),
            input: TextEditing::default(),
            history: Vec::new(),
            history_index: None,
            font_size_points: DEFAULT_CONSOLE_FONT_SIZE_POINTS,
            pending_zoom_points: 0.0,
            advances: CharAdvances::new(text_points_of(line_height_of(DEFAULT_CONSOLE_FONT_SIZE_POINTS))),
            view: RegionView::default(),
            scroll_from_bottom: 0.0,
            scroller: ScrollerBar::default(),
            content_height: 0.0,
            shown_rows: Vec::new(),
            prompt_shown: String::new(),
            prompt_rows: vec![(0, 0)],
            prompt_rows_for: None,
            selection: None,
            selecting: false,
            focused: false,
            header: HeaderStates::default(),
            presses: Vec::new(),
            header_hits: HitList::default(),
            pointer: None,
            theme: default_theme(),
            laid_out: None,
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &ConsoleSnapshot {
        &self.snapshot
    }

    pub fn input_line(&self) -> &str {
        &self.input.text
    }

    pub fn history(&self) -> &[String] {
        &self.history
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn font_size_points(&self) -> f32 {
        self.font_size_points
    }

    pub fn line_height_points(&self) -> f32 {
        line_height_of(self.font_size_points)
    }

    pub fn selected_scrollback(&self) -> Option<String> {
        let selection = self.selection.filter(|selection| !selection.is_empty())?;

        Some(selection.text_in(&self.snapshot.scrollback))
    }

    pub fn adopt(&mut self, snapshot: ConsoleSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        if !snapshot.executes {
            self.focused = false;
        }
        if snapshot.scrollback != self.snapshot.scrollback {
            self.selection = None;
            self.selecting = false;
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.forget_layout();
        }
        if self.laid_out.is_none() {
            let built = self.build_layout(atlas);
            self.laid_out = Some(built);
        }

        self.laid_out.get_or_insert_with(LaidOutRegion::default)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        if let Some(header_tooltip) = self.header.tooltip(&self.header_hits) {
            return Some(header_tooltip);
        }

        let prompt_top = self.prompt_top();
        let over_prompt = self.pointer.is_some_and(|point| {
            self.body().contains(point) && point.y >= prompt_top && point.y < prompt_top + self.prompt_height()
        });

        (over_prompt && !self.snapshot.executes).then(|| match &self.snapshot.needs_python {
            Some(reason) => format!("{CONSOLE_PROMPT_TITLE}: {reason}"),
            None => arrives_tooltip(CONSOLE_PROMPT_TITLE, &self.snapshot.arrives),
        })
    }

    fn body(&self) -> PointRect {
        self.split_header().1
    }

    fn header_bar(&self) -> PointRect {
        self.split_header().0
    }

    fn split_header(&self) -> (PointRect, PointRect) {
        let whole = PointRect::new(0.0, 0.0, self.view.width_points.max(0.0), self.view.height_points.max(0.0));

        self.header_side.split(whole, HEADER_HEIGHT_POINTS)
    }

    pub fn set_header_side(&mut self, side: HeaderSide) {
        if side != self.header_side {
            self.header_side = side;
            self.forget_layout();
        }
    }

    fn text_width(&self) -> f32 {
        (self.view.width_points - 2.0 * console_margin_points() - scroll_bar_width_points()).max(0.0)
    }

    fn prompt_height(&self) -> f32 {
        self.prompt_rows.len() as f32 * self.line_height_points()
    }

    fn prompt_top(&self) -> f32 {
        self.body().max_y() - console_margin_points() - self.prompt_height() + self.scroll_from_bottom
    }

    fn refresh_prompt_rows(&mut self) {
        let mut shown = self.snapshot.prompt.clone();

        shown.push_str(&self.input.text);

        let measured = (self.text_width(), self.advances.size_points());
        if self.prompt_shown == shown && self.prompt_rows_for == Some(measured) {
            return;
        }

        self.prompt_rows = wrapped_row_spans(&shown, &self.advances, measured.0);
        self.prompt_shown = shown;
        self.prompt_rows_for = Some(measured);
    }

    fn prompt_row_text(&self, row: usize) -> String {
        let (start_chars, end_chars) = self.prompt_rows.get(row).copied().unwrap_or((0, 0));

        self.prompt_shown.chars().skip(start_chars).take(end_chars - start_chars).collect()
    }

    fn prompt_spot_of(&self, position_chars: usize) -> (usize, f32) {
        let row = self.prompt_rows.iter().rposition(|(start_chars, _)| *start_chars <= position_chars).unwrap_or(0);
        let (start_chars, _) = self.prompt_rows.get(row).copied().unwrap_or((0, 0));
        let text = self.prompt_row_text(row);

        (row, self.advances.width_of_chars(&text, position_chars - start_chars))
    }

    fn build_layout(&mut self, atlas: &mut TextMeasure) -> LaidOutRegion {
        self.advances.measure_ascii(atlas);
        for line in &self.snapshot.scrollback {
            self.advances.measure_line(atlas, &line.text);
        }

        self.advances.measure_line(atlas, &self.snapshot.prompt);
        self.advances.measure_line(atlas, &self.input.text);
        self.refresh_prompt_rows();

        let body = self.body();
        let text_width = self.text_width();
        let text_points = self.advances.size_points();
        let mut painter = EditorPainter::new(atlas, &self.theme, console_back());

        painter.push_fill(body, console_back());
        painter.push_clip(body);

        let ascent = painter.ascent(text_points);
        let line_height = self.line_height_points();
        let prompt_top = self.prompt_top();

        self.paint_prompt(&mut painter, prompt_top, ascent);

        let mut shown_rows = Vec::new();
        let mut row_top = prompt_top;
        let mut total_rows = self.prompt_rows.len();

        for (line_index, line) in self.snapshot.scrollback.iter().enumerate().rev() {
            let spans = wrapped_row_spans(&line.text, &self.advances, text_width);

            total_rows += spans.len();

            for (start_chars, end_chars) in spans.into_iter().rev() {
                row_top -= line_height;
                if row_top + line_height < body.y || row_top > body.max_y() {
                    continue;
                }

                let row = ShownRow { line: line_index, start_chars, end_chars, top: row_top };

                self.paint_row_selection(&mut painter, &row, &line.text);

                let row_text: String = line.text.chars().skip(start_chars).take(end_chars - start_chars).collect();
                let origin = RegionPoint { x: console_margin_points(), y: (row_top + ascent).round() };

                painter.push_mono_text(shown_line_text(&row_text), origin, text_points, colour_of(line.kind));
                shown_rows.push(row);
            }
        }

        self.shown_rows = shown_rows;
        self.content_height = total_rows as f32 * line_height + 2.0 * console_margin_points();

        let drawn_scroller = self.paint_scroll_thumb(&mut painter, body);

        painter.pop_clip();
        painter.cut_section(RegionType::Window);

        let spec = HeaderSpec::plain(SpaceKind::Console, "console", CONSOLE_ICON, self.shows_menus);

        lay_out_header(&mut painter, self.header_bar(), &spec, self.header, &mut self.header_scroll);

        painter.cut_section(RegionType::Header);

        let (laid_out, presses, body_tree, sections) = painter.finish(self.content_height);
        let region_reads = self.reads_of(RegionType::Window);

        let widgets = self.header_scroll.tree().widget_reads().chain(body_tree.widget_reads());

        adopt_text_sections(&mut self.part_tree, &laid_out, &sections, widgets, &region_reads);
        self.body_tree = body_tree;

        match drawn_scroller {
            Some((track, scrolled_fraction)) => {
                self.scroller.note_drawn(track, self.content_height, body.height, scrolled_fraction)
            }
            None => self.scroller.forget_drawn(),
        }

        self.presses = presses;
        self.header_hits = laid_out.hits.clone();

        laid_out
    }

    fn paint_row_selection(&self, painter: &mut EditorPainter<'_>, row: &ShownRow, text: &str) {
        let Some((from, to)) = self.selection.and_then(|selection| selection.chars_on_row(row)) else { return };

        let row_text: String = text.chars().skip(row.start_chars).collect();
        let left = self.advances.width_of_chars(&row_text, from - row.start_chars);
        let right = self.advances.width_of_chars(&row_text, to - row.start_chars);
        let rect = PointRect::new(console_margin_points() + left, row.top, right - left, self.line_height_points());

        painter.push_fill(rect, console_select_colour());
    }

    fn paint_prompt_selection(&self, painter: &mut EditorPainter<'_>, top: f32, from_chars: usize, to_chars: usize) {
        for (row, (start_chars, end_chars)) in self.prompt_rows.iter().enumerate() {
            let from = from_chars.max(*start_chars);
            let to = to_chars.min(*end_chars);
            if from >= to {
                continue;
            }

            let text = self.prompt_row_text(row);
            let left = self.advances.width_of_chars(&text, from - start_chars);
            let right = self.advances.width_of_chars(&text, to - start_chars);
            let row_top = top + row as f32 * self.line_height_points();

            painter.push_fill(
                PointRect::new(console_margin_points() + left, row_top, right - left, self.line_height_points()),
                console_select_colour(),
            );
        }
    }

    fn paint_prompt(&self, painter: &mut EditorPainter<'_>, top: f32, ascent: f32) {
        let alpha = if self.snapshot.executes { 1.0 } else { DISABLED_ALPHA };
        let text_points = self.advances.size_points();
        let colour = with_alpha(console_input_colour(), alpha);
        let prompt_chars = self.snapshot.prompt.chars().count();

        if let Some((start, end)) = selected_char_range(&self.input) {
            self.paint_prompt_selection(painter, top, prompt_chars + start, prompt_chars + end);
        }

        for row in 0..self.prompt_rows.len() {
            let baseline = (top + row as f32 * self.line_height_points() + ascent).round();
            let origin = RegionPoint { x: console_margin_points(), y: baseline };

            painter.push_mono_text(shown_line_text(&self.prompt_row_text(row)), origin, text_points, colour);
        }

        if self.snapshot.executes {
            let (row, cursor_x) = self.prompt_spot_of(prompt_chars + self.input.cursor_chars);
            let resting = if self.focused {
                console_cursor_colour()
            } else {
                with_alpha(console_cursor_colour(), DISABLED_ALPHA)
            };
            let colour = caret_colour(resting);
            let pixel_points = f32::from(reference_scale_roots().pixel_size_lines);
            let rect = PointRect::new(
                (console_margin_points() + cursor_x).round() - CURSOR_LINES_EACH_SIDE * pixel_points,
                top + row as f32 * self.line_height_points(),
                cursor_width_points(),
                self.line_height_points(),
            );

            painter.push_fill(rect, colour);
        }
    }

    fn paint_scroll_thumb(&self, painter: &mut EditorPainter<'_>, body: PointRect) -> Option<(PointRect, f32)> {
        if self.content_height <= body.height || body.height <= 0.0 {
            return None;
        }

        let track = PointRect::new(
            body.max_x() - scroll_bar_width_points() - 2.0,
            body.y + 2.0,
            scroll_bar_width_points(),
            (body.height - 4.0).max(0.0),
        );
        let furthest = (self.content_height - body.height).max(1.0);
        let scrolled_fraction = 1.0 - self.scroll_from_bottom / furthest;

        painter.push_scroll_thumb(track, body.height / self.content_height, scrolled_fraction);

        Some((track, scrolled_fraction))
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = RegionReply::default();
        let input_before = self.input.clone();
        let selection_before = self.selection;

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                reply.redraw = true;
            }
            RegionEvent::PointerMoved { point, .. } => self.move_pointer(*point, &mut reply),
            RegionEvent::PointerLeft => {
                self.pointer = None;
                reply.redraw = self.header.leave();
            }
            RegionEvent::PointerPressed { point, button, modifiers, .. } => {
                self.press_pointer(*point, *button, *modifiers, &mut reply)
            }
            RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, .. } => {
                self.release_pointer(*point, &mut reply)
            }
            RegionEvent::PointerReleased { .. } => {}
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
            | RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. }
                if in_strip_rows(self.header_bar(), *point) =>
            {
                self.scroll_header_strip(*delta_x_points, *delta_y_points, &mut reply)
            }
            RegionEvent::Scrolled { point, delta_y_points, .. } => self.scroll_by(*point, *delta_y_points, &mut reply),
            RegionEvent::ModifiedScroll { point, delta_y_points, modifiers, .. } => {
                if modifiers.control || modifiers.command {
                    if self.body().contains(*point) && *delta_y_points != 0.0 {
                        self.zoom_by(delta_y_points.signum(), &mut reply);
                    }
                } else {
                    self.scroll_by(*point, *delta_y_points, &mut reply);
                }
            }
            RegionEvent::Magnified { point, scale_delta } => {
                if self.body().contains(*point) {
                    self.pending_zoom_points += scale_delta * self.font_size_points;

                    let steps = self.pending_zoom_points.trunc();

                    if steps != 0.0 {
                        self.pending_zoom_points -= steps;
                        self.zoom_by(steps, &mut reply);
                    }
                }
            }
            RegionEvent::KeyPressed { key, modifiers } => self.press_key(key, *modifiers, &mut reply),
            RegionEvent::TextTyped { text } => {
                if self.accepts_typing() && !text.is_empty() {
                    insert_typed_text(&mut self.input, &text.replace(['\n', '\r'], " "));
                }
            }
            RegionEvent::MenuChosen { .. } | RegionEvent::MenuDismissed { .. } => {
                reply.redraw = self.header.close_menu()
            }
            RegionEvent::ColourChosen { .. } => {}
        }

        if self.input != input_before {
            self.scroll_from_bottom = 0.0;
            reply.redraw = true;
        }
        if self.selection != selection_before {
            reply.redraw = true;
        }
        if reply.redraw || !reply.commands.is_empty() {
            reply.redraw = true;
            self.forget_layout();
        }

        let over_body = self.pointer.is_some_and(|point| self.body().contains(point));

        reply.cursor = if over_body { CursorShape::Text } else { CursorShape::Arrow };
        reply.tooltip = self.hovered_tooltip();

        reply
    }

    fn accepts_typing(&self) -> bool {
        self.focused && self.snapshot.executes
    }

    fn scrollback_spot_at(&self, point: RegionPoint) -> Option<ScrollbackSpot> {
        spot_at(
            &self.shown_rows,
            point,
            self.line_height_points(),
            console_margin_points(),
            &self.snapshot.scrollback,
            &self.advances,
        )
    }

    fn move_pointer(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        self.pointer = Some(point);
        if self.scroller.is_held() {
            if let Some(points) = self.scroller.dragged_points(point) {
                self.scroll_to(self.scroll_from_bottom - points, reply);
            }

            return;
        }
        if self.selecting {
            if let (Some(spot), Some(selection)) = (self.scrollback_spot_at(point), self.selection.as_mut()) {
                selection.cursor = spot;
            }

            return;
        }

        reply.redraw = self.header.hover(point, &self.header_hits);
    }

    fn scroll_header_strip(&mut self, delta_x_points: f32, delta_y_points: f32, reply: &mut RegionReply) {
        if !self.header_scroll.scrolled(delta_x_points, delta_y_points) {
            return;
        }

        self.forget_layout();
        reply.redraw = true;
    }

    fn press_pointer(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) {
        self.pointer = Some(point);
        if in_strip_rows(self.header_bar(), point) {
            if button == LogicalPointerButton::Primary {
                self.header.press(point, &self.header_hits, &self.presses, &[], reply);
            }

            return;
        }
        if button == LogicalPointerButton::Secondary {
            reply.commands.push(RegionCommand::OpenMenu {
                control_id: CONSOLE_CONTEXT_MENU.to_owned(),
                options: Vec::new(),
                below: PointRect::new(point.x, point.y, 0.0, 0.0),
            });
            return;
        }
        if button != LogicalPointerButton::Primary || !self.body().contains(point) {
            return;
        }
        if self.scroller.takes_press(point) {
            reply.redraw = true;

            return;
        }

        if point.y < self.prompt_top() {
            let Some(spot) = self.scrollback_spot_at(point) else {
                self.selection = None;
                return;
            };

            let anchor = match self.selection {
                Some(selection) if modifiers.shift => selection.anchor,
                _ => spot,
            };

            self.selection = Some(ScrollbackSelection { anchor, cursor: spot });
            self.selecting = true;

            return;
        }

        self.selection = None;

        if self.snapshot.executes && !self.focused {
            self.focused = true;
            reply.commands.push(RegionCommand::StartTextEditing { control_id: CONSOLE_PROMPT_CONTROL.to_owned() });
        }
    }

    fn release_pointer(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        if self.scroller.is_held() {
            if let Some(points) = self.scroller.released_points() {
                self.scroll_to(self.scroll_from_bottom - points, reply);
            }

            reply.redraw = true;

            return;
        }
        if self.selecting {
            self.selecting = false;
            if self.selection.is_some_and(|selection| selection.is_empty()) {
                self.selection = None;
            }

            return;
        }
        let Some(release) = self.header.release(point, &self.header_hits, &self.presses) else { return };

        reply.redraw = true;

        if let HeaderRelease::Perform(HeaderPress::Run(operation)) = release {
            reply.commands.push(RegionCommand::RunOperator { operation });
        }
    }

    fn scroll_by(&mut self, point: RegionPoint, delta_y: f32, reply: &mut RegionReply) {
        if !self.body().contains(point) {
            return;
        }

        self.scroll_to(self.scroll_from_bottom + delta_y, reply);
    }

    fn scroll_to(&mut self, wanted: f32, reply: &mut RegionReply) {
        let furthest = (self.content_height - self.body().height).max(0.0);
        let scrolled = wanted.clamp(0.0, furthest);

        reply.redraw = scrolled != self.scroll_from_bottom;
        self.scroll_from_bottom = scrolled;
    }

    pub fn stepped_text_size(&mut self, steps_points: f32) -> bool {
        let mut reply = RegionReply::default();

        self.zoom_by(steps_points, &mut reply);

        reply.redraw
    }

    fn zoom_by(&mut self, steps_points: f32, reply: &mut RegionReply) {
        let after =
            (self.font_size_points + steps_points).round().clamp(SMALLEST_FONT_SIZE_POINTS, LARGEST_FONT_SIZE_POINTS);

        if after == self.font_size_points {
            return;
        }

        self.font_size_points = after;
        self.advances = CharAdvances::new(text_points_of(line_height_of(after)));
        self.scroll_from_bottom = 0.0;
        reply.redraw = true;
    }

    fn copy_selection(&self, reply: &mut RegionReply) {
        let text = match self.selected_scrollback() {
            Some(text) => text,
            None => match selected_char_range(&self.input) {
                Some((start, end)) => self.input.text.chars().skip(start).take(end - start).collect(),
                None => return,
            },
        };

        reply.commands.push(RegionCommand::RunOperator { operation: (ConsoleOperator::Copy { text }).into() });
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) {
        let shortcut = modifiers.command || modifiers.control;
        if key == "c" && shortcut {
            self.copy_selection(reply);
            return;
        }
        if !self.accepts_typing() {
            return;
        }

        let rows_before = self.prompt_rows.len();

        match key {
            "up" => self.step_history(true),
            "down" => self.step_history(false),
            "tab" => insert_typed_text(&mut self.input, &" ".repeat(INDENT_COLUMNS)),
            "v" if shortcut => {
                reply.commands.push(RegionCommand::RunOperator { operation: ConsoleOperator::Paste.into() })
            }
            _ => match apply_text_key(&mut self.input, key, modifiers) {
                TextKeyOutcome::Committed => self.execute_input(reply),
                TextKeyOutcome::Cancelled => {
                    self.focused = false;
                    reply.commands.push(RegionCommand::EndTextEditing);
                }
                TextKeyOutcome::Edited | TextKeyOutcome::Ignored => {}
            },
        }

        self.refresh_prompt_rows();

        if self.prompt_rows.len() != rows_before {
            self.forget_layout();
            reply.redraw = true;
        }
    }

    fn execute_input(&mut self, reply: &mut RegionReply) {
        let line = std::mem::take(&mut self.input).text;

        if !line.trim().is_empty() && self.history.last() != Some(&line) {
            self.history.push(line.clone());
        }

        self.history_index = None;
        reply.commands.push(RegionCommand::RunOperator { operation: (ConsoleOperator::Execute { line }).into() });
    }

    fn step_history(&mut self, backwards: bool) {
        if self.history.is_empty() {
            return;
        }

        let index = match (self.history_index, backwards) {
            (None, true) => Some(self.history.len() - 1),
            (None, false) => None,
            (Some(index), true) => Some(index.saturating_sub(1)),
            (Some(index), false) if index + 1 < self.history.len() => Some(index + 1),
            (Some(_), false) => None,
        };
        let text = index.and_then(|index| self.history.get(index)).cloned().unwrap_or_default();

        self.history_index = index;
        self.input =
            TextEditing { widget: None, cursor_chars: text.chars().count(), text, selection_start_chars: None };
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.shows_menus {
            return;
        }

        self.shows_menus = shows_menus;
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.laid_out = None;
        self.painted = false;
    }
}
