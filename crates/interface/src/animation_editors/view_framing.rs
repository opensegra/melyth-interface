use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, ChannelLine, FrameRange};
use crate::animation_editors::canvas_axes::ValueRange;
use crate::region::property_curves::CurveSpan;
use melyth_action_values::operator_connection::OperatorId;

const KEY_MARGIN_POINTS: f32 = 40.0;
const LARGEST_KEY_MARGIN: f32 = 0.125;
const STRIP_MARGIN: f32 = 0.1;
const CHANNEL_MARGIN: f32 = 0.05;
const SINGLE_KEY_SPAN_FRAMES: f32 = 1.0;
const UNKEYED_VALUES: ValueRange = ValueRange { bottom: -5.0, top: 5.0 };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewFraming {
    All,
    Selected,
    CurrentFrame,
    SceneRange,
    SelectedChannels,
}

impl ViewFraming {
    pub fn of_operator(operator: OperatorId) -> Option<Self> {
        match operator {
            OperatorId::ACTION_VIEW_ALL | OperatorId::GRAPH_VIEW_ALL | OperatorId::NLA_VIEW_ALL => Some(Self::All),
            OperatorId::ACTION_VIEW_SELECTED | OperatorId::GRAPH_VIEW_SELECTED | OperatorId::NLA_VIEW_SELECTED => {
                Some(Self::Selected)
            }
            OperatorId::ACTION_VIEW_FRAME | OperatorId::GRAPH_VIEW_FRAME | OperatorId::NLA_VIEW_FRAME => {
                Some(Self::CurrentFrame)
            }
            OperatorId::ANIM_SCENE_RANGE_FRAME => Some(Self::SceneRange),
            OperatorId::ANIM_CHANNELS_VIEW_SELECTED => Some(Self::SelectedChannels),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct KeyBounds {
    frames: FrameRange,
    values: ValueRange,
}

impl KeyBounds {
    fn around(points: impl Iterator<Item = [f32; 2]>) -> Option<Self> {
        points.fold(None, |bounds, [frame, height]| {
            let point = Self {
                frames: FrameRange { first: frame, last: frame },
                values: ValueRange { bottom: height, top: height },
            };

            Some(bounds.map_or(point, |found: Self| found.joined(point)))
        })
    }

    fn joined(self, other: Self) -> Self {
        Self {
            frames: FrameRange {
                first: self.frames.first.min(other.frames.first),
                last: self.frames.last.max(other.frames.last),
            },
            values: ValueRange {
                bottom: self.values.bottom.min(other.values.bottom),
                top: self.values.top.max(other.values.top),
            },
        }
    }
}

fn scene_frames(snapshot: &AnimationEditorsSnapshot) -> FrameRange {
    let first = snapshot.frame_start as f32;

    FrameRange { first, last: (snapshot.frame_end as f32).max(first + SINGLE_KEY_SPAN_FRAMES) }
}

fn channel_key_bounds(snapshot: &AnimationEditorsSnapshot, only_selected: bool) -> Option<KeyBounds> {
    let keys = snapshot.channels.iter().flat_map(|line| &line.keys);

    KeyBounds::around(keys.filter(|key| !only_selected || key.selected).map(|key| [key.frame, 0.0]))
}

fn curve_key_bounds(snapshot: &AnimationEditorsSnapshot, only_selected: bool) -> Option<KeyBounds> {
    let curves = snapshot.curves.iter().filter(|curve| !curve.hidden);
    let keys = curves.flat_map(|curve| &curve.points).filter(|key| !only_selected || key.any_part_selected());

    KeyBounds::around(keys.flat_map(|key| [[key.frame, key.key_value], key.left, key.right]))
}

fn strip_bounds(snapshot: &AnimationEditorsSnapshot, only_selected: bool) -> Option<KeyBounds> {
    let strips = snapshot.channels.iter().flat_map(|line| &line.strips);

    KeyBounds::around(
        strips
            .filter(|strip| !only_selected || strip.selected)
            .flat_map(|strip| [[strip.start, 0.0], [strip.end, 0.0]]),
    )
}

fn selected_channel_bounds(snapshot: &AnimationEditorsSnapshot, uses_values: bool) -> Option<KeyBounds> {
    let played = scene_frames(snapshot);
    let in_range = |frame: f32| frame >= played.first && frame <= played.last;

    if uses_values {
        let curves = snapshot.curves.iter().filter(|curve| curve.selected);
        let keys = curves.flat_map(|curve| &curve.points).filter(|key| in_range(key.frame));

        return KeyBounds::around(keys.flat_map(|key| [[key.frame, key.key_value], key.left, key.right]));
    }

    let lines = snapshot.channels.iter().filter(|line| line.selected && !line.is_expandable());
    let keys = lines.flat_map(|line| &line.keys).filter(|key| in_range(key.frame));

    KeyBounds::around(keys.map(|key| [key.frame, 0.0]))
}

fn widened(frames: FrameRange, fraction: f32) -> FrameRange {
    let margin = fraction * frames.span();

    FrameRange { first: frames.first - margin, last: frames.last + margin }
}

fn centred(frame: f32, span: f32) -> FrameRange {
    FrameRange { first: frame - 0.5 * span, last: frame + 0.5 * span }
}

pub fn with_key_margin(frames: FrameRange, width_points: f32) -> FrameRange {
    if width_points <= 0.0 {
        return widened(frames, LARGEST_KEY_MARGIN);
    }

    widened(frames, (KEY_MARGIN_POINTS / width_points).min(LARGEST_KEY_MARGIN))
}

fn framed_row(channels: &[ChannelLine]) -> Option<usize> {
    channels
        .iter()
        .position(|line| line.selected && !line.is_expandable())
        .or_else(|| channels.iter().rposition(|line| line.selected))
}

impl AnimationEditorsRegion {
    pub fn frame_view(&mut self, framing: ViewFraming) -> bool {
        match framing {
            ViewFraming::All => {
                self.view_all();

                true
            }
            ViewFraming::Selected => self.view_selected(),
            ViewFraming::CurrentFrame => self.view_current_frame(),
            ViewFraming::SceneRange => self.view_scene_range(),
            ViewFraming::SelectedChannels => self.view_selected_channels(),
        }
    }

    pub fn frame_curve_span(&mut self, span: CurveSpan) -> bool {
        if self.editor != AnimationEditorKind::Graph {
            return false;
        }

        self.fly_to_bounds(Some(KeyBounds {
            frames: FrameRange { first: span.frames[0], last: span.frames[1] },
            values: ValueRange { bottom: span.values[0], top: span.values[1] },
        }));
        self.forget_layout();

        true
    }

    pub fn frame_shown_keys(&mut self) {
        let bounds = self.key_bounds(false);

        self.fly_to_bounds(bounds);
    }

    pub fn view_all(&mut self) {
        self.frame_shown_keys();
        self.channel_scroll_points = 0.0;
        self.forget_layout();
    }

    fn view_selected(&mut self) -> bool {
        let bounds = self.key_bounds(true);

        if bounds.is_none() && self.editor == AnimationEditorKind::DopeSheet {
            return false;
        }

        self.fly_to_bounds(bounds);

        if !self.editor.uses_values() {
            self.centre_selected_row();
        }

        self.forget_layout();

        true
    }

    fn view_current_frame(&mut self) -> bool {
        let span = self.view_range().span();

        self.fly_view_to(centred(self.snapshot.current_frame, span), None);
        self.forget_layout();

        true
    }

    fn view_scene_range(&mut self) -> bool {
        let frames = with_key_margin(scene_frames(&self.snapshot), self.geometry().plot.width);

        self.fly_view_to(frames, None);
        self.forget_layout();

        true
    }

    fn view_selected_channels(&mut self) -> bool {
        if self.editor == AnimationEditorKind::NonlinearAnimation {
            return false;
        }

        let uses_values = self.editor.uses_values();
        let Some(bounds) = selected_channel_bounds(&self.snapshot, uses_values) else { return false };
        let frames = self.spread_frames(bounds.frames, |frames| widened(frames, CHANNEL_MARGIN));
        let values = uses_values.then(|| ValueRange::fitted(bounds.values.bottom, bounds.values.top));

        self.fly_view_to(frames, values);
        self.forget_layout();

        true
    }

    fn key_bounds(&self, only_selected: bool) -> Option<KeyBounds> {
        match self.editor {
            AnimationEditorKind::DopeSheet => channel_key_bounds(&self.snapshot, only_selected),
            AnimationEditorKind::Graph | AnimationEditorKind::Drivers => {
                curve_key_bounds(&self.snapshot, only_selected)
            }
            AnimationEditorKind::NonlinearAnimation => strip_bounds(&self.snapshot, only_selected),
        }
    }

    fn fly_to_bounds(&mut self, bounds: Option<KeyBounds>) {
        let width_points = self.geometry().plot.width;
        let frames = bounds.map_or_else(|| scene_frames(&self.snapshot), |found| found.frames);
        let wanted_frames = if self.editor == AnimationEditorKind::NonlinearAnimation {
            self.spread_frames(frames, |frames| widened(frames, STRIP_MARGIN))
        } else {
            self.spread_frames(frames, |frames| with_key_margin(frames, width_points))
        };
        let wanted_values = self.editor.uses_values().then(|| {
            let values = bounds.map_or(UNKEYED_VALUES, |found| found.values);

            ValueRange::fitted(values.bottom, values.top)
        });

        self.fly_view_to(wanted_frames, wanted_values);
    }

    fn spread_frames(&self, frames: FrameRange, spread: impl Fn(FrameRange) -> FrameRange) -> FrameRange {
        if frames.span() < SINGLE_KEY_SPAN_FRAMES {
            return centred(0.5 * (frames.first + frames.last), self.view_range().span());
        }

        spread(frames)
    }

    fn centre_selected_row(&mut self) {
        let Some(row) = framed_row(&self.snapshot.channels) else { return };
        let geometry = self.geometry();
        let middle = (row as f32 + 0.5) * geometry.row_step_points;

        self.channel_scroll_points = middle - 0.5 * geometry.rows.height;
        self.clamp_channel_scroll();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::animation_editors::animation_snapshot::{ChannelLineKind, DiamondKey};

    fn keyed_line(name: &str, frames: &[(f32, bool)]) -> ChannelLine {
        let mut line = ChannelLine::new(name, name, ChannelLineKind::Curve);

        line.keys = frames
            .iter()
            .map(|(frame, selected)| DiamondKey { frame: *frame, selected: *selected, ..DiamondKey::default() })
            .collect();

        line
    }

    #[test]
    fn selected_keys_bound_only_themselves() {
        let snapshot = AnimationEditorsSnapshot {
            channels: vec![keyed_line("location", &[(1.0, false), (20.0, true), (40.0, true), (90.0, false)])],
            ..AnimationEditorsSnapshot::default()
        };

        assert_eq!(
            channel_key_bounds(&snapshot, true).map(|bounds| bounds.frames),
            Some(FrameRange { first: 20.0, last: 40.0 })
        );
        assert_eq!(
            channel_key_bounds(&snapshot, false).map(|bounds| bounds.frames),
            Some(FrameRange { first: 1.0, last: 90.0 })
        );
    }

    #[test]
    fn a_selected_channel_wins_over_its_selected_owner() {
        let mut owner = ChannelLine::new("owner", "Cube", ChannelLineKind::Owner);
        let mut curve = keyed_line("location", &[]);

        owner.selected = true;
        curve.selected = true;

        assert_eq!(framed_row(&[owner.clone(), curve]), Some(1));
        assert_eq!(framed_row(&[owner]), Some(0));
        assert_eq!(framed_row(&[]), None);
    }

    #[test]
    fn a_narrow_view_keeps_its_margin_to_an_eighth() {
        let frames = FrameRange { first: 0.0, last: 100.0 };

        assert_eq!(with_key_margin(frames, 100.0), FrameRange { first: -12.5, last: 112.5 });
        assert_eq!(with_key_margin(frames, 1000.0), FrameRange { first: -4.0, last: 104.0 });
    }
}
