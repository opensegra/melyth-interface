use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::interface_widgets::shown_number::format_number_for_editing;
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, begin_text_editing, insert_typed_text};

use crate::popup::colour_picker_spec::{ColourPickerSpec, PickerMode};
use crate::popup::form_readings::{adopt_readings, paint_reading};
use crate::popup::form_rows::{
    FormButton, FormOption, FormRow, FormSpec, PlacedRow, RowPlacement, place_rows, shown_number,
};
use crate::popup::form_text_entry::{FieldEditing, paint_edited_field, paint_resting_field};
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_block_metrics::popup_block_metrics;
use crate::popup::popup_colours::{
    BUTTON_INNER_HOVER, DISABLED_ALPHA, FIELD_INNER_HOVER, button_default_inner, button_inner, button_outline,
    check_mark, field_inner, menu_back_inner, menu_back_outline, menu_back_radius, menu_item_selected, menu_text,
    menu_text_dimmed, menu_text_selected, with_alpha,
};
use crate::popup::popup_event::{PopupEvent, RETURN_KEY};
use crate::popup::popup_geometry::PopupPlacement;
use crate::popup::popup_painter::{LaidOutPopup, PopupPainter};
use crate::popup::popup_reply::{ChildPopupRequest, PickedValue, PopupPick, RegionPopupReply};
use crate::popup::popup_spec::PopupContent;
use melyth_foundation::interface_draw_list::rgba::Rgba;

pub const FORM_DEFAULT_WIDTH_POINTS: f32 = 260.0;
pub const NUMBER_ARROW_POINTS: f32 = 14.0;
pub const NUMBER_DRAG_POINTS_PER_STEP: f32 = 4.0;
const WIDGET_RADIUS_POINTS: f32 = 4.0;
const CHECK_BOX_POINTS: f32 = 14.0;
const CHECK_GAP_POINTS: f32 = 6.0;
const TEXT_INSET_POINTS: f32 = 6.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct NumberDrag {
    row: usize,
    start_x: f32,
    start_number: f64,
    moved: bool,
}

#[derive(Clone)]
pub struct FormRegion {
    spec: FormSpec,
    placed: Vec<PlacedRow>,
    width_points: f32,
    height_points: f32,
    hovered: Option<(usize, usize)>,
    dragging: Option<NumberDrag>,
    editing: Option<FieldEditing>,
    laid_out: Option<LaidOutPopup>,
}

fn label_with_arrival(label: &str, arrives: Option<&String>) -> String {
    match arrives {
        Some(arrives) => format!("{label} \u{2014} {arrives}"),
        None => label.to_owned(),
    }
}

impl FormRegion {
    pub fn new(spec: FormSpec, atlas: &mut TextMeasure) -> Self {
        let width_points = spec.width_points.unwrap_or(FORM_DEFAULT_WIDTH_POINTS);
        let RowPlacement { placed, height_points } = place_rows(&spec, width_points, atlas);

        let editing = spec.rows.iter().enumerate().find_map(|(row, shown)| match shown {
            FormRow::TextField { text, focused: true, enabled: true, .. } => {
                Some(FieldEditing { row, editing: begin_text_editing(text.clone()) })
            }
            _ => None,
        });

        Self { spec, placed, width_points, height_points, hovered: None, dragging: None, editing, laid_out: None }
    }

    pub fn is_editing_text(&self) -> bool {
        self.editing.is_some()
    }

    pub fn edited_text(&self) -> Option<&str> {
        self.editing.as_ref().map(|field| field.editing.text.as_str())
    }

    fn begin_editing(&mut self, row: usize) -> RegionPopupReply {
        let text = match self.spec.rows.get(row) {
            Some(FormRow::TextField { text, enabled: true, .. }) => text.clone(),
            Some(FormRow::Number { number, enabled: true, .. }) => format_number_for_editing(*number),
            _ => return RegionPopupReply::default(),
        };

        self.editing = Some(FieldEditing { row, editing: begin_text_editing(text) });

        self.forget_layout()
    }

    fn commit_editing(&mut self) -> RegionPopupReply {
        let Some(FieldEditing { row, editing }) = self.editing.take() else { return RegionPopupReply::default() };

        self.laid_out = None;

        match self.spec.rows.get_mut(row) {
            Some(FormRow::TextField { key, text, .. }) => {
                *text = editing.text.clone();

                RegionPopupReply::picked(key.clone(), PickedValue::Text(editing.text), false)
            }
            Some(FormRow::Number { .. }) => match editing.text.trim().parse::<f64>() {
                Ok(typed) if typed.is_finite() => {
                    let mut reply = self.step_number(row, typed);

                    reply.redraw = true;

                    reply
                }
                _ => RegionPopupReply::redrawn(true),
            },
            _ => RegionPopupReply::redrawn(true),
        }
    }

    fn type_into_field(&mut self, event: &PopupEvent) -> Option<RegionPopupReply> {
        let field = self.editing.as_mut()?;

        match event {
            PopupEvent::Region(RegionEvent::KeyPressed { key, modifiers }) => {
                match apply_text_key(&mut field.editing, key, *modifiers) {
                    TextKeyOutcome::Committed => {
                        let submitted = match self.spec.rows.get(field.row) {
                            Some(FormRow::TextField { submits: Some(button), .. }) => Some(button.clone()),
                            _ => None,
                        };
                        let mut committed = self.commit_editing();

                        if let Some(pressed) = submitted.and_then(|button| self.press_button(&button)) {
                            committed.closes |= pressed.closes;
                            committed.picks.extend(pressed.picks);
                        }

                        Some(committed)
                    }
                    TextKeyOutcome::Cancelled => {
                        self.editing = None;

                        Some(self.forget_layout())
                    }
                    TextKeyOutcome::Edited => Some(self.forget_layout()),
                    TextKeyOutcome::Ignored => Some(RegionPopupReply::default()),
                }
            }
            PopupEvent::Region(RegionEvent::TextTyped { text }) => {
                insert_typed_text(&mut field.editing, text);

                Some(self.forget_layout())
            }
            _ => None,
        }
    }

    pub fn size_points(&self) -> (f32, f32) {
        (self.width_points, self.height_points)
    }

    pub fn rows(&self) -> &[FormRow] {
        &self.spec.rows
    }

    pub fn placed_rows(&self) -> &[PlacedRow] {
        &self.placed
    }

    fn part_at(&self, point: RegionPoint) -> Option<(usize, usize)> {
        self.placed
            .iter()
            .enumerate()
            .find_map(|(row, placed)| placed.parts.iter().position(|part| part.contains(point)).map(|part| (row, part)))
    }

    fn forget_layout(&mut self) -> RegionPopupReply {
        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    fn button_enabled(&self, button: &FormButton) -> bool {
        let blocked = button.disabled_while.as_ref().is_some_and(|condition| {
            self.spec.rows.iter().any(|row| match row {
                FormRow::Choice { key, current, .. } => {
                    key == &condition.control_id && current == &condition.identifier
                }
                _ => false,
            })
        });

        button.enabled && !blocked
    }

    pub fn refresh_readings(&mut self, fresh: &[FormRow]) -> bool {
        let changed = adopt_readings(&mut self.spec.rows, fresh);

        if changed {
            self.laid_out = None;
        }

        changed
    }

    pub fn adopt_pick(&mut self, control_id: &str, picked: &PickedValue) -> bool {
        if let PickedValue::Colour(chosen) = picked {
            let Some(FormRow::Colour { colour, .. }) =
                self.spec.rows.iter_mut().find(|row| row.key() == Some(control_id))
            else {
                return false;
            };

            *colour = *chosen;
            self.laid_out = None;

            return true;
        }

        let PickedValue::Choice(chosen) = picked else { return false };
        let Some(FormRow::Choice { current, .. }) = self.spec.rows.iter_mut().find(|row| row.key() == Some(control_id))
        else {
            return false;
        };

        *current = chosen.clone();
        self.laid_out = None;

        true
    }

    pub fn respond(&mut self, event: &PopupEvent) -> RegionPopupReply {
        if let Some(typed) = self.type_into_field(event) {
            return typed;
        }

        if let PopupEvent::Region(RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, point, .. }) =
            event
            && let Some(edited_row) = self.editing.as_ref().map(|field| field.row)
        {
            if self.part_at(*point).is_some_and(|(row, _)| row == edited_row) {
                return RegionPopupReply::default();
            }

            let mut committed = self.commit_editing();
            let pressed = self.respond(event);

            committed.redraw |= pressed.redraw;
            committed.closes |= pressed.closes;
            committed.picks.extend(pressed.picks);
            committed.opens_child = committed.opens_child.or(pressed.opens_child);

            return committed;
        }

        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => self.move_to(*point),
            PopupEvent::Region(RegionEvent::PointerLeft) => {
                self.hovered = None;

                self.forget_layout()
            }
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => self.press_at(*point),
            PopupEvent::Region(RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. }) => {
                self.release()
            }
            PopupEvent::Region(RegionEvent::KeyPressed { key, .. }) if key == RETURN_KEY => self.press_default(),
            _ => RegionPopupReply::default(),
        }
    }

    fn move_to(&mut self, point: RegionPoint) -> RegionPopupReply {
        if let Some(drag) = self.dragging {
            return self.drag_number(drag, point);
        }

        let hovered = self.part_at(point);
        if hovered == self.hovered {
            return RegionPopupReply::default();
        }

        self.hovered = hovered;

        self.forget_layout()
    }

    fn drag_number(&mut self, mut drag: NumberDrag, point: RegionPoint) -> RegionPopupReply {
        let steps = ((point.x - drag.start_x) / NUMBER_DRAG_POINTS_PER_STEP).trunc();
        if steps == 0.0 && !drag.moved {
            return RegionPopupReply::default();
        }

        drag.moved = true;
        self.dragging = Some(drag);

        let Some(FormRow::Number { step, .. }) = self.spec.rows.get(drag.row) else {
            return RegionPopupReply::default();
        };

        let wanted = drag.start_number + f64::from(steps) * *step;

        self.set_number(drag.row, wanted)
    }

    fn set_number(&mut self, row: usize, wanted: f64) -> RegionPopupReply {
        let Some(FormRow::Number { key, number, minimum, maximum, integer, .. }) = self.spec.rows.get_mut(row) else {
            return RegionPopupReply::default();
        };

        let rounded = if *integer { wanted.round() } else { wanted };
        let clamped = rounded.max(minimum.unwrap_or(f64::MIN)).min(maximum.unwrap_or(f64::MAX));
        if clamped == *number {
            return RegionPopupReply::default();
        }

        *number = clamped;

        let pick = RegionPopupReply::picked(key.clone(), PickedValue::Number(clamped), false);

        self.laid_out = None;

        pick
    }

    fn step_number(&mut self, row: usize, wanted: f64) -> RegionPopupReply {
        let mut reply = self.set_number(row, wanted);

        if let Some(first) = reply.picks.first().map(|pick| pick.control_id.clone()) {
            reply.picks.push(PopupPick { control_id: first, picked: PickedValue::Released });
        }

        reply
    }

    fn press_at(&mut self, point: RegionPoint) -> RegionPopupReply {
        let Some((row_index, part_index)) = self.part_at(point) else { return RegionPopupReply::default() };
        let Some(part_rect) = self.placed.get(row_index).and_then(|placed| placed.parts.get(part_index)).copied()
        else {
            return RegionPopupReply::default();
        };
        let Some(row) = self.spec.rows.get(row_index).cloned() else { return RegionPopupReply::default() };

        match row {
            FormRow::Toggle { key, on, enabled: true, .. } => {
                if let Some(FormRow::Toggle { on: shown, .. }) = self.spec.rows.get_mut(row_index) {
                    *shown = !on;
                }

                self.laid_out = None;

                RegionPopupReply::picked(key, PickedValue::Flag(!on), false)
            }
            FormRow::Choice { key, options, current, segmented, enabled: true, .. } => {
                if segmented {
                    return self.choose_segment(row_index, &key, &options, part_index);
                }

                RegionPopupReply {
                    redraw: false,
                    opens_child: Some(ChildPopupRequest {
                        owner_control: key,
                        anchor: part_rect,
                        placement: PopupPlacement::BelowAnchor,
                        content: PopupContent::MenuList(choice_list(&options, &current)),
                    }),
                    ..RegionPopupReply::default()
                }
            }
            FormRow::Number { number, step, enabled: true, .. } => {
                if point.x < part_rect.x + NUMBER_ARROW_POINTS {
                    return self.step_number(row_index, number - step);
                }
                if point.x > part_rect.max_x() - NUMBER_ARROW_POINTS {
                    return self.step_number(row_index, number + step);
                }

                self.dragging =
                    Some(NumberDrag { row: row_index, start_x: point.x, start_number: number, moved: false });

                RegionPopupReply::default()
            }
            FormRow::TextField { enabled: true, .. } => self.begin_editing(row_index),
            FormRow::Colour { key, colour, has_alpha, enabled: true, .. } => RegionPopupReply {
                opens_child: Some(ChildPopupRequest {
                    owner_control: key.clone(),
                    anchor: part_rect,
                    placement: PopupPlacement::BelowAnchor,
                    content: PopupContent::ColourPicker(ColourPickerSpec {
                        control_id: key,
                        colour,
                        has_alpha,
                        mode: PickerMode::Hsv,
                    }),
                }),
                ..RegionPopupReply::default()
            },
            FormRow::Buttons { buttons } => match buttons.get(part_index) {
                Some(button) if button.enabled => {
                    RegionPopupReply::picked(button.key.clone(), PickedValue::Pressed, button.closes)
                }
                _ => RegionPopupReply::default(),
            },
            _ => RegionPopupReply::default(),
        }
    }

    fn choose_segment(
        &mut self,
        row_index: usize,
        key: &str,
        options: &[FormOption],
        part_index: usize,
    ) -> RegionPopupReply {
        let Some(option) = options.get(part_index).filter(|option| option.enabled) else {
            return RegionPopupReply::default();
        };

        let identifier = option.identifier.clone();

        if let Some(FormRow::Choice { current, .. }) = self.spec.rows.get_mut(row_index) {
            *current = identifier.clone();
        }

        self.laid_out = None;

        RegionPopupReply::picked(key.to_owned(), PickedValue::Choice(identifier), false)
    }

    fn release(&mut self) -> RegionPopupReply {
        let Some(drag) = self.dragging.take() else { return RegionPopupReply::default() };
        let Some(FormRow::Number { key, .. }) = self.spec.rows.get(drag.row) else {
            return RegionPopupReply::default();
        };

        if !drag.moved {
            return self.begin_editing(drag.row);
        }

        RegionPopupReply {
            redraw: true,
            picks: vec![PopupPick { control_id: key.clone(), picked: PickedValue::Released }],
            ..RegionPopupReply::default()
        }
    }

    pub fn take_pending_text(&mut self) -> RegionPopupReply {
        self.commit_editing()
    }

    fn press_button(&self, key: &str) -> Option<RegionPopupReply> {
        self.spec.rows.iter().find_map(|row| match row {
            FormRow::Buttons { buttons } => buttons
                .iter()
                .find(|button| button.key == key && self.button_enabled(button))
                .map(|button| RegionPopupReply::picked(button.key.clone(), PickedValue::Pressed, button.closes)),
            _ => None,
        })
    }

    fn press_default(&self) -> RegionPopupReply {
        let default_button = self.spec.rows.iter().find_map(|row| match row {
            FormRow::Buttons { buttons } => buttons.iter().find(|button| button.default && self.button_enabled(button)),
            _ => None,
        });

        match default_button {
            Some(button) => RegionPopupReply::picked(button.key.clone(), PickedValue::Pressed, button.closes),
            None => RegionPopupReply::default(),
        }
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            let laid_out = self.lay_out(atlas);

            self.laid_out = Some(laid_out);
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    fn lay_out(&self, atlas: &mut TextMeasure) -> LaidOutPopup {
        let mut painter = PopupPainter::new(atlas);
        let back = PointRect::new(0.0, 0.0, self.width_points, self.height_points);

        painter.panel(back, menu_back_radius(), menu_back_inner(), menu_back_outline());
        if let Some(title) = &self.spec.title {
            let metrics = popup_block_metrics();
            let margin = metrics.block_margin_points;
            let rect = PointRect::new(margin, margin, self.width_points, metrics.row_points);

            painter.text_in(rect, rect.x, title, menu_text());
        }

        for (index, (row, placed)) in self.spec.rows.iter().zip(&self.placed).enumerate() {
            let hovered_part = self.hovered.filter(|(row_index, _)| *row_index == index).map(|(_, part)| part);

            self.paint_row(&mut painter, row, placed, hovered_part);
        }

        painter.finish()
    }

    fn paint_row(&self, painter: &mut PopupPainter, row: &FormRow, placed: &PlacedRow, hovered_part: Option<usize>) {
        let line = placed.line;

        match row {
            FormRow::Heading { text } => {
                painter.text_in(line, line.x, text, menu_text_dimmed());
            }
            FormRow::Text { secondary, .. } => {
                let colour = if *secondary { menu_text_dimmed() } else { menu_text() };

                for (index, shown) in placed.lines.iter().enumerate() {
                    let rect = PointRect::new(line.x, line.y + index as f32 * 16.0, line.width, 16.0);

                    painter.text_in(rect, rect.x, shown, colour);
                }
            }
            FormRow::Separator => {
                let middle = line.y + line.height * 0.5;

                painter.line(
                    RegionPoint { x: line.x, y: middle },
                    RegionPoint { x: line.max_x(), y: middle },
                    1.0,
                    with_alpha(menu_text(), 0.1),
                );
            }
            FormRow::Toggle { key, label, on, enabled, arrives } => {
                paint_toggle(
                    painter,
                    placed,
                    key,
                    &label_with_arrival(label, arrives.as_ref()),
                    *on,
                    *enabled,
                    hovered_part.is_some(),
                );
            }
            FormRow::Choice { label, enabled, .. } => {
                if let (Some(label), Some(label_rect)) = (label, placed.label) {
                    painter.text_in(
                        label_rect,
                        label_rect.x,
                        label,
                        with_alpha(menu_text_dimmed(), alpha_of(*enabled)),
                    );
                }

                paint_choice(painter, placed, row, hovered_part);
            }
            FormRow::Number { key, label, number, integer, precision, enabled, arrives, .. } => {
                if let Some(label_rect) = placed.label {
                    let shown = label_with_arrival(label, arrives.as_ref());

                    painter.text_in(
                        label_rect,
                        label_rect.x,
                        &shown,
                        with_alpha(menu_text_dimmed(), alpha_of(*enabled)),
                    );
                }

                let dragging = self
                    .dragging
                    .is_some_and(|drag| self.placed.get(drag.row).is_some_and(|row| row.line == placed.line));

                paint_number(
                    painter,
                    placed,
                    key,
                    label,
                    &shown_number(*number, *integer, *precision),
                    *enabled,
                    hovered_part.is_some() || dragging,
                );
            }
            FormRow::TextField { key, label, text, placeholder, enabled, .. } => {
                if let (Some(label), Some(label_rect)) = (label, placed.label) {
                    painter.text_in(
                        label_rect,
                        label_rect.x,
                        label,
                        with_alpha(menu_text_dimmed(), alpha_of(*enabled)),
                    );
                }

                let Some(rect) = placed.parts.first().copied() else { return };

                let edited = self
                    .editing
                    .as_ref()
                    .filter(|field| self.placed.get(field.row).is_some_and(|row| row.line == placed.line));

                match edited {
                    Some(field) => paint_edited_field(painter, rect, &field.editing),
                    None if text.is_empty() => {
                        let shown = placeholder.as_deref().unwrap_or_default();

                        paint_resting_field(painter, rect, shown, menu_text_dimmed(), hovered_part.is_some());
                    }
                    None => paint_resting_field(
                        painter,
                        rect,
                        text,
                        with_alpha(menu_text(), alpha_of(*enabled)),
                        hovered_part.is_some(),
                    ),
                }

                painter.hit(rect, key, WidgetKind::TextField, label.as_deref().unwrap_or(key), *enabled);
            }
            FormRow::Colour { key, label, colour, enabled, .. } => {
                if let Some(label_rect) = placed.label {
                    painter.text_in(
                        label_rect,
                        label_rect.x,
                        label,
                        with_alpha(menu_text_dimmed(), alpha_of(*enabled)),
                    );
                }

                let Some(rect) = placed.parts.first().copied() else { return };

                let [red, green, blue, alpha] = *colour;

                painter.round_box(
                    rect,
                    WIDGET_RADIUS_POINTS,
                    Rgba::new(red, green, blue, alpha.max(0.0)),
                    button_outline(),
                );
                painter.hit(rect, key, WidgetKind::Colour, label, *enabled);
            }
            FormRow::Buttons { buttons } => {
                let enabled: Vec<bool> = buttons.iter().map(|button| self.button_enabled(button)).collect();

                paint_buttons(painter, placed, buttons, &enabled, hovered_part);
            }
            FormRow::Reading { label, reading, indented, .. } => {
                paint_reading(painter, line, label, reading, *indented)
            }
        }
    }
}

fn alpha_of(enabled: bool) -> f32 {
    if enabled { 1.0 } else { DISABLED_ALPHA }
}

fn choice_list(options: &[FormOption], current: &str) -> MenuListSpec {
    MenuListSpec {
        rows: options
            .iter()
            .map(|option| MenuRow {
                key: option.identifier.clone(),
                label: option.label.clone(),
                icon: None,
                shortcut: None,
                chord: None,
                enabled: option.enabled,
                checked: Some(option.identifier == current),
                one_of_many: true,
                starts_group: false,
                arrives: None,
                tooltip: None,
                ..MenuRow::default()
            })
            .collect(),
        highlighted: Some(current.to_owned()),
        ..MenuListSpec::default()
    }
}

fn paint_toggle(
    painter: &mut PopupPainter,
    placed: &PlacedRow,
    key: &str,
    label: &str,
    on: bool,
    enabled: bool,
    hovered: bool,
) {
    let Some(rect) = placed.parts.first().copied() else { return };

    let alpha = alpha_of(enabled);
    let box_rect =
        PointRect::new(rect.x, rect.y + 0.5 * (rect.height - CHECK_BOX_POINTS), CHECK_BOX_POINTS, CHECK_BOX_POINTS);
    let fill = if on {
        menu_item_selected()
    } else if hovered && enabled {
        BUTTON_INNER_HOVER
    } else {
        button_inner()
    };

    painter.round_box(box_rect, WIDGET_RADIUS_POINTS, with_alpha(fill, alpha), button_outline());
    if on {
        painter.icon_centred_in(box_rect, "CHECKMARK", CHECK_BOX_POINTS - 2.0, with_alpha(check_mark(), alpha));
    }

    painter.text_in(rect, box_rect.max_x() + CHECK_GAP_POINTS, label, with_alpha(menu_text(), alpha));
    painter.hit(rect, key, WidgetKind::Toggle, label, enabled);
}

fn paint_choice(painter: &mut PopupPainter, placed: &PlacedRow, row: &FormRow, hovered_part: Option<usize>) {
    let FormRow::Choice { key, options, current, segmented, enabled, .. } = row else { return };

    let (current, enabled) = (current.as_str(), *enabled);
    let alpha = alpha_of(enabled);

    if *segmented {
        for (index, (option, rect)) in options.iter().zip(&placed.parts).enumerate() {
            let chosen = option.identifier == current;
            let fill = if chosen {
                menu_item_selected()
            } else if hovered_part == Some(index) && enabled {
                BUTTON_INNER_HOVER
            } else {
                button_inner()
            };
            let text = if chosen { menu_text_selected() } else { menu_text() };
            let control = format!("{key}.{}", option.identifier);

            painter.round_box(*rect, WIDGET_RADIUS_POINTS, with_alpha(fill, alpha), button_outline());
            painter.text_centred_in(*rect, &option.label, with_alpha(text, alpha * alpha_of(option.enabled)));
            painter.hit(*rect, &control, WidgetKind::Tab, &option.label, enabled && option.enabled);
        }

        return;
    }

    let Some(rect) = placed.parts.first().copied() else { return };

    let shown =
        options.iter().find(|option| option.identifier == current).map_or(current, |option| option.label.as_str());
    let fill = if hovered_part.is_some() && enabled { BUTTON_INNER_HOVER } else { button_inner() };

    painter.round_box(rect, WIDGET_RADIUS_POINTS, with_alpha(fill, alpha), button_outline());
    painter.text_in(rect, rect.x + TEXT_INSET_POINTS, shown, with_alpha(menu_text(), alpha));
    painter.icon_centred_in(
        PointRect::new(rect.max_x() - 16.0, rect.y, 12.0, rect.height),
        "DOWNARROW_HLT",
        10.0,
        with_alpha(menu_text_dimmed(), alpha),
    );
    painter.hit(rect, key, WidgetKind::Menu, shown, enabled);
}

fn paint_number(
    painter: &mut PopupPainter,
    placed: &PlacedRow,
    key: &str,
    label: &str,
    shown: &str,
    enabled: bool,
    lit: bool,
) {
    let Some(rect) = placed.parts.first().copied() else { return };

    let alpha = alpha_of(enabled);
    let fill = if lit && enabled { FIELD_INNER_HOVER } else { field_inner() };
    let arrow_tint = with_alpha(menu_text_dimmed(), alpha);

    painter.round_box(rect, WIDGET_RADIUS_POINTS, with_alpha(fill, alpha), button_outline());
    if lit && enabled {
        painter.icon_centred_in(
            PointRect::new(rect.x, rect.y, NUMBER_ARROW_POINTS, rect.height),
            "TRIA_LEFT",
            9.0,
            arrow_tint,
        );
        painter.icon_centred_in(
            PointRect::new(rect.max_x() - NUMBER_ARROW_POINTS, rect.y, NUMBER_ARROW_POINTS, rect.height),
            "TRIA_RIGHT",
            9.0,
            arrow_tint,
        );
    }

    painter.text_centred_in(rect, shown, with_alpha(menu_text(), alpha));
    painter.hit(rect, key, WidgetKind::Number, label, enabled);
}

fn paint_buttons(
    painter: &mut PopupPainter,
    placed: &PlacedRow,
    buttons: &[FormButton],
    enabled: &[bool],
    hovered_part: Option<usize>,
) {
    for (index, (button, rect)) in buttons.iter().zip(&placed.parts).enumerate() {
        let shown_enabled = enabled.get(index).copied().unwrap_or(false);
        let alpha = alpha_of(shown_enabled);
        let base = if button.default { button_default_inner() } else { button_inner() };
        let fill =
            if hovered_part == Some(index) && button.enabled && !button.default { BUTTON_INNER_HOVER } else { base };

        painter.round_box(*rect, WIDGET_RADIUS_POINTS, with_alpha(fill, alpha), button_outline());
        painter.text_centred_in(*rect, &button.label, with_alpha(menu_text(), alpha));
        painter.hit(*rect, &button.key, WidgetKind::Button, &button.label, shown_enabled);
    }
}
