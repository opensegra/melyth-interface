use std::collections::HashMap;

use crate::hit_path::hit_list::{
    HitAction, HitList, HitTarget, SearchedPanels, TextEditing, WidgetId, WidgetKind, WidgetStates,
};
use crate::hit_path::list_row_drop::RowLanding;
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::property_standing::PropertyStanding;
use crate::hit_path::region_event::{
    CursorShape, KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::interface_widgets::colour_wheel_drag::ColourWheelDrag;
use crate::interface_widgets::edited_field::EditedField;
use crate::interface_widgets::hit_lookup::{find_enabled_target_at, find_target_with_control, find_target_with_widget};
use crate::interface_widgets::number_drag::{InterfaceNumberDrag, VECTOR_ELEMENT_STEP};
use crate::interface_widgets::number_step_zones::{NumberZone, stepped_number, zone_at};
use crate::interface_widgets::pointer_thresholds::PointerThresholds;
use crate::interface_widgets::press_behaviour::{PressBehaviour, classify_press};
use crate::interface_widgets::shown_number::{read_shown_number, replace_shown_number};
use crate::interface_widgets::text_editing::{
    TextKeyOutcome, apply_text_key_tracking_undo, begin_text_editing, insert_typed_text_tracking_undo,
    select_word_at_cursor,
};
use crate::interface_widgets::text_undo_stack::TextUndoStack;
use crate::panels::list_row_names::{keeps_the_row_name, renamed_row_target};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetBehaviour {
    states: WidgetStates,
    number_drag: Option<InterfaceNumberDrag>,
    colour_drag: Option<ColourWheelDrag>,
    area_drag: Option<HeldArea>,
    edited_field: Option<EditedField>,
    undo: TextUndoStack,
    pointer: Option<RegionPoint>,
    press_point: Option<RegionPoint>,
    last_gesture: u64,
    picked_colour_gesture: Option<u64>,
    scroll_points: f32,
    tooltips_held_from: Option<RegionPoint>,
    thresholds: PointerThresholds,
}

#[derive(Clone, Debug, PartialEq)]
struct HeldArea {
    control_id: String,
    rect: PointRect,
    gesture: u64,
    last: RegionPoint,
}

impl HeldArea {
    fn command_at(&mut self, point: RegionPoint, step: AreaDragStep) -> RegionCommand {
        let fraction = |offset: f32, extent: f32| if extent > 0.0 { (offset / extent).clamp(0.0, 1.0) } else { 0.0 };
        let drag = AreaDrag {
            control_id: self.control_id.clone(),
            step,
            x: fraction(point.x - self.rect.x, self.rect.width),
            y: fraction(point.y - self.rect.y, self.rect.height),
            from_x: fraction(self.last.x - self.rect.x, self.rect.width),
            from_y: fraction(self.last.y - self.rect.y, self.rect.height),
            width_points: self.rect.width,
            height_points: self.rect.height,
            gesture: self.gesture,
        };

        self.last = point;

        RegionCommand::RunOperator { operation: drag.into() }
    }
}

fn rgba_of_shown(shown: &ShownValue) -> Rgba {
    let channels = match shown {
        ShownValue::Reals(channels) => channels.as_slice(),
        _ => &[],
    };
    let channel = |index: usize, fallback: f32| channels.get(index).map_or(fallback, |found| *found as f32);

    Rgba { red: channel(0, 0.0), green: channel(1, 0.0), blue: channel(2, 0.0), alpha: channel(3, 1.0) }
}

fn picked_channels(colour: Rgba, current: &ShownValue) -> ShownValue {
    let mut channels = [colour.red, colour.green, colour.blue, colour.alpha].map(f64::from).to_vec();

    if matches!(current, ShownValue::Reals(held) if held.len() == 3) {
        channels.pop();
    }

    ShownValue::Reals(channels)
}

impl WidgetBehaviour {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn states(&self) -> &WidgetStates {
        &self.states
    }

    pub fn adopt_standings(&mut self, standings: HashMap<WidgetId, PropertyStanding>) -> bool {
        if self.states.standings == standings {
            return false;
        }

        self.states.standings = standings;

        true
    }

    pub fn note_active_panels(&mut self, active: Vec<WidgetId>) {
        self.states.active_panels = active;
    }

    pub fn note_searched_panels(&mut self, searched: SearchedPanels) {
        self.states.searched = searched;
    }

    pub fn hovered_control_facts(&self, hits: &HitList) -> Option<crate::hit_path::hit_list::HoveredControlFacts> {
        let hovered = self.states.hovered?;

        find_target_with_widget(hits, hovered).map(HitTarget::hovered_control_facts)
    }

    pub fn forget_press(&mut self) {
        self.states.pressed = None;
    }

    pub fn show_landing(&mut self, landing: Option<RowLanding>) {
        self.states.landing = landing;
    }

    pub fn take_scroll(&mut self) -> f32 {
        std::mem::take(&mut self.scroll_points)
    }

    pub fn respond(&mut self, event: &RegionEvent, hits: &HitList) -> RegionReply {
        let mut reply = RegionReply::default();

        match event {
            RegionEvent::PointerMoved { point, modifiers } => self.move_pointer(*point, *modifiers, hits, &mut reply),
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                self.picked_colour_gesture = None;
                self.press_pointer(*point, *button, *modifiers, *clicks, hits, &mut reply)
            }
            RegionEvent::PointerReleased { point, button, .. } => {
                self.release_pointer(*point, *button, hits, &mut reply)
            }
            RegionEvent::PointerLeft => self.leave_region(&mut reply),
            RegionEvent::Scrolled { delta_y_points, .. } => {
                self.scroll_points += *delta_y_points;
                reply.redraw = true;
            }
            RegionEvent::ModifiedScroll { point, delta_y_points, modifiers, .. } => {
                self.scroll_number(*point, *delta_y_points, *modifiers, hits, &mut reply);
            }
            RegionEvent::Magnified { .. } => {}
            RegionEvent::ColourChosen { control_id, colour } => {
                if let Some(target) = find_target_with_control(hits, control_id)
                    && let HitAction::SetProperty { field: path, current, .. } = &target.action
                {
                    reply.commands.push(RegionCommand::SetProperty {
                        field: path.clone(),
                        value: picked_channels(*colour, current),
                        gesture: Some(self.gesture_of_open_picker()),
                    });
                }
            }
            RegionEvent::KeyPressed { key, modifiers } => self.press_key(key, *modifiers, hits, &mut reply),
            RegionEvent::TextTyped { text } => self.type_text(text, &mut reply),
            RegionEvent::Resized { .. } => reply.redraw = true,
            RegionEvent::MenuChosen { choice: MenuChoice::Region(operation), .. } => {
                reply.commands.push(RegionCommand::RunOperator { operation: operation.clone() });
            }
            RegionEvent::MenuChosen { control_id, choice: MenuChoice::Value(identifier) } => {
                self.choose_menu_option(control_id, identifier, hits, &mut reply)
            }
            RegionEvent::MenuChosen { choice: MenuChoice::Session(_), .. } | RegionEvent::MenuDismissed { .. } => {
                self.picked_colour_gesture = None;
                reply.redraw = true;
            }
        }

        if !reply.commands.is_empty() {
            reply.redraw = true;
        }

        reply.cursor = self.pick_cursor_shape(hits);
        reply.tooltip = self.find_hovered_tooltip(hits);

        reply
    }

    fn move_pointer(&mut self, point: RegionPoint, modifiers: KeyModifiers, hits: &HitList, reply: &mut RegionReply) {
        if self.tooltips_held_from.is_some_and(|from| self.thresholds.travelled_past_drag(from, point)) {
            self.tooltips_held_from = None;
        }

        self.pointer = Some(point);

        if let Some(held) = self.area_drag.as_mut() {
            reply.commands.push(held.command_at(point, AreaDragStep::Drag));
            return;
        }
        if self.colour_drag.is_some() {
            self.drag_colour(point, reply);
            return;
        }
        if let Some(drag) = self.number_drag.as_mut() {
            if let Some(shown) = drag.move_pointer(point, modifiers) {
                reply.commands.push(RegionCommand::SetProperty {
                    field: drag.field.clone(),
                    value: shown,
                    gesture: Some(drag.gesture),
                });
            }

            return;
        }

        if self.update_hover(point, hits) {
            reply.redraw = true;
        }
    }

    fn update_hover(&mut self, point: RegionPoint, hits: &HitList) -> bool {
        let hovered = find_enabled_target_at(hits, point).map(|target| target.widget);
        if hovered == self.states.hovered {
            return false;
        }

        self.states.hovered = hovered;

        true
    }

    fn leave_region(&mut self, reply: &mut RegionReply) {
        self.pointer = None;
        if self.number_drag.is_some() || self.colour_drag.is_some() || self.states.hovered.is_none() {
            return;
        }

        self.states.hovered = None;
        reply.redraw = true;
    }

    fn press_pointer(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        clicks: u8,
        hits: &HitList,
        reply: &mut RegionReply,
    ) {
        self.pointer = Some(point);

        if button != LogicalPointerButton::Primary {
            if self.colour_drag.is_some() {
                self.cancel_colour_drag(reply);
            } else if self.number_drag.is_some() {
                self.cancel_number_drag(reply);
            } else if self.edited_field.is_some() {
                self.cancel_text_editing(reply);
            }

            return;
        }

        self.press_point = Some(point);

        if let Some(field) = &self.edited_field {
            if !field.rect.contains(point) {
                self.commit_text_editing(reply);

                return;
            }

            self.states.editing.selection_start_chars = None;

            if clicks >= 2 {
                select_word_at_cursor(&mut self.states.editing);
            }

            reply.redraw = true;

            return;
        }
        let Some(target) = find_enabled_target_at(hits, point) else {
            return;
        };

        self.states.hovered = Some(target.widget);
        reply.redraw = true;

        if clicks >= 2
            && let Some(named) = renamed_row_target(target)
        {
            self.start_text_editing(&named, reply);

            return;
        }

        match classify_press(target, modifiers) {
            PressBehaviour::FlipOnRelease { .. }
            | PressBehaviour::RunOnRelease { .. }
            | PressBehaviour::ClearOnRelease { .. } => self.states.pressed = Some(target.widget),
            PressBehaviour::DragNumber => self.begin_number_drag(target, point),
            PressBehaviour::DragColour => self.begin_colour_drag(target, point, reply),
            PressBehaviour::PickColour { current } => {
                reply.commands.push(RegionCommand::OpenColourPicker {
                    control_id: target.control_id.clone(),
                    colour: rgba_of_shown(current),
                    has_alpha: target.picks_alpha(),
                    below: target.rect,
                });
            }
            PressBehaviour::EditText => self.start_text_editing(target, reply),
            PressBehaviour::OpenMenu { options } => {
                reply.commands.push(RegionCommand::OpenMenu {
                    control_id: target.control_id.clone(),
                    options: options.to_vec(),
                    below: target.rect,
                });
            }
            PressBehaviour::OpenOperationMenu { choices } => {
                reply.commands.push(RegionCommand::OpenOperationMenu {
                    control_id: target.control_id.clone(),
                    choices: choices.to_vec(),
                    below: target.rect,
                });
            }
            PressBehaviour::OpenIconGrid { options, pictures, chosen } => {
                reply.commands.push(RegionCommand::OpenIconGrid {
                    control_id: target.control_id.clone(),
                    options: options.to_vec(),
                    pictures: pictures.to_vec(),
                    chosen: chosen.map(str::to_owned),
                    below: target.rect,
                });
            }
            PressBehaviour::SetChoice { field, identifier } => {
                reply.commands.push(RegionCommand::SetProperty {
                    field: field.clone(),
                    value: ShownValue::Choice(identifier.to_owned()),
                    gesture: None,
                });
            }
            PressBehaviour::TogglePanel { panel_id } => {
                reply.commands.push(RegionCommand::TogglePanel { id: panel_id.to_owned() })
            }
            PressBehaviour::DragArea { control_id } => {
                let gesture = self.last_gesture + 1;
                let mut held = HeldArea { control_id: control_id.to_owned(), rect: target.rect, gesture, last: point };

                self.last_gesture = gesture;
                self.states.pressed = Some(target.widget);
                reply.commands.push(held.command_at(point, AreaDragStep::Press));
                self.area_drag = Some(held);
            }
            PressBehaviour::Ignore => {}
        }
    }

    fn begin_number_drag(&mut self, target: &HitTarget, point: RegionPoint) {
        let gesture = self.last_gesture + 1;
        let Some(drag) = InterfaceNumberDrag::begin(target, point, gesture) else {
            return;
        };

        self.last_gesture = gesture;
        self.states.pressed = Some(target.widget);
        self.states.dragging = Some(target.widget);
        self.number_drag = Some(drag);
    }

    fn gesture_of_open_picker(&mut self) -> u64 {
        if let Some(gesture) = self.picked_colour_gesture {
            return gesture;
        }

        self.last_gesture += 1;
        self.picked_colour_gesture = Some(self.last_gesture);

        self.last_gesture
    }

    fn begin_colour_drag(&mut self, target: &HitTarget, point: RegionPoint, reply: &mut RegionReply) {
        let gesture = self.last_gesture + 1;
        let Some(drag) = ColourWheelDrag::begin(target, gesture) else {
            return;
        };

        self.last_gesture = gesture;
        self.states.pressed = Some(target.widget);
        self.states.dragging = Some(target.widget);
        self.colour_drag = Some(drag);
        self.drag_colour(point, reply);
    }

    fn drag_colour(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        let Some(drag) = self.colour_drag.as_mut() else {
            return;
        };
        let Some(shown) = drag.move_pointer(point) else {
            return;
        };

        reply.commands.push(RegionCommand::SetProperty {
            field: drag.field.clone(),
            value: shown,
            gesture: Some(drag.gesture),
        });
    }

    fn end_colour_drag(&mut self, reply: &mut RegionReply) -> Option<ColourWheelDrag> {
        let ended = self.colour_drag.take()?;

        self.states.pressed = None;
        self.states.dragging = None;
        reply.redraw = true;

        Some(ended)
    }

    fn cancel_colour_drag(&mut self, reply: &mut RegionReply) {
        let Some(ended) = self.end_colour_drag(reply) else {
            return;
        };

        if let Some(shown) = ended.starting_shown() {
            reply.commands.push(RegionCommand::SetProperty {
                field: ended.field,
                value: shown,
                gesture: Some(ended.gesture),
            });
        }
    }

    fn release_pointer(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        hits: &HitList,
        reply: &mut RegionReply,
    ) {
        self.pointer = Some(point);
        if button != LogicalPointerButton::Primary {
            return;
        }

        let clicked_at = self.clicked_point(point);

        if self.end_colour_drag(reply).is_some() {
            return;
        }
        if let Some(drag) = self.number_drag.take() {
            self.finish_number_drag(&drag, clicked_at, hits, reply);
            return;
        }
        if let Some(mut held) = self.area_drag.take() {
            self.states.pressed = None;
            reply.redraw = true;
            reply.commands.push(held.command_at(point, AreaDragStep::Release));

            return;
        }
        let Some(pressed) = self.states.pressed.take() else {
            return;
        };

        self.tooltips_held_from = Some(point);
        reply.redraw = true;
        let Some(target) = find_enabled_target_at(hits, clicked_at).filter(|target| target.widget == pressed) else {
            return;
        };

        match classify_press(target, KeyModifiers::default()) {
            PressBehaviour::FlipOnRelease { field, flag } => {
                reply.commands.push(RegionCommand::SetProperty {
                    field: field.clone(),
                    value: ShownValue::Flag(!flag),
                    gesture: None,
                });
            }
            PressBehaviour::RunOnRelease { operation } => {
                reply.commands.push(RegionCommand::RunOperator { operation: operation.clone() })
            }
            PressBehaviour::ClearOnRelease { field } => {
                reply.commands.push(RegionCommand::SetProperty {
                    field: field.clone(),
                    value: ShownValue::Text(String::new()),
                    gesture: None,
                });
            }
            _ => {}
        }
    }

    fn clicked_point(&self, released_at: RegionPoint) -> RegionPoint {
        match self.press_point {
            Some(pressed_at) if !self.thresholds.drags_on_either_axis(pressed_at, released_at) => pressed_at,
            _ => released_at,
        }
    }

    fn finish_number_drag(
        &mut self,
        drag: &InterfaceNumberDrag,
        clicked_at: RegionPoint,
        hits: &HitList,
        reply: &mut RegionReply,
    ) {
        self.states.pressed = None;
        self.states.dragging = None;
        reply.redraw = true;
        if drag.has_changed() {
            return;
        }
        let Some(target) = find_target_with_widget(hits, drag.widget).filter(|target| target.enabled) else {
            return;
        };

        let zone =
            if target.kind == WidgetKind::Number { zone_at(target.rect, clicked_at) } else { NumberZone::EditsText };

        match zone {
            NumberZone::EditsText => self.start_text_editing(target, reply),
            stepping => self.step_number(target, stepping, reply),
        }
    }

    fn step_number(&self, target: &HitTarget, zone: NumberZone, reply: &mut RegionReply) {
        let HitAction::SetProperty { field: path, control, current, element } = &target.action else { return };
        let Some((step, minimum, maximum)) = stepping_bounds(control) else { return };
        let Some(number) = read_shown_number(current, *element) else { return };

        let is_whole = matches!(current, ShownValue::Whole(_));
        let Some(stepped) = stepped_number(number, step, is_whole, minimum, maximum, zone) else { return };

        reply.commands.push(RegionCommand::SetProperty {
            field: path.clone(),
            value: replace_shown_number(current, *element, stepped),
            gesture: None,
        });
    }

    fn scroll_number(
        &mut self,
        point: RegionPoint,
        delta_y_points: f32,
        modifiers: KeyModifiers,
        hits: &HitList,
        reply: &mut RegionReply,
    ) {
        reply.redraw = true;
        if !modifiers.control || delta_y_points == 0.0 {
            self.scroll_points += delta_y_points;

            return;
        }
        let Some(target) = find_enabled_target_at(hits, point) else {
            return;
        };
        if target.kind != WidgetKind::Number {
            return;
        }

        let zone = if delta_y_points > 0.0 { NumberZone::StepsUp } else { NumberZone::StepsDown };

        self.step_number(target, zone, reply);
    }

    fn cancel_number_drag(&mut self, reply: &mut RegionReply) {
        let Some(drag) = self.number_drag.take() else {
            return;
        };

        self.states.pressed = None;
        self.states.dragging = None;
        reply.redraw = true;

        if drag.has_changed() {
            reply.commands.push(RegionCommand::SetProperty {
                field: drag.field.clone(),
                value: drag.starting_shown(),
                gesture: Some(drag.gesture),
            });
        }
    }

    fn negate_number_drag(&mut self, reply: &mut RegionReply) {
        let Some(drag) = self.number_drag.take() else {
            return;
        };

        self.states.pressed = None;
        self.states.dragging = None;
        reply.redraw = true;
        reply.commands.push(RegionCommand::SetProperty {
            field: drag.field.clone(),
            value: drag.negated(),
            gesture: Some(drag.gesture),
        });
    }

    pub fn edit_named_field(&mut self, control_id: &str, hits: &HitList) -> RegionReply {
        let mut reply = RegionReply::default();
        let Some(target) = hits.targets.iter().find(|target| {
            target.enabled && target.control_id == control_id && EditedField::from_target(target).is_some()
        }) else {
            return reply;
        };

        if self.edited_field.is_some() {
            self.commit_text_editing(&mut reply);
        }

        let target = target.clone();

        self.start_text_editing(&target, &mut reply);

        reply
    }

    fn start_text_editing(&mut self, target: &HitTarget, reply: &mut RegionReply) {
        let Some(field) = EditedField::from_target(target) else {
            return;
        };
        let Some(starting_text) = field.format_starting_text() else {
            return;
        };

        let mut editing = begin_text_editing(starting_text);

        editing.widget = Some(field.widget);
        self.undo = TextUndoStack::holding(&editing.text, editing.cursor_chars);
        self.states.editing = editing;
        self.states.pressed = None;
        reply.commands.push(RegionCommand::StartTextEditing { control_id: field.control_id.clone() });
        self.edited_field = Some(field);

        reply.redraw = true;
    }

    fn commit_text_editing(&mut self, reply: &mut RegionReply) {
        let Some(field) = self.edited_field.take() else {
            return;
        };

        let editing = std::mem::take(&mut self.states.editing);

        let is_unchanged = keeps_the_row_name(field.field.path(), &field.current, &editing.text);

        if !is_unchanged && let Ok(command) = field.build_commit_command(&editing.text) {
            reply.commands.push(command);
        }

        reply.commands.push(RegionCommand::EndTextEditing);

        reply.redraw = true;
    }

    fn cancel_text_editing(&mut self, reply: &mut RegionReply) {
        if self.edited_field.take().is_none() {
            return;
        }

        self.states.editing = TextEditing::default();
        reply.commands.push(RegionCommand::EndTextEditing);

        reply.redraw = true;
    }

    fn edit_next_field(&mut self, backwards: bool, hits: &HitList, reply: &mut RegionReply) {
        let Some(field) = self.edited_field.as_ref().map(|field| field.widget) else {
            return;
        };

        let editable: Vec<usize> = hits
            .targets
            .iter()
            .enumerate()
            .filter(|(_, target)| target.enabled && EditedField::from_target(target).is_some())
            .map(|(index, _)| index)
            .collect();
        let at = editable.iter().position(|index| hits.targets.get(*index).map(|target| target.widget) == Some(field));

        self.commit_text_editing(reply);

        let Some(at) = at else { return };

        let last = editable.len().saturating_sub(1);
        let stepped = if backwards { at.checked_sub(1).unwrap_or(last) } else { (at + 1) % editable.len() };
        let Some(target) = editable.get(stepped).and_then(|index| hits.targets.get(*index)) else {
            return;
        };

        self.start_text_editing(target, reply);
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers, hits: &HitList, reply: &mut RegionReply) {
        if self.colour_drag.is_some() {
            if key == "escape" {
                self.cancel_colour_drag(reply);
            }

            return;
        }
        if self.number_drag.is_some() {
            match key {
                "escape" => self.cancel_number_drag(reply),
                "minus" | "-" => self.negate_number_drag(reply),
                _ => {}
            }

            return;
        }
        if self.edited_field.is_none() {
            return;
        }
        if key == "tab" {
            self.edit_next_field(modifiers.shift, hits, reply);

            return;
        }

        match apply_text_key_tracking_undo(&mut self.states.editing, &mut self.undo, key, modifiers) {
            TextKeyOutcome::Edited => reply.redraw = true,
            TextKeyOutcome::Committed => self.commit_text_editing(reply),
            TextKeyOutcome::Cancelled => self.cancel_text_editing(reply),
            TextKeyOutcome::Ignored => {}
        }
    }

    fn type_text(&mut self, text: &str, reply: &mut RegionReply) {
        let Some(field) = self.edited_field.as_ref() else {
            return;
        };
        if text.is_empty() {
            return;
        }

        let numeric = matches!(
            field.control,
            PropertyControl::Number { .. } | PropertyControl::Slider { .. } | PropertyControl::Vector { .. }
        );

        insert_typed_text_tracking_undo(&mut self.states.editing, &mut self.undo, text, numeric);

        reply.redraw = true;
    }

    fn choose_menu_option(&mut self, control_id: &str, identifier: &str, hits: &HitList, reply: &mut RegionReply) {
        let Some(target) = find_target_with_control(hits, control_id).filter(|target| target.enabled) else {
            return;
        };

        match &target.action {
            HitAction::SetProperty { field: path, control, .. } => {
                if let PropertyControl::Choice { options, .. } = control
                    && options.iter().any(|option| option.identifier == identifier && option.arrives.is_some())
                {
                    return;
                }

                reply.commands.push(RegionCommand::SetProperty {
                    field: path.clone(),
                    value: ShownValue::Choice(identifier.to_owned()),
                    gesture: None,
                });
            }
            HitAction::ChooseOperation { choices } => {
                let Some(chosen) = choices
                    .iter()
                    .find(|choice| choice.option.identifier == identifier && choice.option.arrives.is_none())
                else {
                    return;
                };

                reply.commands.push(RegionCommand::RunOperator { operation: chosen.operation.clone() });
            }
            _ => {}
        }
    }

    fn pick_cursor_shape(&self, hits: &HitList) -> CursorShape {
        if self.states.dragging.is_some() {
            return CursorShape::HorizontalResize;
        }

        let Some(point) = self.pointer else { return CursorShape::Arrow };

        if self.edited_field.as_ref().is_some_and(|field| field.rect.contains(point)) {
            return CursorShape::Text;
        }

        let Some(target) = find_enabled_target_at(hits, point) else { return CursorShape::Arrow };

        match target.kind {
            WidgetKind::Number => match zone_at(target.rect, point) {
                NumberZone::EditsText => CursorShape::HorizontalResize,
                _ => CursorShape::Arrow,
            },
            WidgetKind::Slider => CursorShape::HorizontalResize,
            WidgetKind::TextField => CursorShape::Text,
            _ => CursorShape::Arrow,
        }
    }

    fn find_hovered_tooltip(&self, hits: &HitList) -> Option<String> {
        if self.tooltips_held_from.is_some()
            || self.states.pressed.is_some()
            || self.states.dragging.is_some()
            || self.edited_field.is_some()
        {
            return None;
        }

        let hovered = self.states.hovered?;

        find_target_with_widget(hits, hovered)?.tooltip.clone()
    }
}

fn stepping_bounds(control: &PropertyControl) -> Option<(f64, f64, f64)> {
    match control {
        PropertyControl::Number { step, minimum, maximum, .. } => Some((*step, *minimum, *maximum)),
        PropertyControl::Vector { minimum, maximum, .. } => Some((VECTOR_ELEMENT_STEP, *minimum, *maximum)),
        _ => None,
    }
}
