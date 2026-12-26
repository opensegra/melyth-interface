use melyth_action_values::video_editing::strip_select_kinds::FrameSide;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::{LogicalPointerButton, RegionReply};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::MediaContent;
use crate::media_editors::media_geometry::CHANNEL_HEIGHT_POINTS;
use crate::media_editors::sequencer_layout::StripOffset;
use crate::media_editors::typed_amount::TypedAmount;

use super::canvas_modal::send_action;
use super::{MediaEditorRegion, PointerGesture, run_operator, timing_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SlidePurpose {
    Move,
    Extend { side: FrameSide },
    Duplicate { linked: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SlideAxis {
    Frames,
    Channels,
}

#[derive(Clone, Debug, PartialEq)]
pub(super) struct StripSlide {
    purpose: SlidePurpose,
    start: Option<RegionPoint>,
    reached: Option<RegionPoint>,
    axis: Option<SlideAxis>,
    typed: TypedAmount,
    previews_handles: bool,
    pub(super) offset: StripOffset,
}

impl StripSlide {
    fn pointed_offset(&self, points_per_frame: f32) -> (i32, i64) {
        let Some((start, reached)) = self.start.zip(self.reached) else { return (0, 0) };
        let frames = (reached.x - start.x) / points_per_frame.max(f32::EPSILON);
        let channels = (start.y - reached.y) / CHANNEL_HEIGHT_POINTS;

        (frames.round() as i32, channels.round() as i64)
    }

    fn wanted_offset(&self, points_per_frame: f32) -> (i32, i64) {
        let (frames, channels) = self.pointed_offset(points_per_frame);

        match (self.axis, self.typed.amount()) {
            (Some(SlideAxis::Channels), Some(amount)) => (0, amount.round() as i64),
            (_, Some(amount)) => (amount.round() as i32, 0),
            (Some(SlideAxis::Channels), None) => (0, channels),
            (Some(SlideAxis::Frames), None) => (frames, 0),
            (None, None) => (frames, channels),
        }
    }

    fn toggle_axis(&mut self, axis: SlideAxis) {
        self.axis = Some(axis).filter(|wanted| self.axis != Some(*wanted));
    }

    fn action(&self, (frames, channels): (i64, i64)) -> Action {
        let (frames, channels) = (Some(frames as i32), Some(channels as i32));

        Action::Sequencer(match self.purpose {
            SlidePurpose::Move => SequencerAction::StripsMove { frames, channels, extend_side: None },
            SlidePurpose::Extend { side } => SequencerAction::StripsMove { frames, channels, extend_side: Some(side) },
            SlidePurpose::Duplicate { linked: false } => SequencerAction::DuplicateMove { frames, channels },
            SlidePurpose::Duplicate { linked: true } => SequencerAction::DuplicateMoveLinked { frames, channels },
        })
    }
}

impl MediaEditorRegion {
    pub(super) fn holds_strip_slide(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::StripSlide(_)))
    }

    pub(super) fn open_strip_slide(&mut self, purpose: SlidePurpose) {
        let current_frame = timing_of(&self.snapshot).map_or(0.0, |timing| timing.current_frame);
        let holds_a_handle = matches!(
            &self.snapshot.content,
            MediaContent::Sequencer { strips, .. }
                if strips.iter().any(|strip| strip.left_handle_selected || strip.right_handle_selected)
        );
        let extends = match purpose {
            SlidePurpose::Extend { side } => Some((side, current_frame)),
            _ => None,
        };

        self.gesture = Some(PointerGesture::StripSlide(StripSlide {
            purpose,
            start: self.last_pointer,
            reached: self.last_pointer,
            axis: None,
            typed: TypedAmount::default(),
            previews_handles: holds_a_handle && purpose == SlidePurpose::Move,
            offset: StripOffset {
                extends,
                leaves_original: matches!(purpose, SlidePurpose::Duplicate { .. }),
                ..StripOffset::default()
            },
        }));
        self.forget_layout();
    }

    fn take_strip_slide(&mut self) -> Option<StripSlide> {
        match self.gesture.take() {
            Some(PointerGesture::StripSlide(slide)) => Some(slide),
            other => {
                self.gesture = other;

                None
            }
        }
    }

    fn step_strip_slide(&mut self, mut slide: StripSlide, reply: &mut RegionReply) {
        let (wanted, channels) = slide.wanted_offset(self.points_per_frame());
        let limits = self.snapshot.handle_limits.filter(|_| slide.previews_handles);
        let frames = i64::from(limits.map_or(wanted, |limits| limits.clamped(wanted)));
        let channels = if matches!(slide.purpose, SlidePurpose::Extend { .. }) { 0 } else { channels };
        let has_moved = frames != slide.offset.frames || channels != slide.offset.channels;

        slide.offset.frames = frames;
        slide.offset.channels = channels;

        if has_moved && slide.previews_handles {
            run_operator(reply, MediaEditorOperator::PreviewHandles { frames: Some(frames) }.into());
        }

        self.gesture = Some(PointerGesture::StripSlide(slide));
        self.forget_layout();
        reply.redraw = true;
    }

    fn end_strip_slide(&mut self, slide: &StripSlide, confirms: bool, reply: &mut RegionReply) {
        let offset = if confirms { (slide.offset.frames, slide.offset.channels) } else { (0, 0) };
        let leaves_a_copy = matches!(slide.purpose, SlidePurpose::Duplicate { .. });

        if slide.previews_handles {
            run_operator(reply, MediaEditorOperator::PreviewHandles { frames: None }.into());
        }
        if offset != (0, 0) || leaves_a_copy {
            send_action(reply, slide.action(offset));
        }

        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn moved_strip_slide(&mut self, point: RegionPoint, reply: &mut RegionReply) -> bool {
        let Some(mut slide) = self.take_strip_slide() else { return false };

        slide.start.get_or_insert(point);
        slide.reached = Some(point);
        self.step_strip_slide(slide, reply);

        true
    }

    pub(super) fn pressed_strip_slide(&mut self, button: LogicalPointerButton, reply: &mut RegionReply) -> bool {
        let Some(slide) = self.take_strip_slide() else { return false };

        match button {
            LogicalPointerButton::Primary => self.end_strip_slide(&slide, true, reply),
            LogicalPointerButton::Secondary => self.end_strip_slide(&slide, false, reply),
            _ => self.gesture = Some(PointerGesture::StripSlide(slide)),
        }

        true
    }

    pub(super) fn pressed_strip_slide_key(&mut self, key: &str, reply: &mut RegionReply) -> bool {
        let Some(mut slide) = self.take_strip_slide() else { return false };

        match key.to_ascii_lowercase().as_str() {
            "return" | "enter" | "kp_enter" | "space" | " " => self.end_strip_slide(&slide, true, reply),
            "escape" => self.end_strip_slide(&slide, false, reply),
            "x" => {
                slide.toggle_axis(SlideAxis::Frames);
                self.step_strip_slide(slide, reply);
            }
            "y" => {
                slide.toggle_axis(SlideAxis::Channels);
                self.step_strip_slide(slide, reply);
            }
            pressed => {
                slide.typed.press_key(pressed);
                self.step_strip_slide(slide, reply);
            }
        }

        true
    }
}
