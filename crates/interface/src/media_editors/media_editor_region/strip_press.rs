use melyth_action_values::video_editing::strip_side::StripSide;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{CursorShape, KeyModifiers, RegionReply};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::{MediaContent, SequencerStrip};
use crate::media_editors::media_geometry::{CHANNEL_HEIGHT_POINTS, MediaGeometry};
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::media_editors::sequencer_layout::{StripOffset, is_locked};
use crate::media_editors::strip_handles::{PlacedStrip, PointedStrip, pointed_strip};

use super::strip_operators::names_other_side;
use super::{DRAG_THRESHOLD_POINTS, MediaEditorRegion, PointerGesture, run_operator};

#[derive(Clone, Debug, PartialEq)]
pub struct StripPress {
    start: RegionPoint,
    pointed: PointedStrip,
    click: Option<PressedOperation>,
    dragging: bool,
    pub offset: StripOffset,
}

impl StripPress {
    fn drags_a_handle(&self) -> bool {
        self.dragging && self.pointed.side.is_some()
    }
}

fn strip_of_target(target: &HitTarget) -> Option<&str> {
    match &target.action {
        HitAction::RunOperator { operation: PressedOperation::MediaWidget(MediaWidgetPress::Strip { strip }) } => {
            Some(strip)
        }
        _ => None,
    }
}

fn is_held(strip: &SequencerStrip, side: Option<StripSide>) -> bool {
    strip.selected
        && match side {
            Some(StripSide::Left) => strip.left_handle_selected,
            Some(StripSide::Right) => strip.right_handle_selected,
            Some(StripSide::Both) => strip.left_handle_selected && strip.right_handle_selected,
            None => !strip.left_handle_selected && !strip.right_handle_selected,
        }
}

pub(super) fn select_operator(pointed: &PointedStrip, extend: bool) -> MediaEditorOperator {
    let strip = pointed.strip.clone();

    match pointed.side {
        Some(side) => MediaEditorOperator::SelectHandle { strip, side, with_neighbour: pointed.with_neighbour, extend },
        None => MediaEditorOperator::SelectStrip { strip, extend },
    }
}

impl MediaEditorRegion {
    pub(super) fn strip_pointed_at(&self, point: RegionPoint, geometry: &MediaGeometry) -> Option<PointedStrip> {
        let MediaContent::Sequencer { strips, channels, .. } = &self.snapshot.content else { return None };

        if !geometry.rows.contains(point) {
            return None;
        }

        let placed: Vec<PlacedStrip<'_>> = self
            .laid_out
            .hits
            .targets
            .iter()
            .filter_map(|target| {
                let strip = strips.by_name(strip_of_target(target)?)?;

                Some(PlacedStrip { strip, rect: target.rect, locked: is_locked(strip, channels) })
            })
            .collect();

        pointed_strip(&placed, point)
    }

    fn holds_the_pointed(&self, pointed: &PointedStrip) -> bool {
        let MediaContent::Sequencer { strips, .. } = &self.snapshot.content else { return false };
        let Some(strip) = strips.by_name(pointed.strip.as_str()) else { return false };

        if !is_held(strip, pointed.side) {
            return false;
        }
        if !pointed.with_neighbour {
            return true;
        }

        let holds_one = strip.left_handle_selected != strip.right_handle_selected;
        let holds_neighbour = strips.iter().any(|other| match pointed.side {
            Some(StripSide::Left) => other.frame_end == strip.frame_start && is_held(other, Some(StripSide::Right)),
            Some(StripSide::Right) => other.frame_start == strip.frame_end && is_held(other, Some(StripSide::Left)),
            _ => false,
        });

        holds_one && holds_neighbour
    }

    pub(super) fn press_strip(
        &mut self,
        start: RegionPoint,
        mut pointed: PointedStrip,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) {
        let takes_time = names_other_side(modifiers);
        let was_selected = self.holds_the_pointed(&pointed);
        let selects = !was_selected || modifiers.shift;
        let mut click = None;

        if takes_time {
            pointed.side = None;
            click = Some(self.frame_side_click(start, modifiers.shift));

            if let Some(taken) = self.time_click(&pointed, modifiers.shift) {
                run_operator(reply, taken);
            }
        } else if selects {
            run_operator(reply, self.strip_click(&pointed, modifiers));
        } else {
            click = Some(self.strip_click(&pointed, modifiers));
        }

        let offset = StripOffset {
            pressed_strip: pointed.strip.clone(),
            only_pressed: selects && !modifiers.shift && !takes_time && pointed.side.is_none(),
            handle: pointed.side,
            ..StripOffset::default()
        };

        self.gesture = Some(PointerGesture::StripPress(StripPress { start, pointed, click, dragging: false, offset }));
        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn drag_strips(&mut self, point: RegionPoint, points_per_frame: f32, reply: &mut RegionReply) {
        let limits = self.snapshot.handle_limits;
        let Some(PointerGesture::StripPress(press)) = self.gesture.as_mut() else { return };
        let (delta_x, delta_y) = (point.x - press.start.x, point.y - press.start.y);

        if !press.dragging && delta_x.hypot(delta_y) < DRAG_THRESHOLD_POINTS {
            return;
        }

        let begins = !press.dragging;
        let wanted = (delta_x / points_per_frame.max(f32::EPSILON)).round() as i32;
        let frames = i64::from(limits.map_or(wanted, |limits| limits.clamped(wanted)));
        let channels = match press.pointed.side {
            Some(_) => 0,
            None => (-delta_y / CHANNEL_HEIGHT_POINTS).round() as i64,
        };
        let has_moved = frames != press.offset.frames || channels != press.offset.channels;

        press.dragging = true;
        press.offset.frames = frames;
        press.offset.channels = channels;

        if press.drags_a_handle() && (begins || has_moved) {
            run_operator(reply, MediaEditorOperator::PreviewHandles { frames: Some(frames) }.into());
        }
        if has_moved {
            self.forget_layout();
            reply.redraw = true;
        }
    }

    pub(super) fn cancel_gesture(&mut self, reply: &mut RegionReply) -> bool {
        let Some(gesture) = self.gesture.take() else { return false };

        if matches!(&gesture, PointerGesture::StripPress(press) if press.drags_a_handle()) {
            run_operator(reply, MediaEditorOperator::PreviewHandles { frames: None }.into());
        }

        self.forget_layout();
        reply.redraw = true;

        true
    }

    fn moves_a_strip(&self, offset: &StripOffset) -> bool {
        let MediaContent::Sequencer { strips, channels, .. } = &self.snapshot.content else { return false };

        strips.iter().any(|strip| offset.moves(strip, channels))
    }

    pub(super) fn release_strip(&mut self, mut press: StripPress, reply: &mut RegionReply) {
        if press.drags_a_handle() {
            run_operator(reply, MediaEditorOperator::PreviewHandles { frames: None }.into());
        }

        if press.dragging && press.offset.is_moving() && self.moves_a_strip(&press.offset) {
            let StripOffset { frames, channels, .. } = press.offset;

            run_operator(reply, MediaEditorOperator::MoveStrips { frames, channels }.into());
        } else if !press.dragging
            && let Some(click) = press.click.take()
        {
            run_operator(reply, click);
        }

        self.forget_layout();
        reply.redraw = true;
    }

    pub(super) fn show_handle_cursor(&self, point: RegionPoint, geometry: &MediaGeometry, reply: &mut RegionReply) {
        let over_a_handle = self.strip_pointed_at(point, geometry).is_some_and(|pointed| pointed.side.is_some());

        if over_a_handle && self.panels_at(point).is_none() {
            reply.cursor = CursorShape::HorizontalResize;
        }
    }
}
