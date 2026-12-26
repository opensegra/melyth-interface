use crate::layout::header_side::{HeaderSide, in_strip_rows};
use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitList;
use crate::hit_path::region_event::{
    CursorShape, KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::region::live_property::LiveProperty;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_strip::HeaderStrip;
use crate::text_editors::char_advances::CharAdvances;
use crate::text_editors::editor_scroll_bar::ScrollerBar;

use crate::text_editors::editor_header::{HeaderRelease, HeaderStates, lay_out_header};
use crate::text_editors::editor_painter::EditorPainter;
use crate::text_editors::header_press::HeaderPress;
use crate::text_editors::language_syntax::openings_of_lines;
use crate::text_editors::python_syntax::LineOpening;
use crate::text_editors::text_buffer::{CharacterTextPosition, TextBuffer};
use crate::text_editors::text_editor_body::{
    DEFAULT_TEXT_POINTS, LARGEST_TEXT_POINTS, SIDEBAR_WIDTH_POINTS, SMALLEST_TEXT_POINTS, TextBodyView, TextGeometry,
    TextGeometryInputs, TextViewSettings, lay_out_text_body, lay_out_text_footer, line_height_of, text_scroll_track,
};
use crate::text_editors::text_editor_keys::{TextKeyOutcome, apply_text_editor_key};
use crate::text_editors::text_editor_sidebar::TextSidebar;
use crate::text_editors::text_editor_snapshot::{ShownText, TextEditorSnapshot};
use crate::text_editors::text_editors_colours::text_back;
use crate::text_editors::text_editors_operators::{TEXT_BODY_CONTROL, TEXT_CONTEXT_MENU};
use crate::text_editors::text_operator_ids::TextOperator;
use crate::text_editors::text_part_tree::adopt_text_sections;
use crate::text_editors::text_rows::TextRows;
use crate::text_editors::view_flag::ViewFlag;
use crate::tree::node_id::TreePartId;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::text_buffer::syntax_language::SyntaxLanguage;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::names::name_words::leads_with;

mod text_editor_header_spec;
mod text_view_rows;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BodyGesture {
    Selecting,
    InSidebar,
}

fn merge_reply(into: &mut RegionReply, from: RegionReply) {
    into.redraw |= from.redraw;
    into.cursor = from.cursor;
    into.hides_cursor |= from.hides_cursor;
    if from.tooltip.is_some() {
        into.tooltip = from.tooltip;
    }

    into.commands.extend(from.commands);
}

#[derive(Clone)]
pub struct TextEditorRegion {
    header_scroll: HeaderStrip,
    shows_menus: bool,
    header_side: HeaderSide,
    footer_on_top: bool,
    part_tree: SectionedPartTree,
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: TextEditorSnapshot,
    buffer: TextBuffer,
    adopted_text: Option<(String, u64)>,
    openings: Vec<LineOpening>,
    openings_revision: Option<(u64, SyntaxLanguage)>,
    rows: TextRows,
    rows_laid_for: Option<(u64, f32, f32, bool, usize, usize)>,
    settings: TextViewSettings,
    advances: CharAdvances,
    view: RegionView,
    scroll_x: f32,
    scroll_y: f32,
    scroller: ScrollerBar,
    focused: bool,
    gesture: Option<BodyGesture>,
    header: HeaderStates,
    presses: Vec<HeaderPress>,
    header_hits: HitList,
    sidebar: TextSidebar,
    sidebar_width_points: f32,
    pending_zoom_points: f32,
    pending_paste: bool,
    pointer: Option<RegionPoint>,
    theme: DrawnTheme,
    laid_out: Option<LaidOutRegion>,
    painted: bool,
    values_read_through: Option<u64>,
}

impl Default for TextEditorRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl TextEditorRegion {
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
            footer_on_top: false,
            part_tree: SectionedPartTree::new(TreePartId::TEXT),
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: TextEditorSnapshot::default(),
            buffer: TextBuffer::default(),
            adopted_text: None,
            openings: Vec::new(),
            openings_revision: None,
            rows: TextRows::default(),
            rows_laid_for: None,
            settings: TextViewSettings::default(),
            advances: CharAdvances::new(DEFAULT_TEXT_POINTS),
            view: RegionView::default(),
            scroll_x: 0.0,
            scroll_y: 0.0,
            scroller: ScrollerBar::default(),
            focused: false,
            gesture: None,
            header: HeaderStates::default(),
            presses: Vec::new(),
            header_hits: HitList::default(),
            sidebar: TextSidebar::new(),
            sidebar_width_points: SIDEBAR_WIDTH_POINTS,
            pending_zoom_points: 0.0,
            pending_paste: false,
            pointer: None,
            theme: default_theme(),
            laid_out: None,
            painted: false,
            values_read_through: None,
        }
    }

    pub fn values_read_through(&self) -> Option<u64> {
        self.values_read_through
    }

    pub fn note_values_read_through(&mut self, revision: u64) {
        self.values_read_through = Some(revision);
    }

    pub fn adopt_shown_text(&mut self, text: Option<ShownText>, reads: Vec<DataKey>) {
        let mut next = self.snapshot.clone();

        next.text = text;
        next.reads = reads;
        self.adopt(next);
    }

    pub fn snapshot(&self) -> &TextEditorSnapshot {
        &self.snapshot
    }

    pub fn buffer(&self) -> &TextBuffer {
        &self.buffer
    }

    pub fn edited_text(&self) -> Option<String> {
        self.snapshot.text.as_ref().map(|_| self.buffer.text())
    }

    pub fn is_focused(&self) -> bool {
        self.focused
    }

    pub fn scroll_y_points(&self) -> f32 {
        self.scroll_y
    }

    pub fn scroll_x_points(&self) -> f32 {
        self.scroll_x
    }

    pub fn shows_line_numbers(&self) -> bool {
        self.settings.shows_line_numbers
    }

    pub fn highlights_syntax(&self) -> bool {
        self.settings.highlights_syntax
    }

    pub fn wraps_words(&self) -> bool {
        self.settings.wraps_words
    }

    pub fn text_size_points(&self) -> f32 {
        self.advances.size_points()
    }

    pub fn sidebar_panel_titles(&self) -> Vec<&str> {
        self.sidebar.panel_titles()
    }

    pub fn sidebar_property_paths(&self) -> &[String] {
        self.sidebar.property_paths()
    }

    pub fn sidebar_needs_values(&self, revision: u64) -> bool {
        self.snapshot.shows_sidebar && self.sidebar.needs_values(revision)
    }

    pub fn adopt_sidebar_values(&mut self, revision: u64, mut live: HashMap<String, LiveProperty>) {
        live.extend(self.view_rows());
        self.sidebar.adopt_values(revision, live);
        if self.sidebar.needs_paint() {
            self.forget_layout();
        }
    }

    fn line_height(&self) -> f32 {
        line_height_of(self.advances.size_points())
    }

    pub fn adopt(&mut self, snapshot: TextEditorSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        let identity = snapshot.text.as_ref().map(|text| (text.name.clone(), text.revision));
        let caret_before = (self.buffer.cursor(), self.buffer.selection());

        if identity != self.adopted_text {
            let body = snapshot.text.as_ref().map_or("", |text| text.body.as_str());
            let renamed = identity.as_ref().map(|(name, _)| name) != self.adopted_text.as_ref().map(|(name, _)| name);

            if renamed {
                self.buffer = TextBuffer::from_text(body);
                self.scroll_x = 0.0;
                self.scroll_y = 0.0;
            } else {
                self.buffer.replace_text(body);
            }

            self.adopted_text = identity;
        }
        if let Some(text) = &snapshot.text {
            self.buffer.place_caret(text.caret, text.anchor);
        }
        if snapshot.text.is_none() {
            self.focused = false;
            self.gesture = None;
        }

        self.advances.set_tab_width(snapshot.tab_width);
        self.snapshot = snapshot;
        self.refresh_openings();
        self.refresh_rows();

        if self.view.width_points > 0.0 && caret_before != (self.buffer.cursor(), self.buffer.selection()) {
            self.reveal_cursor();
        }

        self.clamp_scroll();
        self.forget_layout();
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if self.snapshot.shows_sidebar && self.sidebar.needs_paint() {
            self.forget_layout();
        }
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.clamp_scroll();
            self.forget_layout();
        }
        if self.laid_out.is_none() {
            let built = self.build_layout(atlas);
            self.laid_out = Some(built);
        }

        self.laid_out.get_or_insert_with(LaidOutRegion::default)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted || (self.snapshot.shows_sidebar && self.sidebar.needs_paint())
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        self.header.tooltip(&self.header_hits)
    }

    fn build_layout(&mut self, atlas: &mut TextMeasure) -> LaidOutRegion {
        self.advances.measure_ascii(atlas);
        self.refresh_rows();

        let geometry = self.geometry();

        for index in geometry.visible_rows(self.scroll_y, self.rows.count()) {
            self.advances.measure_line(atlas, self.buffer.line(self.rows.row(index).line));
        }

        self.refresh_rows();

        let mut painter = EditorPainter::new(atlas, &self.theme, text_back());
        let body_view = TextBodyView {
            buffer: &self.buffer,
            rows: &self.rows,
            openings: &self.openings,
            advances: &self.advances,
            settings: self.settings,
            geometry,
            scroll_x: self.scroll_x,
            scroll_y: self.scroll_y,
            has_text: self.snapshot.text.is_some(),
            language: self.snapshot.text.as_ref().and_then(|text| text.language),
            focused: self.focused,
        };

        lay_out_text_body(&mut painter, &body_view);
        painter.cut_section(RegionType::Window);
        self.sidebar.place(geometry.sidebar.unwrap_or_default());
        if geometry.sidebar.is_some() {
            self.sidebar.append_into(&mut painter);
            painter.cut_section(RegionType::Ui);
        }
        if let Some(footer) = geometry.footer {
            lay_out_text_footer(&mut painter, footer, self.footer_caption().as_deref());
            painter.cut_section(RegionType::Footer);
        }

        let mut strip = std::mem::take(&mut self.header_scroll);
        let spec = self.header_spec();

        lay_out_header(&mut painter, self.geometry().header, &spec, self.header, &mut strip);

        self.header_scroll = strip;

        let content_height = self.rows.count() as f32 * geometry.line_height;

        painter.reads = self.snapshot.reads.clone();

        painter.cut_section(RegionType::Header);

        let (laid_out, presses, body_tree, sections) = painter.finish(content_height);
        let region_reads = self.reads_of(RegionType::Window);

        let widgets =
            self.header_scroll.tree().widget_reads().chain(body_tree.widget_reads()).chain(self.sidebar.widget_reads());

        adopt_text_sections(&mut self.part_tree, &laid_out, &sections, widgets, &region_reads);
        self.body_tree = body_tree;

        let body = geometry.body;

        match content_height > body.height && body.height > 0.0 {
            true => self.scroller.note_drawn(
                text_scroll_track(body),
                content_height,
                body.height,
                self.scroll_y / (content_height - body.height).max(1.0),
            ),
            false => self.scroller.forget_drawn(),
        }

        self.header_hits = HitList { targets: laid_out.hits.targets.iter().take(presses.len()).cloned().collect() };
        self.presses = presses;

        laid_out
    }

    fn geometry(&self) -> TextGeometry {
        let inputs = TextGeometryInputs {
            width_points: self.view.width_points,
            height_points: self.view.height_points,
            shows_footer: self.snapshot.shows_footer,
            shows_sidebar: self.snapshot.shows_sidebar,
            sidebar_width_points: self.sidebar_width_points,
            line_count: self.buffer.line_count(),
            settings: self.settings,
            header_side: self.header_side,
            footer_on_top: self.footer_on_top,
        };

        TextGeometry::of_region(inputs, &self.advances)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = RegionReply::default();

        if self.routes_to_sidebar(event) {
            let sidebar_reply = self.sidebar.respond(event);

            merge_reply(&mut reply, sidebar_reply);
            self.focused &= !self.sidebar.is_editing_text();
            if matches!(event, RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. }) {
                self.gesture = Some(BodyGesture::InSidebar);
            }
            if matches!(event, RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. }) {
                self.gesture = None;
            }
            if self.sidebar.needs_paint() {
                reply.redraw = true;
            }
            if reply.redraw || !reply.commands.is_empty() {
                reply.redraw = true;
                self.forget_layout();
            }

            return reply;
        }

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.clamp_scroll();
                reply.redraw = true;
            }
            RegionEvent::PointerMoved { point, modifiers } => self.move_pointer(*point, *modifiers, &mut reply),
            RegionEvent::PointerLeft => {
                self.pointer = None;
                reply.redraw = self.header.leave();
            }
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                self.press_pointer(*point, *button, *modifiers, *clicks, &mut reply)
            }
            RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, .. } => {
                self.release_pointer(*point, &mut reply)
            }
            RegionEvent::PointerReleased { .. } => {}
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
            | RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. }
                if in_strip_rows(self.geometry().header, *point) =>
            {
                self.scroll_header_strip(*delta_x_points, *delta_y_points, &mut reply)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll_by(*point, *delta_x_points, *delta_y_points, &mut reply)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
                self.scroll_with_modifiers(*point, (*delta_x_points, *delta_y_points), *modifiers, &mut reply)
            }
            RegionEvent::Magnified { point, scale_delta } => self.magnify(*point, *scale_delta, &mut reply),
            RegionEvent::ColourChosen { .. } => {}
            RegionEvent::KeyPressed { key, modifiers } => self.press_key(key, *modifiers, &mut reply),
            RegionEvent::TextTyped { text } => self.type_text(text, &mut reply),
            RegionEvent::MenuChosen { .. } | RegionEvent::MenuDismissed { .. } => {
                reply.redraw = self.header.close_menu()
            }
        }

        if reply.redraw || !reply.commands.is_empty() {
            reply.redraw = true;
            self.forget_layout();
        }

        reply.cursor = self.cursor_shape();
        reply.tooltip = self.hovered_tooltip();

        reply
    }

    fn accepts_typing(&self) -> bool {
        self.focused && self.snapshot.text.is_some()
    }

    fn run_text(&self, operator: TextOperator, reply: &mut RegionReply) {
        reply.commands.push(RegionCommand::RunOperator { operation: operator.into() });
    }

    fn type_text(&mut self, typed: &str, reply: &mut RegionReply) {
        if self.pending_paste {
            self.pending_paste = false;
            self.run_text(TextOperator::Paste { text: Some(typed.to_owned()) }, reply);

            return;
        }
        if !self.accepts_typing() {
            return;
        }

        self.run_text(TextOperator::Insert { text: typed.to_owned() }, reply);
    }

    fn spot_at(&self, point: RegionPoint) -> (usize, usize) {
        let position = self.position_at(point);

        (position.line, self.buffer.byte_column_of(position))
    }

    fn cursor_shape(&self) -> CursorShape {
        let over_body = self.pointer.is_some_and(|point| self.geometry().body.contains(point));

        if over_body && self.snapshot.text.is_some() { CursorShape::Text } else { CursorShape::Arrow }
    }

    fn position_at(&self, point: RegionPoint) -> CharacterTextPosition {
        self.geometry().position_at(point, (self.scroll_x, self.scroll_y), &self.buffer, &self.rows, &self.advances)
    }

    fn move_pointer(&mut self, point: RegionPoint, _modifiers: KeyModifiers, reply: &mut RegionReply) {
        self.pointer = Some(point);
        if self.scroller.is_held() {
            if let Some(points) = self.scroller.dragged_points(point) {
                self.scroll_to(self.scroll_y + points, reply);
            }

            return;
        }
        if self.gesture == Some(BodyGesture::Selecting) {
            let (line, column_bytes) = self.spot_at(point);

            self.run_text(TextOperator::SelectionSet { line, column_bytes }, reply);

            return;
        }
        if self.header.hover(point, &self.header_hits) {
            reply.redraw = true;
        }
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
        clicks: u8,
        reply: &mut RegionReply,
    ) {
        self.pointer = Some(point);

        let geometry = self.geometry();
        if in_strip_rows(self.geometry().header, point) {
            if button == LogicalPointerButton::Primary {
                let browsed = self.browsed_texts();

                self.header.press(point, &self.header_hits, &self.presses, &browsed, reply);
            }

            return;
        }
        if !geometry.body.contains(point) {
            return;
        }
        if button == LogicalPointerButton::Secondary {
            reply.commands.push(RegionCommand::OpenMenu {
                control_id: TEXT_CONTEXT_MENU.to_owned(),
                options: Vec::new(),
                below: PointRect::new(point.x, point.y, 0.0, 0.0),
            });
            return;
        }
        if button != LogicalPointerButton::Primary || self.snapshot.text.is_none() {
            return;
        }
        if self.scroller.takes_press(point) {
            reply.redraw = true;

            return;
        }

        let (line, column_bytes) = self.spot_at(point);

        match clicks {
            0 | 1 if modifiers.shift => {
                self.run_text(TextOperator::SelectionSet { line, column_bytes }, reply);
                self.gesture = Some(BodyGesture::Selecting);
            }
            0 | 1 => {
                self.run_text(TextOperator::CursorSet { line, column_bytes }, reply);
                self.gesture = Some(BodyGesture::Selecting);
            }
            2 => {
                self.run_text(TextOperator::CursorSet { line, column_bytes }, reply);
                self.run_text(TextOperator::SelectWord, reply);
            }
            _ => {
                self.run_text(TextOperator::CursorSet { line, column_bytes }, reply);
                self.run_text(TextOperator::SelectLine, reply);
            }
        }

        if !self.focused {
            self.focused = true;
            reply.commands.push(RegionCommand::StartTextEditing { control_id: TEXT_BODY_CONTROL.to_owned() });
        }

        reply.redraw = true;
    }

    fn release_pointer(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        if self.scroller.is_held() {
            if let Some(points) = self.scroller.released_points() {
                self.scroll_to(self.scroll_y + points, reply);
            }

            reply.redraw = true;

            return;
        }
        if self.gesture.take().is_some() {
            return;
        }
        let Some(release) = self.header.release(point, &self.header_hits, &self.presses) else { return };

        reply.redraw = true;

        match release {
            HeaderRelease::Perform(HeaderPress::FlipView(flag)) => self.flip_view(flag),
            HeaderRelease::Perform(HeaderPress::Run(operation)) => {
                reply.commands.push(RegionCommand::RunOperator { operation })
            }
            HeaderRelease::Perform(
                HeaderPress::OpenMenu(_) | HeaderPress::EditorTypeMenu | HeaderPress::BrowseTexts,
            )
            | HeaderRelease::Nothing => {}
        }
    }

    pub fn shows_view(&self, flag: ViewFlag) -> bool {
        match flag {
            ViewFlag::LineNumbers => self.settings.shows_line_numbers,
            ViewFlag::SyntaxHighlight => self.settings.highlights_syntax,
            ViewFlag::WordWrap => self.settings.wraps_words,
            ViewFlag::LineHighlight => self.settings.highlights_line,
            ViewFlag::LiveEdit => self.settings.runs_while_edited,
        }
    }

    pub fn flip_view(&mut self, flag: ViewFlag) {
        match flag {
            ViewFlag::LineHighlight => self.settings.highlights_line = !self.settings.highlights_line,
            ViewFlag::LiveEdit => self.settings.runs_while_edited = !self.settings.runs_while_edited,
            ViewFlag::LineNumbers => self.settings.shows_line_numbers = !self.settings.shows_line_numbers,
            ViewFlag::SyntaxHighlight => self.settings.highlights_syntax = !self.settings.highlights_syntax,
            ViewFlag::WordWrap => {
                self.settings.wraps_words = !self.settings.wraps_words;
                self.scroll_x = 0.0;
                self.refresh_rows();
                self.clamp_scroll();
            }
        }
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) {
        if !self.accepts_typing() {
            return;
        }

        let page_lines = (self.geometry().body.height / self.line_height()).floor().max(1.0) as usize;

        match apply_text_editor_key(key, modifiers, page_lines) {
            TextKeyOutcome::Ignored => {}
            TextKeyOutcome::Operators(operators) => {
                for operator in operators {
                    self.pending_paste |= matches!(operator, TextOperator::Paste { text: None });
                    self.run_text(operator, reply);
                }
            }
            TextKeyOutcome::Unfocus => {
                self.focused = false;
                reply.commands.push(RegionCommand::EndTextEditing);
            }
        }
    }

    fn scroll_by(&mut self, point: RegionPoint, delta_x: f32, delta_y: f32, reply: &mut RegionReply) {
        if !self.geometry().body.contains(point) {
            return;
        }

        let before = (self.scroll_x, self.scroll_y);

        self.scroll_x -= delta_x;
        self.scroll_y -= delta_y;
        self.clamp_scroll();
        reply.redraw = before != (self.scroll_x, self.scroll_y);
    }

    fn scroll_to(&mut self, wanted: f32, reply: &mut RegionReply) {
        let before = self.scroll_y;

        self.scroll_y = wanted;
        self.clamp_scroll();
        reply.redraw = before != self.scroll_y;
    }

    fn furthest_scroll(&self) -> (f32, f32) {
        let geometry = self.geometry();
        let content_height = self.rows.count() as f32 * geometry.line_height;

        if self.settings.wraps_words {
            return (0.0, (content_height - geometry.body.height).max(0.0));
        }

        let widest = self
            .buffer
            .lines()
            .iter()
            .map(|line| self.advances.width_of_chars(line, usize::MAX))
            .fold(0.0_f32, f32::max);

        ((widest - geometry.text_width()).max(0.0), (content_height - geometry.body.height).max(0.0))
    }

    fn clamp_scroll(&mut self) {
        let (furthest_x, furthest_y) = self.furthest_scroll();

        self.scroll_x = self.scroll_x.clamp(0.0, furthest_x);
        self.scroll_y = self.scroll_y.clamp(0.0, furthest_y);
    }

    fn reveal_cursor(&mut self) {
        self.refresh_rows();

        let geometry = self.geometry();
        let cursor = self.buffer.cursor();
        let line_height = geometry.line_height;
        let row = self.rows.row_of(cursor);
        let top = row as f32 * line_height;
        let x = if self.settings.wraps_words {
            0.0
        } else {
            self.advances.width_of_chars(self.buffer.line(cursor.line), cursor.column_chars)
        };

        if top < self.scroll_y {
            self.scroll_y = top;
        } else if top + line_height > self.scroll_y + geometry.body.height {
            self.scroll_y = (top + line_height - geometry.body.height).max(0.0);
        }

        let text_width = geometry.text_width();

        if x < self.scroll_x {
            self.scroll_x = x;
        } else if text_width > 0.0 && x > self.scroll_x + text_width {
            self.scroll_x = x - text_width;
        }

        self.clamp_scroll();
    }

    fn routes_to_sidebar(&self, event: &RegionEvent) -> bool {
        if !self.snapshot.shows_sidebar {
            return false;
        }
        if self.gesture == Some(BodyGesture::InSidebar) {
            return matches!(event, RegionEvent::PointerMoved { .. } | RegionEvent::PointerReleased { .. });
        }

        match event {
            RegionEvent::PointerPressed { point, .. }
            | RegionEvent::Scrolled { point, .. }
            | RegionEvent::ModifiedScroll { point, .. } => self.sidebar.contains(*point),
            RegionEvent::PointerMoved { point, .. } => self.sidebar.contains(*point) && self.gesture.is_none(),
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } => self.sidebar.is_editing_text(),
            RegionEvent::MenuChosen { control_id, .. }
            | RegionEvent::MenuDismissed { control_id }
            | RegionEvent::ColourChosen { control_id, .. } => leads_with(control_id, &["property"], '.'),
            _ => false,
        }
    }

    fn scroll_with_modifiers(
        &mut self,
        point: RegionPoint,
        delta: (f32, f32),
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) {
        let (delta_x, delta_y) = delta;
        if modifiers.control || modifiers.command {
            if self.geometry().body.contains(point) && delta_y != 0.0 {
                self.zoom_by(delta_y.signum(), reply);
            }

            return;
        }
        if modifiers.shift && delta_x == 0.0 {
            return self.scroll_by(point, delta_y, 0.0, reply);
        }

        self.scroll_by(point, delta_x, delta_y, reply);
    }

    fn magnify(&mut self, point: RegionPoint, scale_delta: f32, reply: &mut RegionReply) {
        if !self.geometry().body.contains(point) {
            return;
        }

        self.pending_zoom_points += scale_delta * self.advances.size_points();

        let steps = self.pending_zoom_points.trunc();

        if steps != 0.0 {
            self.pending_zoom_points -= steps;
            self.zoom_by(steps, reply);
        }
    }

    pub fn stepped_text_size(&mut self, steps_points: f32) -> bool {
        let mut reply = RegionReply::default();

        self.zoom_by(steps_points, &mut reply);

        reply.redraw
    }

    fn zoom_by(&mut self, steps_points: f32, reply: &mut RegionReply) {
        let before = self.advances.size_points();
        let after = (before + steps_points).round().clamp(SMALLEST_TEXT_POINTS, LARGEST_TEXT_POINTS);
        if after == before {
            return;
        }

        let top_line = self.scroll_y / line_height_of(before);

        self.advances = self.advances.resized(after);
        self.scroll_y = top_line * line_height_of(after);
        self.scroll_x = 0.0;
        self.clamp_scroll();
        self.show_view_rows();
        reply.redraw = true;
    }

    fn refresh_rows(&mut self) {
        let geometry = self.geometry();
        let laid_for = (
            self.buffer.revision(),
            geometry.text_width(),
            geometry.text_points,
            self.settings.wraps_words,
            self.advances.measured_glyph_count(),
            self.advances.tab_width(),
        );

        if self.rows_laid_for == Some(laid_for) {
            return;
        }

        self.rows = TextRows::of_buffer(&self.buffer, &self.advances, geometry.text_width(), self.settings.wraps_words);
        self.rows_laid_for = Some(laid_for);
    }

    fn refresh_openings(&mut self) {
        let language = self.snapshot.text.as_ref().and_then(|text| text.language).unwrap_or_default();
        let shown = Some((self.buffer.revision(), language));

        if self.openings_revision == shown && self.openings.len() == self.buffer.line_count() {
            return;
        }

        self.openings = openings_of_lines(language, self.buffer.lines());
        self.openings_revision = shown;
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    pub fn set_region_sides(&mut self, header_side: HeaderSide, footer_on_top: bool) {
        if header_side == self.header_side && footer_on_top == self.footer_on_top {
            return;
        }

        self.header_side = header_side;
        self.footer_on_top = footer_on_top;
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
