use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::mask::mask_action::MaskAction;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::mask_overlay::mask_pivot::MaskPivot;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskModalKind {
    Move,
    Rotate,
    Scale,
    Feather,
}

impl MaskModalKind {
    pub fn of_operation(operation: &PressedOperation) -> Option<Self> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::TRANSFORM_TRANSLATE if choice.is_empty() => Some(Self::Move),
            OperatorId::TRANSFORM_ROTATE if choice.is_empty() => Some(Self::Rotate),
            OperatorId::TRANSFORM_RESIZE if choice.is_empty() => Some(Self::Scale),
            OperatorId::TRANSFORM_TRANSFORM if choice.names(ChoiceWord::MaskShrinkfatten) => Some(Self::Feather),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskModal {
    pub gesture: u64,
    kind: MaskModalKind,
    start: RegionPoint,
    pivot: MaskPivot,
    applied_move: [f32; 2],
    applied_angle: f32,
    applied_scale: f32,
}

fn angle_from(pivot: RegionPoint, point: RegionPoint) -> f32 {
    (-(point.y - pivot.y)).atan2(point.x - pivot.x)
}

impl MaskModal {
    pub fn starting(kind: MaskModalKind, gesture: u64, start: RegionPoint, pivot: MaskPivot) -> Self {
        Self { gesture, kind, start, pivot, applied_move: [0.0, 0.0], applied_angle: 0.0, applied_scale: 1.0 }
    }

    pub fn step_to(&mut self, location: RegionPoint, mask_at: &dyn Fn(RegionPoint) -> [f32; 2]) -> Option<MaskAction> {
        match self.kind {
            MaskModalKind::Move => {
                let from = mask_at(self.start);
                let to = mask_at(location);
                let total = [to[0] - from[0], to[1] - from[1]];
                let step = [total[0] - self.applied_move[0], total[1] - self.applied_move[1]];

                self.applied_move = total;

                (step != [0.0, 0.0]).then(|| self.transform(Some(step), None, None, None))
            }
            MaskModalKind::Rotate => {
                let total = angle_from(self.pivot.place, location) - angle_from(self.pivot.place, self.start);
                let step = total - self.applied_angle;

                self.applied_angle = total;

                (step != 0.0).then(|| self.transform(None, Some(step), None, None))
            }
            MaskModalKind::Scale => {
                let total = self.ratio_at(location);
                let step = if self.applied_scale == 0.0 { total } else { total / self.applied_scale };

                self.applied_scale = total;

                (step != 1.0).then(|| self.transform(None, None, Some([step, step]), None))
            }
            MaskModalKind::Feather => {
                let total = self.ratio_at(location);
                let changed = total != self.applied_scale;

                self.applied_scale = total;

                changed.then(|| self.transform(None, None, None, Some(total)))
            }
        }
    }

    fn ratio_at(&self, location: RegionPoint) -> f32 {
        let pivot = self.pivot.place;
        let before = (self.start.x - pivot.x).hypot(self.start.y - pivot.y).max(1.0);

        (location.x - pivot.x).hypot(location.y - pivot.y) / before
    }

    fn transform(
        &self,
        translate: Option<[f32; 2]>,
        rotate: Option<f32>,
        scale: Option<[f32; 2]>,
        feather: Option<f32>,
    ) -> MaskAction {
        MaskAction::Transform {
            translate,
            rotate,
            scale,
            feather,
            pivot: self.pivot.position,
            individual_origins: self.pivot.individual_origins.then_some(true),
            gesture: Some(self.gesture),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn point(x: f32, y: f32) -> RegionPoint {
        RegionPoint { x, y }
    }

    #[test]
    fn scale_feather_sends_the_whole_ratio_and_scale_sends_the_step() {
        let mask_at = |found: RegionPoint| [found.x, found.y];
        let mut feather =
            MaskModal::starting(MaskModalKind::Feather, 7, point(10.0, 0.0), MaskPivot::at(point(0.0, 0.0)));
        let mut scale = MaskModal::starting(MaskModalKind::Scale, 8, point(10.0, 0.0), MaskPivot::at(point(0.0, 0.0)));

        for modal in [&mut feather, &mut scale] {
            modal.step_to(point(20.0, 0.0), &mask_at);
        }

        assert!(matches!(
            feather.step_to(point(40.0, 0.0), &mask_at),
            Some(MaskAction::Transform { feather: Some(4.0), scale: None, gesture: Some(7), .. })
        ));
        assert!(matches!(
            scale.step_to(point(40.0, 0.0), &mask_at),
            Some(MaskAction::Transform { feather: None, scale: Some([2.0, 2.0]), gesture: Some(8), .. })
        ));
        assert!(feather.step_to(point(40.0, 0.0), &mask_at).is_none());
    }
}
