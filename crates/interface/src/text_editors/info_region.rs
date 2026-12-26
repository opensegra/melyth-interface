use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::HitList;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::{HeaderSide, in_strip_rows};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_strip::HeaderStrip;

use crate::text_editors::editor_header::{
    HEADER_HEIGHT_POINTS, HeaderRelease, HeaderSpec, HeaderStates, lay_out_header,
};
use crate::text_editors::editor_painter::{EditorPainter, shown_line_text};
use crate::text_editors::editor_scroll_bar::{ScrollerBar, scroll_bar_width_points};
use crate::text_editors::header_press::HeaderPress;
use crate::text_editors::info_snapshot::{InfoRow, InfoRowKind, InfoSnapshot};
use crate::text_editors::text_editors_colours::{
    info_back, info_debug_colour, info_debug_text_colour, info_empty_text, info_error_colour, info_error_text_colour,
    info_info_colour, info_info_text_colour, info_operator_colour, info_operator_text_colour, info_property_colour,
    info_property_text_colour, info_selected_colour, info_selected_text_colour, info_text, info_warning_colour,
    info_warning_text_colour, shaded,
};
use crate::text_editors::text_editors_operators::{INFO_CONTEXT_MENU, InfoOperator, InfoSelectAll};
use crate::text_editors::text_part_tree::adopt_text_sections;
use crate::tree::node_id::TreePartId;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_foundation::interface_theme::space_colours::SpaceKind;

const INFO_ICON: &str = "INFO";
const INFO_LINE_HEIGHT_UNSCALED_POINTS: f32 = 17.0;
const INFO_ROW_PADDING_SHARE: f32 = 0.4;
const INFO_TEXT_SHARE: f32 = 0.8;
const INFO_MARGIN_POINTS: f32 = 9.0;
const INFO_TEXT_LEFT_POINTS: f32 = INFO_MARGIN_POINTS + 20.0;
const ICON_POINTS: f32 = 16.0;
const ICON_BACK_POINTS: f32 = 1.2 * ICON_POINTS;
const ICON_BACK_RADIUS_POINTS: f32 = 4.0;
const ZEBRA_SHADE_STEPS: f32 = 4.0;
const DRAG_THRESHOLD_POINTS: f32 = 3.0;

fn info_line_height_points() -> f32 {
    INFO_LINE_HEIGHT_UNSCALED_POINTS * reference_scale_roots().ui_scale_factor
}

fn info_row_padding_points() -> f32 {
    INFO_ROW_PADDING_SHARE * info_line_height_points()
}

fn info_text_points() -> f32 {
    INFO_TEXT_SHARE * info_line_height_points()
}

fn icon_back_of(kind: InfoRowKind) -> Rgba {
    match kind {
        InfoRowKind::Operation => info_operator_colour(),
        InfoRowKind::Property => info_property_colour(),
        InfoRowKind::Debug => info_debug_colour(),
        InfoRowKind::Info => info_info_colour(),
        InfoRowKind::Warning => info_warning_colour(),
        InfoRowKind::Error => info_error_colour(),
    }
}

fn icon_text_of(kind: InfoRowKind) -> Rgba {
    match kind {
        InfoRowKind::Operation => info_operator_text_colour(),
        InfoRowKind::Property => info_property_text_colour(),
        InfoRowKind::Debug => info_debug_text_colour(),
        InfoRowKind::Info => info_info_text_colour(),
        InfoRowKind::Warning => info_warning_text_colour(),
        InfoRowKind::Error => info_error_text_colour(),
    }
}

fn row_height_of(row: &InfoRow) -> f32 {
    let lines = row.text.split('\n').count().max(1);

    lines as f32 * info_line_height_points() + 2.0 * info_row_padding_points()
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct RowPress {
    start: RegionPoint,
    pressed_report: Option<i64>,
    dragging: bool,
    last_end: Option<Option<i64>>,
    extends: bool,
}

#[derive(Clone)]
pub struct InfoRegion {
    header_scroll: HeaderStrip,
    shows_menus: bool,
    header_side: HeaderSide,
    part_tree: SectionedPartTree,
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: InfoSnapshot,
    row_tops: Vec<f32>,
    content_height: f32,
    view: RegionView,
    scroll_y: f32,
    follows_bottom: bool,
    box_armed: bool,
    press: Option<RowPress>,
    scroller: ScrollerBar,
    header: HeaderStates,
    presses: Vec<HeaderPress>,
    header_hits: HitList,
    theme: DrawnTheme,
    laid_out: Option<LaidOutRegion>,
    painted: bool,
}

impl Default for InfoRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl InfoRegion {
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
            part_tree: SectionedPartTree::new(TreePartId::INFO),
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: InfoSnapshot::default(),
            row_tops: Vec::new(),
            content_height: 0.0,
            view: RegionView::default(),
            scroll_y: 0.0,
            follows_bottom: true,
            box_armed: false,
            press: None,
            scroller: ScrollerBar::default(),
            header: HeaderStates::default(),
            presses: Vec::new(),
            header_hits: HitList::default(),
            theme: default_theme(),
            laid_out: None,
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &InfoSnapshot {
        &self.snapshot
    }

    pub fn scroll_y_points(&self) -> f32 {
        self.scroll_y
    }

    pub fn is_box_armed(&self) -> bool {
        self.box_armed
    }

    pub fn adopt(&mut self, snapshot: InfoSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.measure_rows();
        self.settle_scroll();
        self.forget_layout();
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.settle_scroll();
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
        self.header.tooltip(&self.header_hits)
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

    fn measure_rows(&mut self) {
        let mut top = 0.0;

        self.row_tops.clear();
        for row in &self.snapshot.reports {
            self.row_tops.push(top);
            top += row_height_of(row);
        }

        self.content_height = top + INFO_MARGIN_POINTS;
    }

    fn furthest_scroll(&self) -> f32 {
        (self.content_height - self.body().height).max(0.0)
    }

    fn settle_scroll(&mut self) {
        let furthest = self.furthest_scroll();

        self.scroll_y = if self.follows_bottom { furthest } else { self.scroll_y.clamp(0.0, furthest) };
    }

    fn build_layout(&mut self, atlas: &mut TextMeasure) -> LaidOutRegion {
        let body = self.body();
        let mut painter = EditorPainter::new(atlas, &self.theme, info_back());

        painter.push_fill(body, info_back());
        painter.push_clip(body);

        if self.snapshot.reports.is_empty() {
            let message = self.snapshot.empty_message.clone();
            let width = painter.measure(&message, widget_text_points());
            let baseline = painter.baseline_centred_in(body, widget_text_points());
            let x = (body.x + 0.5 * (body.width - width)).max(body.x + INFO_MARGIN_POINTS).round();

            painter.push_text(message, RegionPoint { x, y: baseline }, widget_text_points(), info_empty_text());
        }

        let mut drawn_scroller = None;
        let ascent = painter.ascent(info_text_points());

        for (index, (row, row_top)) in self.snapshot.reports.iter().zip(&self.row_tops).enumerate() {
            let top = body.y + row_top - self.scroll_y;
            let height = row_height_of(row);
            if top + height < body.y || top > body.max_y() {
                continue;
            }

            let from_newest = self.snapshot.reports.len() - 1 - index;

            paint_row(&mut painter, row, PointRect::new(body.x, top, body.width, height), from_newest, ascent);
        }

        if self.content_height > body.height && body.height > 0.0 {
            let track = PointRect::new(
                body.max_x() - scroll_bar_width_points() - 2.0,
                body.y + 2.0,
                scroll_bar_width_points(),
                (body.height - 4.0).max(0.0),
            );
            let furthest = self.furthest_scroll().max(1.0);
            let scrolled_fraction = self.scroll_y / furthest;

            drawn_scroller = Some((track, scrolled_fraction));
            painter.push_scroll_thumb(track, body.height / self.content_height, scrolled_fraction);
        }

        painter.pop_clip();
        painter.cut_section(RegionType::Window);

        let spec = HeaderSpec::plain(SpaceKind::Info, "info", INFO_ICON, self.shows_menus);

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

    fn report_at(&self, point: RegionPoint) -> Option<i64> {
        let body = self.body();
        let content_y = point.y - body.y + self.scroll_y;

        self.snapshot
            .reports
            .iter()
            .zip(&self.row_tops)
            .find(|(row, top)| content_y >= **top && content_y < **top + row_height_of(row))
            .map(|(row, _)| row.id)
    }

    fn has_selection(&self) -> bool {
        self.snapshot.reports.iter().any(|row| row.selected)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = RegionReply::default();

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.settle_scroll();
                reply.redraw = true;
            }
            RegionEvent::PointerMoved { point, .. } => self.move_pointer(*point, &mut reply),
            RegionEvent::PointerLeft => reply.redraw = self.header.leave(),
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
            RegionEvent::Scrolled { point, delta_y_points, .. }
            | RegionEvent::ModifiedScroll { point, delta_y_points, .. } => {
                self.scroll_by(*point, *delta_y_points, &mut reply)
            }
            RegionEvent::Magnified { .. } | RegionEvent::ColourChosen { .. } => {}
            RegionEvent::KeyPressed { key, modifiers } => self.press_key(key, *modifiers, &mut reply),
            RegionEvent::TextTyped { .. } => {}
            RegionEvent::MenuChosen { .. } | RegionEvent::MenuDismissed { .. } => {
                reply.redraw = self.header.close_menu()
            }
        }

        if reply.redraw || !reply.commands.is_empty() {
            reply.redraw = true;
            self.forget_layout();
        }

        reply.tooltip = self.hovered_tooltip();

        reply
    }

    fn scroll_by(&mut self, point: RegionPoint, delta_y: f32, reply: &mut RegionReply) {
        if !self.body().contains(point) {
            return;
        }

        self.scroll_to(self.scroll_y - delta_y, reply);
    }

    fn move_pointer(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        if self.scroller.is_held() {
            if let Some(points) = self.scroller.dragged_points(point) {
                self.scroll_to(self.scroll_y + points, reply);
            }

            return;
        }

        let Some(mut press) = self.press else {
            reply.redraw = self.header.hover(point, &self.header_hits);
            return;
        };

        let moved = (point.x - press.start.x).hypot(point.y - press.start.y);
        if !press.dragging && moved < DRAG_THRESHOLD_POINTS {
            return;
        }

        press.dragging = true;

        let end = self.report_at(point);

        if press.last_end != Some(end) {
            press.last_end = Some(end);

            let operator = InfoOperator::SelectRange { start: press.pressed_report, end, adds: self.box_armed };

            reply.commands.push(RegionCommand::RunOperator { operation: operator.into() });
        }

        self.press = Some(press);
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
        if in_strip_rows(self.header_bar(), point) {
            if button == LogicalPointerButton::Primary {
                self.header.press(point, &self.header_hits, &self.presses, &[], reply);
            }

            return;
        }
        if button == LogicalPointerButton::Secondary {
            reply.commands.push(RegionCommand::OpenMenu {
                control_id: INFO_CONTEXT_MENU.to_owned(),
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

        self.press = Some(RowPress {
            start: point,
            pressed_report: self.report_at(point),
            dragging: false,
            last_end: None,
            extends: modifiers.shift,
        });
    }

    fn scroll_to(&mut self, wanted: f32, reply: &mut RegionReply) {
        let furthest = self.furthest_scroll();
        let scrolled = wanted.clamp(0.0, furthest);

        reply.redraw = scrolled != self.scroll_y;
        self.scroll_y = scrolled;
        self.follows_bottom = scrolled >= furthest;
    }

    fn release_pointer(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        if self.scroller.is_held() {
            let paged = self.scroller.released_points();

            if let Some(points) = paged {
                self.scroll_to(self.scroll_y + points, reply);
            }

            reply.redraw = true;

            return;
        }
        if let Some(press) = self.press.take() {
            if !press.dragging
                && let Some(id) = self.report_at(point)
            {
                let operator = InfoOperator::Pick { id, extend: press.extends };
                reply.commands.push(RegionCommand::RunOperator { operation: operator.into() });
            }

            self.box_armed = false;
            reply.redraw = true;

            return;
        }
        let Some(release) = self.header.release(point, &self.header_hits, &self.presses) else { return };

        reply.redraw = true;

        if let HeaderRelease::Perform(HeaderPress::Run(operation)) = release {
            reply.commands.push(RegionCommand::RunOperator { operation });
        }
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) {
        let shortcut = modifiers.command || modifiers.control;
        let operator = match key {
            "a" if modifiers.option => Some(InfoOperator::SelectAll(InfoSelectAll::Deselect)),
            "a" if !shortcut => Some(InfoOperator::SelectAll(InfoSelectAll::Select)),
            "i" if shortcut => Some(InfoOperator::SelectAll(InfoSelectAll::Invert)),
            "b" if !shortcut => {
                self.box_armed = true;
                None
            }
            "x" | "delete" | "forward_delete" if !shortcut && self.has_selection() => Some(InfoOperator::Delete),
            "c" if shortcut && self.has_selection() => Some(InfoOperator::Copy),
            _ => None,
        };

        if let Some(operator) = operator {
            reply.commands.push(RegionCommand::RunOperator { operation: operator.into() });
        }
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

fn paint_row(painter: &mut EditorPainter<'_>, row: &InfoRow, rect: PointRect, from_newest: usize, ascent: f32) {
    let shade = if from_newest % 2 == 1 { ZEBRA_SHADE_STEPS } else { -ZEBRA_SHADE_STEPS };
    let back = if row.selected { info_selected_colour() } else { info_back() };

    painter.push_fill(rect, shaded(back, shade));

    let (icon_back, icon_tint) = if row.selected {
        (info_selected_text_colour(), info_selected_colour())
    } else {
        (icon_back_of(row.kind), icon_text_of(row.kind))
    };
    let icon_left = INFO_TEXT_LEFT_POINTS - 1.2 * ICON_BACK_POINTS;
    let icon_top = rect.y + 0.5 * (info_line_height_points() + 2.0 * info_row_padding_points() - ICON_BACK_POINTS);
    let back_rect = PointRect::new(icon_left, icon_top, ICON_BACK_POINTS, ICON_BACK_POINTS);

    painter.push_rounded_fill(back_rect, ICON_BACK_RADIUS_POINTS, icon_back);

    let inset = 0.5 * (ICON_BACK_POINTS - ICON_POINTS);

    painter.push_icon(
        PointRect::new(back_rect.x + inset, back_rect.y + inset, ICON_POINTS, ICON_POINTS),
        row.kind.icon(),
        icon_tint,
    );

    let text_colour = if row.selected { info_selected_text_colour() } else { info_text() };

    for (line_index, line) in row.text.split('\n').enumerate() {
        let top = rect.y + info_row_padding_points() + line_index as f32 * info_line_height_points();
        let origin = RegionPoint { x: INFO_TEXT_LEFT_POINTS, y: (top + ascent).round() };

        painter.push_mono_text(shown_line_text(line), origin, info_text_points(), text_colour);
    }
}
