use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::video_editing::strip_select_kinds::FrameSide;
use melyth_action_values::video_editing::strip_side::StripSide;
use melyth_action_values::video_editing::strip_split_method::SplitMethod;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_sequencer::sequencer_action_values::SplitSide;
use melyth_actions::actions_sequencer::sequencer_select_action::SequencerSelectAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionReply};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::{MediaContent, SequencerStrip};
use crate::media_editors::media_geometry::{CHANNEL_HEIGHT_POINTS, MediaGeometry};
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::media_editors::sequencer_layout::channel_name_of;
use crate::media_editors::strip_handles::PointedStrip;
use crate::region::canvas_answer::CanvasAnswer;

use super::strip_press::select_operator;
use super::strip_slide::SlidePurpose;
use super::timeline_pick::{PickShape, TimelinePick};
use super::{MediaEditorRegion, PointerGesture, press_of, run_operator, timing_of};

const RENAMING_CLICKS: u8 = 2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StripTool {
    SelectBox,
    SelectCircle,
    SelectLasso,
    Blade,
    Slip,
}

impl StripTool {
    fn of_title(title: Option<&str>) -> Self {
        match title {
            Some("Select Circle") => Self::SelectCircle,
            Some("Select Lasso") => Self::SelectLasso,
            Some("Blade") => Self::Blade,
            Some("Slip") => Self::Slip,
            _ => Self::SelectBox,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct StripClick {
    strip: Option<String>,
    side: Option<StripSide>,
    with_neighbour: bool,
    pointer_frame: Option<f32>,
    extend: bool,
    toggle: bool,
    deselect_all: bool,
    linked_time: bool,
    side_of_frame: bool,
    ignore_connections: bool,
}

impl StripClick {
    fn operation(self) -> PressedOperation {
        let when_held = |held: bool| held.then_some(true);

        edited(Action::SequencerSelect(SequencerSelectAction::Select {
            strip: self.strip,
            handle: self.side,
            with_neighbour: when_held(self.with_neighbour),
            pointer_frame: self.pointer_frame,
            retiming_key_frame: None,
            extend: when_held(self.extend),
            deselect: None,
            toggle: when_held(self.toggle),
            deselect_all: when_held(self.deselect_all),
            linked_handle: None,
            linked_time: when_held(self.linked_time),
            side_of_frame: when_held(self.side_of_frame),
            ignore_connections: when_held(self.ignore_connections),
        }))
    }
}

fn edited(action: Action) -> PressedOperation {
    MediaEditorOperator::EditCanvas { action: Box::new(action) }.into()
}

pub(super) fn names_other_side(modifiers: KeyModifiers) -> bool {
    modifiers.control || modifiers.command
}

impl MediaEditorRegion {
    pub(super) fn timeline_place(&self, point: RegionPoint) -> [f32; 2] {
        let geometry = self.geometry();
        let from_bottom = geometry.rows.max_y() + self.channel_scroll_points - point.y;

        [self.frame_view(&geometry).frame_at_x(point.x - geometry.rows.x), from_bottom / CHANNEL_HEIGHT_POINTS + 1.0]
    }

    pub(super) fn timeline_pointer(&self) -> Option<RegionPoint> {
        let geometry = self.geometry();

        self.last_pointer.filter(|point| geometry.rows.contains(*point) && self.panels_at(*point).is_none())
    }

    pub(super) fn shown_strip(&self, id: &str) -> Option<&SequencerStrip> {
        let MediaContent::Sequencer { strips, .. } = &self.snapshot.content else { return None };

        strips.by_name(id)
    }

    fn has_a_selected_strip(&self) -> bool {
        matches!(&self.snapshot.content, MediaContent::Sequencer { strips, .. } if strips.iter().any(|strip| strip.selected))
    }

    fn current_frame(&self) -> f32 {
        timing_of(&self.snapshot).map_or(0.0, |timing| timing.current_frame)
    }

    pub(super) fn time_click(&self, pointed: &PointedStrip, extend: bool) -> Option<PressedOperation> {
        let strip = self.shown_strip(&pointed.strip)?.name.clone();

        Some(StripClick { strip: Some(strip), extend, linked_time: true, ..StripClick::default() }.operation())
    }

    pub(super) fn frame_side_click(&self, point: RegionPoint, extend: bool) -> PressedOperation {
        let [frame, _] = self.timeline_place(point);

        StripClick { pointer_frame: Some(frame), extend, side_of_frame: true, ..StripClick::default() }.operation()
    }

    pub(super) fn strip_click(&self, pointed: &PointedStrip, modifiers: KeyModifiers) -> PressedOperation {
        let shown = self.shown_strip(&pointed.strip).filter(|_| modifiers.option);
        let Some(shown) = shown else { return select_operator(pointed, modifiers.shift).into() };

        StripClick {
            strip: Some(shown.name.clone()),
            side: pointed.side,
            with_neighbour: pointed.with_neighbour,
            toggle: modifiers.shift,
            deselect_all: !modifiers.shift,
            ignore_connections: true,
            ..StripClick::default()
        }
        .operation()
    }

    fn click_at(
        &self,
        point: RegionPoint,
        pointed: Option<&PointedStrip>,
        modifiers: KeyModifiers,
    ) -> Option<PressedOperation> {
        if names_other_side(modifiers) {
            return Some(self.frame_side_click(point, modifiers.shift));
        }

        match pointed {
            Some(pointed) => Some(self.strip_click(pointed, modifiers)),
            None => (!modifiers.shift).then(|| MediaEditorOperator::DeselectAllStrips.into()),
        }
    }

    fn cut_at(&self, point: RegionPoint, pointed: &PointedStrip, ignores: bool) -> Option<PressedOperation> {
        let [frame, channel] = self.timeline_place(point);
        let strip = self.shown_strip(&pointed.strip)?;
        let frame = frame.round();

        (frame > strip.frame_start && frame < strip.frame_end).then(|| {
            edited(Action::Sequencer(SequencerAction::Split {
                frame: Some(frame as i32),
                channel: Some(channel.floor() as i32),
                kind: Some(SplitMethod::Soft),
                side: Some(SplitSide::NoChange),
                use_cursor_position: Some(true),
                ignore_selection: Some(true),
                ignore_connections: Some(ignores),
            }))
        })
    }

    pub(super) fn press_timeline(
        &mut self,
        point: RegionPoint,
        modifiers: KeyModifiers,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) -> bool {
        let over_the_scrubber =
            geometry.scrubbing.is_some_and(|strip| strip.contains(point)) || geometry.scrub_strip.contains(point);
        let answers = match self.target_at(point).map(press_of) {
            Some(Some((_, _, PressedOperation::MediaWidget(MediaWidgetPress::Strip { .. })))) => true,
            Some(_) => false,
            None => !over_the_scrubber,
        };

        if !answers || !geometry.rows.contains(point) {
            return false;
        }

        let pointed = self.strip_pointed_at(point, geometry);
        let click = self.click_at(point, pointed.as_ref(), modifiers);

        match (StripTool::of_title(self.annotation.tool.as_deref()), pointed) {
            (StripTool::Slip, Some(pointed)) if !names_other_side(modifiers) => {
                self.slip_pointed(point, &pointed.strip, modifiers.option);
            }
            (StripTool::Blade, pointed) if !names_other_side(modifiers) => {
                let cut = match &pointed {
                    Some(_) if modifiers.shift => click,
                    Some(pointed) => self.cut_at(point, pointed, modifiers.option),
                    None => None,
                };

                self.open_pressed_pick(PickShape::Blade, (point, modifiers), cut, reply);
            }
            (StripTool::SelectCircle, _) => {
                self.open_pressed_pick(TimelinePick::circle_shape(), (point, modifiers), None, reply);
            }
            (StripTool::SelectLasso, _) => {
                let shape = PickShape::Lasso { points: vec![point] };

                self.open_pressed_pick(shape, (point, modifiers), click, reply);
            }
            (_, Some(pointed)) => self.press_strip(point, pointed, modifiers, reply),
            (_, None) => self.open_pressed_pick(PickShape::Box, (point, modifiers), click, reply),
        }

        true
    }

    pub(super) fn renamed_channel_at(
        &mut self,
        (point, button): (RegionPoint, LogicalPointerButton),
        (modifiers, clicks): (KeyModifiers, u8),
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) -> bool {
        let asks =
            button == LogicalPointerButton::Primary && (names_other_side(modifiers) || clicks == RENAMING_CLICKS);
        let over_a_name = geometry.channel_column.contains(point)
            && self.panels_at(point).is_none()
            && self.target_at(point).is_none();
        let MediaContent::Sequencer { channels, channel_edits_arrive: None, .. } = &self.snapshot.content else {
            return false;
        };

        if !asks || !over_a_name || self.gesture.is_some() {
            return false;
        }

        let channel = geometry.channel_at(point.y, self.channel_scroll_points);
        let name = channel_name_of(channels, channel);

        run_operator(reply, MediaEditorOperator::RenameChannel { channel, name }.into());

        true
    }

    fn split_answer(&self, choice: &OperatorChoice) -> Option<CanvasAnswer> {
        let [frame, channel] = self.timeline_place(self.timeline_pointer()?);
        let current = self.current_frame();
        let kind = if choice.names(ChoiceWord::Hard) { SplitMethod::Hard } else { SplitMethod::Soft };
        let side = if frame > current { SplitSide::Right } else { SplitSide::Left };
        let split = SequencerAction::Split {
            frame: Some(current as i32),
            channel: Some(channel.floor() as i32),
            kind: Some(kind),
            side: Some(side),
            use_cursor_position: None,
            ignore_selection: None,
            ignore_connections: None,
        };

        Some(CanvasAnswer::Applied { actions: vec![Action::Sequencer(split)], passes_on: false })
    }

    fn linked_pick_answer(&self, extends: bool) -> CanvasAnswer {
        let geometry = self.geometry();
        let picked = self
            .timeline_pointer()
            .and_then(|point| self.strip_pointed_at(point, &geometry))
            .and_then(|pointed| self.shown_strip(&pointed.strip))
            .map(|strip| strip.name.clone());
        let Some(strip) = picked else { return CanvasAnswer::PassedOn };
        let pick = SequencerSelectAction::SelectLinkedPick { strip, extend: Some(extends) };

        CanvasAnswer::Applied { actions: vec![Action::SequencerSelect(pick)], passes_on: false }
    }

    fn side_beside_current_frame(&self) -> FrameSide {
        let pointer_frame = self.last_pointer.map(|point| self.timeline_place(point)[0]);

        if pointer_frame.is_some_and(|frame| frame > self.current_frame()) { FrameSide::Right } else { FrameSide::Left }
    }

    fn slid(&mut self, purpose: SlidePurpose) -> CanvasAnswer {
        if !self.has_a_selected_strip() {
            return CanvasAnswer::PassedOn;
        }

        self.open_strip_slide(purpose);

        CanvasAnswer::Taken
    }

    fn waiting_pick(&mut self, shape: PickShape, includes_handles: bool) -> CanvasAnswer {
        let pointer = self.last_pointer.unwrap_or_default();

        self.gesture = Some(PointerGesture::TimelinePick(TimelinePick::waiting(shape, pointer, includes_handles)));
        self.forget_layout();

        CanvasAnswer::Taken
    }

    pub fn answer_strip_operator(&mut self, operator: OperatorId, choice: &OperatorChoice) -> Option<CanvasAnswer> {
        let geometry = self.geometry();
        let shows_timeline = timing_of(&self.snapshot).is_some() && self.snapshot.sequencer_view().shows_timeline();

        if !shows_timeline || self.pointer_is_in_preview(&geometry) || self.holds_keys() {
            return None;
        }

        match operator {
            OperatorId::SEQUENCER_SELECT_BOX => {
                Some(self.waiting_pick(PickShape::Box, choice.names(ChoiceWord::IncludeHandles)))
            }
            OperatorId::SEQUENCER_SELECT_CIRCLE => Some(self.waiting_pick(TimelinePick::circle_shape(), false)),
            OperatorId::SEQUENCER_SELECT_LASSO => {
                Some(self.waiting_pick(PickShape::Lasso { points: Vec::new() }, false))
            }
            OperatorId::SEQUENCER_BOX_BLADE => Some(self.waiting_pick(PickShape::Blade, false)),
            OperatorId::SEQUENCER_SELECT_LINKED_PICK => Some(self.linked_pick_answer(choice.names(ChoiceWord::Extend))),
            OperatorId::SEQUENCER_SPLIT => self.split_answer(choice),
            OperatorId::SEQUENCER_SLIP if !self.has_a_selected_strip() => Some(CanvasAnswer::PassedOn),
            OperatorId::SEQUENCER_SLIP => {
                self.slip_selected();

                Some(CanvasAnswer::Taken)
            }
            OperatorId::TRANSFORM_SEQ_SLIDE => Some(self.slid(SlidePurpose::Move)),
            OperatorId::TRANSFORM_TRANSFORM if choice.names(ChoiceWord::TimeExtend) => {
                let side = self.side_beside_current_frame();

                Some(self.slid(SlidePurpose::Extend { side }))
            }
            OperatorId::SEQUENCER_DUPLICATE_MOVE => Some(self.slid(SlidePurpose::Duplicate { linked: false })),
            OperatorId::SEQUENCER_DUPLICATE_MOVE_LINKED => Some(self.slid(SlidePurpose::Duplicate { linked: true })),
            _ => None,
        }
    }
}
