use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::menu_accelerator_keys::assigned_accelerators;
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow, MenuSearchStart, ROW_HEIGHT_POINTS};
use crate::popup::menu_onset::MenuOnset;
use crate::popup::menu_row_places::{MenuRowPlaces, SCROLL_INTERVAL_SECONDS, SEPARATOR_HEIGHT_POINTS, ScrollEdge};
use crate::popup::popup_colours::{
    DISABLED_ALPHA, PREVIEW_TINT, SUBMENU_ARROW_ALPHA, menu_back_inner, menu_back_outline, menu_back_radius,
    menu_item_radius, menu_item_selected, menu_separator, menu_text, menu_text_dimmed, menu_text_selected,
    widget_unit_points, with_alpha,
};
use crate::popup::popup_event::{DOWN_KEY, LEFT_KEY, PopupEvent, RETURN_KEY, RIGHT_KEY, SPACE_KEY, UP_KEY};
use crate::popup::popup_geometry::PopupPlacement;
use crate::popup::popup_painter::{
    CHECKED_ICON, CHOSEN_ICON, ICON_POINTS, LaidOutPopup, PopupPainter, UNCHECKED_ICON, UNCHOSEN_ICON, UNIT_POINTS,
};
use crate::popup::popup_reply::{ChildPopupRequest, PickedValue, RegionPopupReply};
use crate::popup::popup_spec::PopupContent;

pub const LIST_PADDING_POINTS: f32 = 0.2 * UNIT_POINTS;
const MENU_SEARCH_PREFIX: &str = "menu_search.";
pub const WHEEL_ROW_STEP_POINTS: f32 = 20.0;
pub const PULLDOWN_BOUNDS_POINTS: f32 = 3.0 * UNIT_POINTS;
pub const POPUP_BOUNDS_POINTS: f32 = 2.5 * UNIT_POINTS;
pub const KEYNAV_LOCK_POINTS: f32 = 8.0;
pub const SUBMENU_OPEN_SECONDS: f64 = 0.2;
pub const KEEP_OPEN_SECONDS: f64 = 0.4;
const ROW_PADDING_SHARE: f32 = 0.25;
const ICON_LEFT_SHARE: f32 = 0.2;
const ITEM_BACK_INSET_SHARE: f32 = 0.125;
const SUBMENU_ARROW_SHARE: f32 = 0.4;
const SHORTCUT_SEPARATOR: char = '|';
const SUBMENU_ARROW_TRIM_POINTS: f32 = 2.0;
const SUBMENU_PADDING_POINTS: f32 = 6.0;
const UNDERLINE_DROP_POINTS: f32 = 2.0;
const SHORTCUT_GAP_POINTS: f32 = 16.0;
pub const CLIP_ARROW_FROM_TOP_POINTS: f32 = 6.0;
pub const CLIP_ARROW_FROM_BOTTOM_POINTS: f32 = 10.0;
const ALT_ROW_OFFSET: usize = 10;

pub fn searched_menu_control(menu: &str) -> String {
    format!("{MENU_SEARCH_PREFIX}{menu}")
}

pub fn searched_menu_of(control_id: &str) -> Option<&str> {
    control_id.strip_prefix(MENU_SEARCH_PREFIX)
}

pub struct MenuListRegion {
    spec: MenuListSpec,
    width_points: f32,
    column_width_points: f32,
    places: MenuRowPlaces,
    accelerators: Vec<Option<u32>>,
    title_height_points: f32,
    highlighted: Option<usize>,
    wheel_travel: f32,
    laid_out: Option<LaidOutPopup>,
    has_icon_column: bool,
    has_submenu_rows: bool,
    panel_corners: RoundedCorners,
    pointer: Option<RegionPoint>,
    keynav_from: Option<RegionPoint>,
    submenu_due_seconds: Option<f64>,
    scrolled_seconds: f64,
    panning_from_y: Option<f32>,
    keeps_open_until_seconds: Option<f64>,
    onset: MenuOnset,
}

fn shown_label(row: &MenuRow) -> String {
    match &row.arrives {
        Some(arrives) => format!("{} \u{2014} {}", row.label, arrives),
        None => row.label.clone(),
    }
}

impl MenuListRegion {
    pub fn spec(&self) -> &MenuListSpec {
        &self.spec
    }

    pub fn new(spec: MenuListSpec, atlas: &mut TextMeasure, tallest_points: f32) -> Self {
        let title_height_points = if spec.title.is_some() { ROW_HEIGHT_POINTS } else { 0.0 };
        let first_top = LIST_PADDING_POINTS + title_height_points;
        let places = MenuRowPlaces::of_rows(&spec, first_top, tallest_points - first_top - LIST_PADDING_POINTS);
        let columns = places.columns();
        let has_icon_column = spec.rows.iter().any(|row| !row.heading);
        let has_submenu_rows = spec.rows.iter().any(|row| row.opens_submenu());
        let widest = spec.rows.iter().map(|row| row_text_width_points(row, atlas)).fold(0.0_f32, f32::max);
        let bounds_points = if spec.opened_as_pulldown { PULLDOWN_BOUNDS_POINTS } else { POPUP_BOUNDS_POINTS };
        let width_points = spec.width_points.unwrap_or_else(|| {
            (columns as f32 * (widest + bounds_points) + 2.0 * LIST_PADDING_POINTS)
                .ceil()
                .max(spec.minimum_width_points)
        });
        let column_width_points = (width_points - 2.0 * LIST_PADDING_POINTS) / columns as f32;
        let accelerators = assigned_accelerators(&spec.rows);
        let onset = MenuOnset::of_early_rows(&spec.early_rows);
        let highlighted = spec
            .highlighted
            .as_ref()
            .and_then(|key| spec.rows.iter().position(|row| &row.key == key && row.is_choosable()));

        Self {
            spec,
            width_points,
            column_width_points,
            places,
            accelerators,
            title_height_points,
            highlighted,
            wheel_travel: 0.0,
            laid_out: None,
            has_icon_column,
            has_submenu_rows,
            panel_corners: RoundedCorners::ALL,
            pointer: None,
            keynav_from: None,
            submenu_due_seconds: None,
            scrolled_seconds: 0.0,
            panning_from_y: None,
            keeps_open_until_seconds: None,
            onset,
        }
    }

    pub fn round_panel_corners(&mut self, corners: RoundedCorners) {
        self.panel_corners = corners;
        self.laid_out = None;
    }

    pub fn size_points(&self) -> (f32, f32) {
        let bottom = LIST_PADDING_POINTS + self.title_height_points + self.places.shown_height_points();

        (self.width_points, bottom + LIST_PADDING_POINTS)
    }

    pub fn anchor_row_centre(&self) -> RegionPoint {
        let anchored = self.highlighted.and_then(|index| self.row_rect(index)).or_else(|| self.row_rect(0));
        let top = anchored.map_or(LIST_PADDING_POINTS, |rect| rect.y);
        let left = anchored.map_or(LIST_PADDING_POINTS, |rect| rect.x);

        RegionPoint { x: left, y: top + self.spec.row_height_points() * 0.5 }
    }

    pub fn row_rect(&self, index: usize) -> Option<PointRect> {
        let place = self.places.place_of(index)?;
        let left = LIST_PADDING_POINTS + place.column as f32 * self.column_width_points;
        let height = self.spec.row_height_points();

        if self.places.hides_row(place.top, height) {
            return None;
        }

        Some(PointRect::new(left, place.top, self.column_width_points, height))
    }

    pub fn highlighted_key(&self) -> Option<&str> {
        self.highlighted.and_then(|index| self.spec.rows.get(index)).map(|row| row.key.as_str())
    }

    pub fn is_timing(&self) -> bool {
        self.onset.is_fading()
            || self.submenu_due_seconds.is_some()
            || self.panning_from_y.is_some()
            || self.keeps_open_until_seconds.is_some()
            || self
                .pointer
                .filter(|point| self.is_inside(*point))
                .is_some_and(|point| self.places.scroll_edge_at(point.y).is_some())
    }

    pub fn keeps_open_at(&self, now_seconds: f64) -> bool {
        self.panning_from_y.is_some() || self.keeps_open_until_seconds.is_some_and(|until| now_seconds < until)
    }

    fn starts_column(&self, index: usize) -> bool {
        let column_of = |at: usize| self.places.place_of(at).map(|place| place.column);

        index > 0 && column_of(index) != column_of(index - 1)
    }

    fn row_at(&self, point: RegionPoint) -> Option<usize> {
        (0..self.places.count()).find(|index| self.row_rect(*index).is_some_and(|rect| rect.contains(point)))
    }

    fn is_inside(&self, point: RegionPoint) -> bool {
        let (width, height) = self.size_points();

        PointRect::new(0.0, 0.0, width, height).contains(point)
    }

    fn set_highlighted(&mut self, highlighted: Option<usize>) -> RegionPopupReply {
        if highlighted == self.highlighted {
            return RegionPopupReply::default();
        }

        self.highlighted = highlighted;
        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    fn submenu_request(&self, index: usize, highlights_first: bool) -> Option<ChildPopupRequest> {
        let row = self.spec.rows.get(index).filter(|row| row.opens_submenu())?;
        let anchor = self.row_rect(index)?;
        let highlighted = if highlights_first {
            row.submenu.iter().find(|row| row.is_choosable()).map(|row| row.key.clone())
        } else {
            None
        };
        let submenu = MenuListSpec {
            rows: row.submenu.clone(),
            highlighted,
            search_start: self.spec.search_start,
            searched_menu: Some(row.key.clone()),
            opened_as_submenu: true,
            ..MenuListSpec::default()
        };

        Some(ChildPopupRequest {
            owner_control: row.key.clone(),
            anchor,
            placement: PopupPlacement::BesideAnchor,
            content: PopupContent::MenuList(submenu),
        })
    }

    fn choose(&self, index: usize, from_keyboard: bool) -> RegionPopupReply {
        let Some(row) = self.spec.rows.get(index) else {
            return RegionPopupReply::default();
        };

        if row.heading || !row.enabled {
            return RegionPopupReply::default();
        }

        if row.opens_submenu() {
            return RegionPopupReply {
                redraw: true,
                opens_child: self.submenu_request(index, from_keyboard),
                ..RegionPopupReply::default()
            };
        }

        let picked = match &row.operation {
            Some(chosen) => PickedValue::Operation(chosen.clone()),
            None => PickedValue::Pressed,
        };

        RegionPopupReply::picked(row.key.clone(), picked, true)
    }

    fn start_search(&self, typed: &str) -> RegionPopupReply {
        let Some(menu) = &self.spec.searched_menu else { return RegionPopupReply::default() };

        RegionPopupReply::picked(searched_menu_control(menu), PickedValue::Text(typed.to_owned()), true)
    }

    pub fn respond(&mut self, event: &PopupEvent, now_seconds: f64) -> RegionPopupReply {
        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => self.move_pointer(*point, now_seconds),
            PopupEvent::Region(RegionEvent::PointerLeft) => {
                self.pointer = None;
                self.submenu_due_seconds = None;

                self.set_highlighted(None)
            }
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => match self.row_at(*point) {
                Some(index) => self.choose(index, false),
                None => RegionPopupReply::default(),
            },
            PopupEvent::Region(RegionEvent::PointerPressed { point, button: LogicalPointerButton::Middle, .. }) => {
                if self.is_inside(*point) {
                    self.panning_from_y = Some(point.y);
                    self.keeps_open_until_seconds = None;
                }

                RegionPopupReply::default()
            }
            PopupEvent::Region(RegionEvent::PointerPressed { .. }) => RegionPopupReply::default(),
            PopupEvent::Region(RegionEvent::PointerReleased {
                point, button: LogicalPointerButton::Middle, ..
            }) => self.stop_panning(*point, now_seconds),
            PopupEvent::Region(RegionEvent::Scrolled { delta_y_points, .. }) => self.roll_wheel(*delta_y_points),
            PopupEvent::Region(RegionEvent::KeyPressed { key, modifiers }) => self.press_key(key, *modifiers),
            PopupEvent::KeyReleased { key } => {
                let is_opening = self.spec.opening_key.as_deref().is_some_and(|opening| opening == key.to_lowercase());
                let held = now_seconds - self.spec.opened_seconds >= self.spec.tap_seconds;

                if let (true, true, Some(index)) = (is_opening, held, self.highlighted) {
                    return self.choose(index, true);
                }

                RegionPopupReply::default()
            }
            PopupEvent::FrameTick => {
                let faded = self.advance_onset(now_seconds);
                let mut reply = self.advance_timers(now_seconds);

                reply.redraw |= faded;

                reply
            }
            _ => RegionPopupReply::default(),
        }
    }

    fn move_pointer(&mut self, point: RegionPoint, now_seconds: f64) -> RegionPopupReply {
        if self.keynav_from.is_some_and(|from| manhattan_points(from, point) <= KEYNAV_LOCK_POINTS) {
            return RegionPopupReply::default();
        }

        self.keynav_from = None;
        self.pointer = Some(point);

        if let Some(from_y) = self.panning_from_y {
            self.panning_from_y = Some(point.y);

            let scrolled = self.places.scroll_by(from_y - point.y);

            return self.scrolled_reply(scrolled);
        }
        if self.keeps_open_until_seconds.is_some() && self.is_inside(point) {
            self.keeps_open_until_seconds = None;
        }

        let hovered = self.row_at(point).filter(|index| self.spec.rows.get(*index).is_some_and(MenuRow::is_choosable));
        let changed = hovered != self.highlighted;
        let mut reply = self.set_highlighted(hovered);

        reply.tooltip = hovered.and_then(|index| self.spec.rows.get(index)).and_then(|row| row.tooltip.clone());

        if changed {
            reply.closes_children = true;
            self.submenu_due_seconds = hovered
                .filter(|index| self.spec.rows.get(*index).is_some_and(MenuRow::opens_submenu))
                .map(|_| now_seconds + SUBMENU_OPEN_SECONDS);
        }

        reply
    }

    fn stop_panning(&mut self, point: RegionPoint, now_seconds: f64) -> RegionPopupReply {
        if self.panning_from_y.take().is_none() {
            return RegionPopupReply::default();
        }

        if !self.is_inside(point) {
            self.keeps_open_until_seconds = Some(now_seconds + KEEP_OPEN_SECONDS);
        }

        RegionPopupReply::default()
    }

    fn advance_onset(&mut self, now_seconds: f64) -> bool {
        let advanced = self.onset.advanced_to(now_seconds);
        let repaints = advanced.share() != self.onset.share();

        self.onset = advanced;

        if repaints {
            self.laid_out = None;
        }

        repaints
    }

    pub fn row_share(&self, index: usize) -> f32 {
        let is_early = self.highlighted == Some(index)
            || self.spec.rows.get(index).is_some_and(|row| self.spec.early_rows.contains(&row.key));

        if is_early { 1.0 } else { self.onset.share() }
    }

    fn advance_timers(&mut self, now_seconds: f64) -> RegionPopupReply {
        if self.keeps_open_until_seconds.is_some_and(|until| now_seconds >= until) {
            self.keeps_open_until_seconds = None;
        }
        if self.submenu_due_seconds.is_some_and(|due| now_seconds >= due) {
            self.submenu_due_seconds = None;

            if let Some(request) = self.highlighted.and_then(|index| self.submenu_request(index, false)) {
                return RegionPopupReply { redraw: true, opens_child: Some(request), ..RegionPopupReply::default() };
            }
        }

        self.auto_scroll(now_seconds)
    }

    fn auto_scroll(&mut self, now_seconds: f64) -> RegionPopupReply {
        if self.panning_from_y.is_some() || self.keeps_open_until_seconds.is_some() {
            return RegionPopupReply::default();
        }
        let Some(edge) =
            self.pointer.filter(|point| self.is_inside(*point)).and_then(|point| self.places.scroll_edge_at(point.y))
        else {
            return RegionPopupReply::default();
        };
        if now_seconds - self.scrolled_seconds < SCROLL_INTERVAL_SECONDS {
            return RegionPopupReply::default();
        }

        self.scrolled_seconds = now_seconds;

        let step = self.spec.row_height_points();
        let scrolled = match edge {
            ScrollEdge::Top => self.places.scroll_by(-step),
            ScrollEdge::Bottom => self.places.scroll_by(step),
        };

        self.scrolled_reply(scrolled)
    }

    fn scrolled_reply(&mut self, scrolled: bool) -> RegionPopupReply {
        if !scrolled {
            return RegionPopupReply::default();
        }

        self.laid_out = None;

        let under_pointer = self
            .pointer
            .and_then(|point| self.row_at(point))
            .filter(|index| self.spec.rows.get(*index).is_some_and(MenuRow::is_choosable));
        let mut reply = self.set_highlighted(under_pointer);

        reply.redraw = true;

        reply
    }

    fn stepped_highlight(&self, from: Option<usize>, forward: bool) -> Option<usize> {
        let choosable: Vec<usize> =
            self.spec.rows.iter().enumerate().filter(|(_, row)| row.is_choosable()).map(|(index, _)| index).collect();

        match (from, forward) {
            (None, true) => choosable.first().copied(),
            (None, false) => choosable.last().copied(),
            (Some(current), true) => {
                choosable.iter().copied().find(|index| *index > current).or(choosable.first().copied())
            }
            (Some(current), false) => {
                choosable.iter().rev().copied().find(|index| *index < current).or(choosable.last().copied())
            }
        }
    }

    fn roll_wheel(&mut self, delta_y_points: f32) -> RegionPopupReply {
        if self.wheel_travel * delta_y_points < 0.0 {
            self.wheel_travel = 0.0;
        }

        self.wheel_travel += delta_y_points;

        let step_points = if self.spec.precise_wheel { self.spec.row_height_points() } else { WHEEL_ROW_STEP_POINTS };
        if self.wheel_travel.abs() < step_points || self.spec.rows.is_empty() {
            return RegionPopupReply::default();
        }

        let downwards = self.wheel_travel < 0.0;

        self.wheel_travel = 0.0;

        if self.places.is_clipped() {
            let step = self.spec.row_height_points();
            let scrolled = self.places.scroll_by(if downwards { step } else { -step });

            return self.scrolled_reply(scrolled);
        }

        let landed = self.stepped_highlight(self.highlighted, downwards);

        self.set_highlighted(landed)
    }

    fn step_highlight_by_key(&mut self, forward: bool) -> RegionPopupReply {
        let next = self.stepped_highlight(self.highlighted, forward);
        let changed = next != self.highlighted;
        let mut reply = self.set_highlighted(next);

        self.keynav_from = self.pointer;
        self.submenu_due_seconds = None;
        reply.closes_children = changed;

        if let Some(index) = next
            && self.places.scroll_row_into_view(index, self.spec.row_height_points())
        {
            self.laid_out = None;
            reply.redraw = true;
        }

        reply
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers) -> RegionPopupReply {
        let plain = !modifiers.command && !modifiers.control;

        match key {
            UP_KEY | DOWN_KEY => self.step_highlight_by_key(key == DOWN_KEY),
            RIGHT_KEY if self.opens_submenu_at(self.highlighted) => self.open_highlighted_submenu(),
            LEFT_KEY => RegionPopupReply::closing(),
            RETURN_KEY => match self.highlighted {
                Some(index) => self.choose(index, true),
                None => RegionPopupReply::closing(),
            },
            SPACE_KEY if plain && self.spec.search_start == Some(MenuSearchStart::Space) => self.start_search(""),
            _ => self.press_letter(key, modifiers),
        }
    }

    fn opens_submenu_at(&self, index: Option<usize>) -> bool {
        index.and_then(|index| self.spec.rows.get(index)).is_some_and(MenuRow::opens_submenu)
    }

    fn open_highlighted_submenu(&mut self) -> RegionPopupReply {
        self.submenu_due_seconds = None;
        self.keynav_from = self.pointer;

        match self.highlighted {
            Some(index) => self.choose(index, true),
            None => RegionPopupReply::default(),
        }
    }

    fn pick_numbered_row(&mut self, digit: u32, modifiers: KeyModifiers) -> RegionPopupReply {
        let typed = digit as usize;
        let wanted =
            if typed == 0 { ALT_ROW_OFFSET } else { typed } + if modifiers.option { ALT_ROW_OFFSET } else { 0 };
        let found =
            self.spec.rows.iter().enumerate().filter(|(_, row)| !row.heading).nth(wanted - 1).map(|(index, _)| index);
        let Some(index) = found else {
            return RegionPopupReply::default();
        };

        self.choose(index, true)
    }

    fn press_letter(&mut self, key: &str, modifiers: KeyModifiers) -> RegionPopupReply {
        let chorded =
            self.spec.rows.iter().position(|row| row.chord.as_ref().is_some_and(|chord| chord.matches(key, modifiers)));
        if let Some(index) = chorded {
            return self.choose(index, true);
        }

        let mut letters = key.chars();
        let letter = match (letters.next(), letters.next()) {
            (Some(letter), None) => Some(letter.to_ascii_lowercase()),
            _ => None,
        };
        let Some(letter) = letter.filter(|_| !modifiers.command && !modifiers.control) else {
            return RegionPopupReply::default();
        };

        if let Some(digit) = letter.to_digit(10) {
            return self.pick_numbered_row(digit, modifiers);
        }

        let accelerated = (0..self.spec.rows.len()).find(|index| self.accelerator_letter(*index) == Some(letter));
        if let Some(index) = accelerated {
            return self.choose(index, true);
        }

        let types_to_search = self.spec.search_start == Some(MenuSearchStart::Letters);
        if types_to_search && letter.is_ascii_alphabetic() && !modifiers.option {
            return self.start_search(&letter.to_string());
        }

        RegionPopupReply::default()
    }

    fn accelerator_offset(&self, index: usize) -> Option<usize> {
        usize::try_from((*self.accelerators.get(index)?)?).ok()
    }

    fn accelerator_letter(&self, index: usize) -> Option<char> {
        let row = self.spec.rows.get(index).filter(|row| row.enabled && !row.heading)?;

        row.label.chars().nth(self.accelerator_offset(index)?).map(|letter| letter.to_ascii_lowercase())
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

        painter.rounded_panel(
            PointRect::new(0.0, 0.0, width, height),
            menu_back_radius(),
            self.panel_corners,
            menu_back_inner(),
            menu_back_outline(),
        );

        if let Some(title) = &self.spec.title {
            let rect = PointRect::new(
                LIST_PADDING_POINTS,
                LIST_PADDING_POINTS,
                width - 2.0 * LIST_PADDING_POINTS,
                ROW_HEIGHT_POINTS,
            );

            painter.text_in(rect, rect.x + ROW_PADDING_SHARE * ROW_HEIGHT_POINTS, title, menu_text_dimmed());
        }

        self.paint_rows(&mut painter);
        self.paint_scroll_arrows(&mut painter, width);

        painter.finish()
    }

    fn paint_rows(&self, painter: &mut PopupPainter) {
        for (index, row) in self.spec.rows.iter().enumerate() {
            let Some(rect) = self.row_rect(index) else { continue };

            if row.starts_group && !self.starts_column(index) && !(self.spec.column_per_heading && row.heading) {
                let line_y = rect.y - SEPARATOR_HEIGHT_POINTS * 0.5;

                painter.line(
                    RegionPoint { x: rect.x, y: line_y },
                    RegionPoint { x: rect.max_x(), y: line_y },
                    1.0,
                    menu_separator(),
                );
            }

            if row.heading {
                painter.text_in(rect, rect.x + ROW_PADDING_SHARE * rect.height, &row.label, menu_text_dimmed());
            } else {
                paint_row(
                    painter,
                    row,
                    rect,
                    RowLook {
                        highlighted: self.highlighted == Some(index),
                        has_icon: self.has_icon_column,
                        has_submenu_padding: self.has_submenu_rows,
                        accelerator_offset: self.accelerator_offset(index),
                        icon_scale: self.spec.rows_scale_y.unwrap_or(1.0),
                        shown_share: self.row_share(index),
                    },
                );
            }
        }
    }

    fn paint_scroll_arrows(&self, painter: &mut PopupPainter, width_points: f32) {
        if !self.places.is_clipped() {
            return;
        }

        let centre_x = width_points * 0.5;
        let (_, height_points) = self.size_points();

        if self.places.clips_top() {
            let at = RegionPoint { x: centre_x, y: CLIP_ARROW_FROM_TOP_POINTS };

            painter.icon_triangle(at, true, menu_text());
        }

        if self.places.clips_bottom() {
            let at = RegionPoint { x: centre_x, y: height_points - CLIP_ARROW_FROM_BOTTOM_POINTS };

            painter.icon_triangle(at, false, menu_text());
        }
    }
}

fn manhattan_points(from: RegionPoint, to: RegionPoint) -> f32 {
    (to.x - from.x).abs() + (to.y - from.y).abs()
}

pub fn drawn_row_text(row: &MenuRow) -> String {
    match &row.shortcut {
        Some(shortcut) => format!("{}{SHORTCUT_SEPARATOR}{shortcut}", shown_label(row)),
        None => shown_label(row),
    }
}

pub fn row_text_width_points(row: &MenuRow, atlas: &mut TextMeasure) -> f32 {
    atlas.measure_width_points(&drawn_row_text(row), widget_text_points())
}

struct RowLook {
    highlighted: bool,
    has_icon: bool,
    has_submenu_padding: bool,
    accelerator_offset: Option<usize>,
    icon_scale: f32,
    shown_share: f32,
}

fn paint_row(painter: &mut PopupPainter, row: &MenuRow, rect: PointRect, look: RowLook) {
    let lit = look.highlighted && row.enabled;
    let alpha = look.shown_share * if row.enabled { 1.0 } else { DISABLED_ALPHA };
    let text = with_alpha(if lit { menu_text_selected() } else { menu_text() }, alpha);
    let padding = ROW_PADDING_SHARE * rect.height;

    if lit {
        let inset = ITEM_BACK_INSET_SHARE * widget_unit_points();
        let back = PointRect::new(rect.x + inset, rect.y, (rect.width - 2.0 * inset).max(0.0), rect.height);

        painter.round_box(back, menu_item_radius(), menu_item_selected(), menu_item_selected());
    }

    let icon = match (row.checked, row.one_of_many, &row.icon) {
        (Some(true), true, _) => Some(CHOSEN_ICON),
        (Some(false), true, _) => Some(UNCHOSEN_ICON),
        (Some(true), false, _) => Some(CHECKED_ICON),
        (Some(false), false, _) => Some(UNCHECKED_ICON),
        (None, _, Some(icon)) => Some(icon.as_str()),
        (None, _, None) => None,
    };

    if let Some(icon) = icon.filter(|_| look.has_icon) {
        let icon_side = ICON_POINTS * look.icon_scale;
        let icon_tint = with_alpha(PREVIEW_TINT, alpha);
        let slot = PointRect::new(rect.x + ICON_LEFT_SHARE * widget_unit_points(), rect.y, icon_side, rect.height);

        painter.icon_centred_in(slot, icon, icon_side, icon_tint);
    }

    let label_x = rect.x + padding + if look.has_icon { rect.height } else { 0.0 };
    let submenu_room = if look.has_submenu_padding { SUBMENU_PADDING_POINTS } else { 0.0 };
    let right_x = rect.max_x() - padding - submenu_room;
    let trailing_left = if row.submenu.is_empty() {
        match &row.shortcut {
            Some(shortcut) => painter.text_right_in(rect, right_x, shortcut, with_alpha(menu_text_dimmed(), alpha)),
            None => right_x,
        }
    } else {
        let width = ICON_POINTS - SUBMENU_ARROW_TRIM_POINTS;
        let inset = ITEM_BACK_INSET_SHARE * widget_unit_points();
        let right = rect.max_x() - inset;
        let centre = RegionPoint { x: right - 0.5 * width, y: rect.y + 0.5 * rect.height };

        painter.right_pointing_triangle(
            centre,
            SUBMENU_ARROW_SHARE * width,
            SUBMENU_ARROW_SHARE * ICON_POINTS,
            with_alpha(text, SUBMENU_ARROW_ALPHA),
        );

        right - width
    };
    let trailing_gap = if trailing_left < right_x { SHORTCUT_GAP_POINTS * 0.5 } else { 0.0 };
    let label_room = PointRect::new(rect.x, rect.y, (trailing_left - trailing_gap - rect.x).max(0.0), rect.height);
    let label = shown_label(row);

    painter.text_in(label_room, label_x, &label, text);
    paint_accelerator(painter, row, rect, label_x, look.accelerator_offset, text);

    let kind = if row.submenu.is_empty() { WidgetKind::Button } else { WidgetKind::Menu };

    painter.hit(rect, &row.key, kind, &row.label, row.enabled);
}

fn paint_accelerator(
    painter: &mut PopupPainter,
    row: &MenuRow,
    rect: PointRect,
    label_x: f32,
    offset: Option<usize>,
    colour: Rgba,
) {
    let Some(offset) = offset else { return };
    let Some((start, letter)) = row.label.char_indices().nth(offset) else { return };

    let before = painter.measure(&row.label[..start], widget_text_points());
    let width = painter.measure(&letter.to_string(), widget_text_points());
    let underline_y = painter.baseline_in(rect, widget_text_points()) + UNDERLINE_DROP_POINTS;

    painter.line(
        RegionPoint { x: label_x + before, y: underline_y },
        RegionPoint { x: label_x + before + width, y: underline_y },
        1.0,
        colour,
    );
}
