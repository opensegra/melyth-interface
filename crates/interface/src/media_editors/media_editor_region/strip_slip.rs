use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent, RegionReply};
use crate::media_editors::typed_amount::TypedAmount;

use super::canvas_modal::send_action;
use super::{MediaEditorRegion, PointerGesture};

const PRECISE_FACTOR: f32 = 0.1;

#[derive(Clone, Debug, PartialEq)]
pub(super) struct StripSlip {
    gesture: u64,
    begun: bool,
    ends_on_release: bool,
    last: Option<RegionPoint>,
    pointed_frames: f32,
    precise: bool,
    sent_frames: f32,
    strip: Option<String>,
    slips_keyframes: bool,
    ignores_connections: bool,
    clamp: Option<bool>,
    typed: TypedAmount,
}

impl StripSlip {
    fn wanted_frames(&self) -> f32 {
        match self.typed.amount() {
            Some(amount) => amount,
            None if self.precise => self.pointed_frames,
            None => self.pointed_frames.round(),
        }
    }

    fn step(&mut self, reply: &mut RegionReply) {
        let wanted = self.wanted_frames();

        if wanted == self.sent_frames {
            return;
        }

        self.send(wanted, reply);
    }

    fn send(&mut self, wanted: f32, reply: &mut RegionReply) {
        if !self.begun {
            self.begun = true;
            send_action(reply, Action::Interface(InterfaceAction::BeginGesture { gesture: self.gesture }));
        }

        self.sent_frames = wanted;
        send_action(
            reply,
            Action::Sequencer(SequencerAction::Slip {
                offset: Some(wanted),
                strip: self.strip.clone(),
                clamp: self.clamp,
                slip_keyframes: Some(self.slips_keyframes),
                ignore_connections: Some(self.ignores_connections),
                gesture: Some(self.gesture),
            }),
        );
    }

    fn end(&self, cancel: bool, reply: &mut RegionReply) {
        if self.begun {
            send_action(reply, Action::Interface(InterfaceAction::EndGesture { gesture: self.gesture, cancel }));
        }
    }
}

impl MediaEditorRegion {
    pub(super) fn holds_strip_slip(&self) -> bool {
        matches!(self.gesture, Some(PointerGesture::StripSlip(_)))
    }

    fn open_strip_slip(&mut self, start: Option<RegionPoint>, strip: Option<String>, ignores_connections: bool) {
        let gesture = self.next_canvas_gesture();

        self.gesture = Some(PointerGesture::StripSlip(StripSlip {
            gesture,
            begun: false,
            ends_on_release: strip.is_some(),
            last: start,
            pointed_frames: 0.0,
            precise: false,
            sent_frames: 0.0,
            slips_keyframes: strip.is_some(),
            strip,
            ignores_connections,
            clamp: None,
            typed: TypedAmount::default(),
        }));
        self.forget_layout();
    }

    pub(super) fn slip_selected(&mut self) {
        self.open_strip_slip(self.last_pointer, None, false);
    }

    pub(super) fn slip_pointed(&mut self, point: RegionPoint, strip: &str, ignores_connections: bool) {
        if let Some(name) = self.shown_strip(strip).map(|shown| shown.name.clone()) {
            self.open_strip_slip(Some(point), Some(name), ignores_connections);
        }
    }

    fn take_strip_slip(&mut self) -> Option<StripSlip> {
        match self.gesture.take() {
            Some(PointerGesture::StripSlip(slip)) => Some(slip),
            other => {
                self.gesture = other;

                None
            }
        }
    }

    pub(super) fn moved_strip_slip(
        &mut self,
        event: &RegionEvent,
        point: RegionPoint,
        reply: &mut RegionReply,
    ) -> bool {
        let Some(mut slip) = self.take_strip_slip() else { return false };
        let precise = matches!(event, RegionEvent::PointerMoved { modifiers: KeyModifiers { shift: true, .. }, .. });
        let last = slip.last.replace(point).unwrap_or(point);
        let frames = (point.x - last.x) / self.points_per_frame().max(f32::EPSILON);

        slip.precise = precise;
        slip.pointed_frames += if precise { frames * PRECISE_FACTOR } else { frames };
        slip.step(reply);
        self.gesture = Some(PointerGesture::StripSlip(slip));

        true
    }

    pub(super) fn pressed_strip_slip(&mut self, button: LogicalPointerButton, reply: &mut RegionReply) -> bool {
        let Some(slip) = self.take_strip_slip() else { return false };

        match button {
            LogicalPointerButton::Primary => slip.end(false, reply),
            LogicalPointerButton::Secondary => slip.end(true, reply),
            _ => self.gesture = Some(PointerGesture::StripSlip(slip)),
        }

        true
    }

    pub(super) fn release_strip_slip(&mut self, slip: StripSlip, reply: &mut RegionReply) {
        if slip.ends_on_release {
            slip.end(false, reply);
        } else {
            self.gesture = Some(PointerGesture::StripSlip(slip));
        }
    }

    pub(super) fn pressed_strip_slip_key(&mut self, key: &str, reply: &mut RegionReply) -> bool {
        let Some(mut slip) = self.take_strip_slip() else { return false };
        let pressed = key.to_ascii_lowercase();

        match pressed.as_str() {
            "return" | "enter" | "kp_enter" | "space" | " " => {
                slip.end(false, reply);

                return true;
            }
            "escape" => {
                slip.end(true, reply);

                return true;
            }
            "c" => {
                slip.clamp = Some(!slip.clamp.unwrap_or(true));
                if slip.begun {
                    slip.send(slip.sent_frames, reply);
                }
            }
            typed => {
                if slip.typed.press_key(typed) {
                    slip.step(reply);
                }
            }
        }

        self.gesture = Some(PointerGesture::StripSlip(slip));

        true
    }
}
