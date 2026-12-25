use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{TextEditing, WidgetKind};
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, begin_text_editing, insert_typed_text};
use crate::popup::form_text_entry::paint_edited_field;
use crate::popup::menu_list_region::WHEEL_ROW_STEP_POINTS;
use crate::popup::menu_list_spec::{MenuRow, ROW_HEIGHT_POINTS};
use crate::popup::menu_search_spec::MenuSearchSpec;
use crate::popup::popup_colours::{
    DISABLED_ALPHA, PREVIEW_TINT, menu_back_inner, menu_back_outline, menu_back_radius, menu_item_radius,
    menu_item_selected, menu_text, menu_text_dimmed, menu_text_selected, with_alpha,
};
use crate::popup::popup_event::{DOWN_KEY, PopupEvent, RETURN_KEY, UP_KEY};
use crate::popup::popup_painter::{ICON_POINTS, LaidOutPopup, PopupPainter};
use crate::popup::popup_reply::{PickedValue, RegionPopupReply};
use crate::popup::text_search::TextSearch;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SHOWN_ROWS: usize = 10;
const WIDTH_POINTS: f32 = 480.0;
const MARGIN_POINTS: f32 = 6.0;
const ARROW_ROOM_POINTS: f32 = 12.0;
const ROW_INSET_POINTS: f32 = 6.0;
const FIELD_CONTROL: &str = "menu_search.typed";

pub struct MenuSearchRegion {
    spec: MenuSearchSpec,
    search: TextSearch,
    editing: TextEditing,
    found: Vec<usize>,
    first: usize,
    lit: Option<usize>,
    pointer: Option<RegionPoint>,
    wheel_travel: f32,
    laid_out: Option<LaidOutPopup>,
}

impl MenuSearchRegion {
    pub fn new(spec: MenuSearchSpec) -> Self {
        let search = TextSearch::of(spec.rows.iter().map(|row| row.label.as_str()), &spec.recent);
        let mut editing = begin_text_editing(spec.typed.clone());

        editing.selection_start_chars = None;

        let mut region = Self {
            spec,
            search,
            editing,
            found: Vec::new(),
            first: 0,
            lit: None,
            pointer: None,
            wheel_travel: 0.0,
            laid_out: None,
        };

        region.find_typed();

        region
    }

    pub fn size_points(&self) -> (f32, f32) {
        let list = SHOWN_ROWS as f32 * ROW_HEIGHT_POINTS + 2.0 * ARROW_ROOM_POINTS;

        (WIDTH_POINTS + 2.0 * MARGIN_POINTS, MARGIN_POINTS + ROW_HEIGHT_POINTS + list)
    }

    pub fn field_centre(&self) -> RegionPoint {
        self.field_rect().centre()
    }

    pub fn found_rows(&self) -> impl Iterator<Item = &MenuRow> {
        self.found.iter().filter_map(|index| self.spec.rows.get(*index))
    }

    pub fn lit_row(&self) -> Option<&MenuRow> {
        self.lit.and_then(|place| self.found.get(place)).and_then(|index| self.spec.rows.get(*index))
    }

    fn field_rect(&self) -> PointRect {
        PointRect::new(MARGIN_POINTS, MARGIN_POINTS, WIDTH_POINTS, ROW_HEIGHT_POINTS)
    }

    fn row_rect(&self, shown: usize) -> PointRect {
        let top = self.field_rect().max_y() + ARROW_ROOM_POINTS;

        PointRect::new(MARGIN_POINTS, top + shown as f32 * ROW_HEIGHT_POINTS, WIDTH_POINTS, ROW_HEIGHT_POINTS)
    }

    fn place_at(&self, point: RegionPoint) -> Option<usize> {
        (0..SHOWN_ROWS)
            .find(|shown| self.row_rect(*shown).contains(point))
            .map(|shown| self.first + shown)
            .filter(|place| *place < self.found.len())
    }

    fn find_typed(&mut self) {
        self.found = self.search.matches(&self.editing.text);
        self.first = 0;
        self.lit = self
            .found
            .iter()
            .take(SHOWN_ROWS)
            .position(|index| self.spec.rows.get(*index).is_some_and(|row| row.label == self.editing.text))
            .or_else(|| self.pointer.and_then(|point| self.place_at(point)))
            .or_else(|| (!self.found.is_empty()).then_some(0));
        self.laid_out = None;
    }

    fn step_lit(&mut self, downwards: bool) -> RegionPopupReply {
        if self.found.is_empty() {
            return RegionPopupReply::default();
        }

        let last = self.found.len() - 1;
        let place = match (self.lit, downwards) {
            (None, _) => 0,
            (Some(place), true) => (place + 1).min(last),
            (Some(place), false) => place.saturating_sub(1),
        };

        self.lit = Some(place);
        self.first = self.first.min(place).max((place + 1).saturating_sub(SHOWN_ROWS));
        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    fn roll_wheel(&mut self, delta_y_points: f32) -> RegionPopupReply {
        if self.wheel_travel * delta_y_points < 0.0 {
            self.wheel_travel = 0.0;
        }

        self.wheel_travel += delta_y_points;

        if self.wheel_travel.abs() < WHEEL_ROW_STEP_POINTS {
            return RegionPopupReply::default();
        }

        let downwards = self.wheel_travel < 0.0;

        self.wheel_travel = 0.0;

        self.step_lit(downwards)
    }

    fn choose(&self, place: Option<usize>) -> RegionPopupReply {
        let chosen = place.and_then(|place| self.found.get(place)).and_then(|index| self.spec.rows.get(*index));
        let Some(row) = chosen.filter(|row| row.enabled) else { return RegionPopupReply::default() };
        let Some(operation) = &row.operation else { return RegionPopupReply::default() };

        RegionPopupReply::picked(row.key.clone(), PickedValue::Operation(operation.clone()), true)
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers) -> RegionPopupReply {
        match key {
            UP_KEY | DOWN_KEY => return self.step_lit(key == DOWN_KEY),
            RETURN_KEY => return self.choose(self.lit),
            _ => {}
        }

        let before = self.editing.text.clone();

        match apply_text_key(&mut self.editing, key, modifiers) {
            TextKeyOutcome::Edited => {}
            TextKeyOutcome::Committed => return self.choose(self.lit),
            TextKeyOutcome::Cancelled => return RegionPopupReply::closing(),
            TextKeyOutcome::Ignored => return RegionPopupReply::default(),
        }

        if self.editing.text != before {
            self.find_typed();
        }

        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    pub fn respond(&mut self, event: &PopupEvent) -> RegionPopupReply {
        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => {
                self.pointer = Some(*point);

                let under = self.place_at(*point);

                if under.is_none() || under == self.lit {
                    return RegionPopupReply::default();
                }

                self.lit = under;
                self.laid_out = None;

                RegionPopupReply::redrawn(true)
            }
            PopupEvent::Region(RegionEvent::PointerLeft) => {
                self.pointer = None;

                RegionPopupReply::default()
            }
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => self.choose(self.place_at(*point)),
            PopupEvent::Region(RegionEvent::Scrolled { delta_y_points, .. }) => self.roll_wheel(*delta_y_points),
            PopupEvent::Region(RegionEvent::KeyPressed { key, modifiers }) => self.press_key(key, *modifiers),
            PopupEvent::Region(RegionEvent::TextTyped { text }) => {
                insert_typed_text(&mut self.editing, text);
                self.find_typed();

                RegionPopupReply::redrawn(true)
            }
            _ => RegionPopupReply::default(),
        }
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            self.laid_out = Some(self.lay_out(atlas));
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    fn lay_out(&self, atlas: &mut TextMeasure) -> LaidOutPopup {
        let (width, height) = self.size_points();
        let mut painter = PopupPainter::new(atlas);

        painter.panel(
            PointRect::new(0.0, 0.0, width, height),
            menu_back_radius(),
            menu_back_inner(),
            menu_back_outline(),
        );
        paint_edited_field(&mut painter, self.field_rect(), &self.editing);
        painter.hit(self.field_rect(), FIELD_CONTROL, WidgetKind::Button, &self.editing.text, true);

        for shown in 0..SHOWN_ROWS {
            let place = self.first + shown;
            let Some(row) = self.found.get(place).and_then(|index| self.spec.rows.get(*index)) else { break };

            paint_found_row(&mut painter, row, self.row_rect(shown), self.lit == Some(place));
        }

        self.paint_more_arrows(&mut painter, width, height);

        painter.finish()
    }

    fn paint_more_arrows(&self, painter: &mut PopupPainter, width: f32, height: f32) {
        let centre = 0.5 * width;
        let half_room = 0.5 * ARROW_ROOM_POINTS;

        if self.first > 0 {
            let at = RegionPoint { x: centre, y: self.field_rect().max_y() + half_room };

            painter.icon_triangle(at, true, menu_text());
        }

        if self.first + SHOWN_ROWS < self.found.len() {
            painter.icon_triangle(RegionPoint { x: centre, y: height - half_room }, false, menu_text());
        }
    }
}

fn paint_found_row(painter: &mut PopupPainter, row: &MenuRow, rect: PointRect, lit: bool) {
    let alpha = if row.enabled { 1.0 } else { DISABLED_ALPHA };
    let text = with_alpha(if lit && row.enabled { menu_text_selected() } else { menu_text() }, alpha);

    if lit {
        let back = with_alpha(menu_item_selected(), alpha);

        painter.round_box(rect, menu_item_radius(), back, back);
    }

    let icon_slot = PointRect::new(rect.x + ROW_INSET_POINTS, rect.y, ICON_POINTS, rect.height);

    if let Some(icon) = &row.icon {
        painter.icon_centred_in(icon_slot, icon, ICON_POINTS, with_alpha(PREVIEW_TINT, alpha));
    }

    let right = rect.max_x() - ROW_INSET_POINTS;
    let label_right = match &row.shortcut {
        Some(shortcut) => painter.text_right_in(rect, right, shortcut, with_alpha(menu_text_dimmed(), alpha)),
        None => right,
    };
    let label_room = PointRect::new(rect.x, rect.y, (label_right - ROW_INSET_POINTS - rect.x).max(0.0), rect.height);

    painter.text_in(label_room, icon_slot.max_x() + ROW_INSET_POINTS, &row.label, text);
    painter.hit(rect, &row.key, WidgetKind::Button, &row.label, row.enabled);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::menu_choice::ChoiceMenuOperation;
    use crate::hit_path::pressed_operation::PressedOperation;

    fn row(label: &str, enabled: bool) -> MenuRow {
        MenuRow {
            key: label.to_owned(),
            label: label.to_owned(),
            enabled,
            operation: Some(ChoiceMenuOperation::Session(PressedOperation::Menu { menu: label.to_owned() })),
            ..MenuRow::default()
        }
    }

    fn region(rows: Vec<MenuRow>) -> MenuSearchRegion {
        MenuSearchRegion::new(MenuSearchSpec { rows, ..MenuSearchSpec::default() })
    }

    fn key(name: &str) -> PopupEvent {
        PopupEvent::Region(RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() })
    }

    #[test]
    fn typing_keeps_only_what_matches_and_return_runs_the_first() {
        let mut search = region(vec![row("Edit \u{25b8} Undo", true), row("File \u{25b8} Save", true)]);

        search.respond(&PopupEvent::Region(RegionEvent::TextTyped { text: "sav".to_owned() }));

        assert_eq!(search.found_rows().count(), 1);

        let chosen = search.respond(&key(RETURN_KEY));

        assert!(chosen.closes);
        assert_eq!(chosen.picks.len(), 1);
        assert_eq!(chosen.picks[0].control_id, "File \u{25b8} Save");
    }

    #[test]
    fn a_disabled_entry_is_shown_and_does_nothing() {
        let mut search = region(vec![row("Edit \u{25b8} Redo", false)]);

        assert_eq!(search.respond(&key(RETURN_KEY)), RegionPopupReply::default());
    }

    #[test]
    fn stepping_past_the_last_shown_row_scrolls_the_list() {
        let mut search = region((0..30).map(|index| row(&format!("Row {index:02}"), true)).collect());

        for _ in 0..SHOWN_ROWS {
            search.respond(&key(DOWN_KEY));
        }

        assert_eq!(search.lit, Some(SHOWN_ROWS));
        assert_eq!(search.first, 1);
    }
}
