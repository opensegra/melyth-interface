use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, ChannelLine, FrameRange};
use crate::animation_editors::canvas_axes::ValueRange;
use melyth_action_values::animation_core_values::animation_channels::CurveRef;
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq)]
pub struct LocalCurves {
    curves: HashSet<CurveRef>,
    frames_before: FrameRange,
    values_before: Option<ValueRange>,
}

fn without_empty_parents(channels: Vec<ChannelLine>) -> Vec<ChannelLine> {
    let mut kept: Vec<ChannelLine> = Vec::with_capacity(channels.len());

    for line in channels.into_iter().rev() {
        let holds_lines = kept.last().is_some_and(|below| below.depth > line.depth);

        if !line.is_expandable() || !line.expanded || holds_lines {
            kept.push(line);
        }
    }

    kept.reverse();

    kept
}

impl LocalCurves {
    pub fn isolate(&self, snapshot: &mut AnimationEditorsSnapshot) -> bool {
        let is_local =
            |reference: &Option<CurveRef>| reference.as_ref().is_some_and(|curve| self.curves.contains(curve));

        if !snapshot.curves.iter().any(|curve| is_local(&curve.reference)) {
            return false;
        }

        let left_out: HashSet<String> =
            snapshot.curves.iter().filter(|curve| !is_local(&curve.reference)).map(|curve| curve.key.clone()).collect();
        let channels = std::mem::take(&mut snapshot.channels);

        snapshot.curves.retain(|curve| is_local(&curve.reference));
        snapshot.channels =
            without_empty_parents(channels.into_iter().filter(|line| !left_out.contains(&line.key)).collect());

        true
    }
}

impl AnimationEditorsRegion {
    pub fn shows_local_view(&self) -> bool {
        self.local_curves.is_some()
    }

    pub fn toggle_local_view(&mut self, frames_curves: bool) -> bool {
        if self.editor != AnimationEditorKind::Graph {
            return false;
        }

        match self.local_curves.take() {
            Some(local) => {
                if frames_curves {
                    self.fly_view_to(local.frames_before, local.values_before);
                }

                self.forget_layout();

                true
            }
            None => self.enter_local_view(frames_curves),
        }
    }

    fn enter_local_view(&mut self, frames_curves: bool) -> bool {
        let selected = self.snapshot.curves.iter().filter(|curve| curve.selected);
        let curves: HashSet<CurveRef> = selected.filter_map(|curve| curve.reference.clone()).collect();

        if curves.is_empty() {
            return false;
        }

        let local = LocalCurves { curves, frames_before: self.view_range(), values_before: self.values };

        local.isolate(&mut self.snapshot);
        self.local_curves = Some(local);
        self.clamp_channel_scroll();

        if frames_curves {
            self.frame_shown_keys();
        }

        self.forget_layout();

        true
    }
}
