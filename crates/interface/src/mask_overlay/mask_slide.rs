use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::mask::mask_action::MaskAction;

use crate::hit_path::region_event::KeyModifiers;

const ACCURATE_FACTOR: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskSlideKind {
    Point,
    SplineCurvature,
    AddedVertex,
    AddedFeatherVertex,
    Duplicate,
}

impl MaskSlideKind {
    pub fn of_operator(operator: OperatorId) -> Option<Self> {
        match operator {
            OperatorId::MASK_SLIDE_POINT => Some(Self::Point),
            OperatorId::MASK_SLIDE_SPLINE_CURVATURE => Some(Self::SplineCurvature),
            OperatorId::MASK_ADD_VERTEX_SLIDE => Some(Self::AddedVertex),
            OperatorId::MASK_ADD_FEATHER_VERTEX_SLIDE => Some(Self::AddedFeatherVertex),
            OperatorId::MASK_DUPLICATE_MOVE => Some(Self::Duplicate),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct MaskSlide {
    pub gesture: u64,
    kind: MaskSlideKind,
    start: [f32; 2],
    last: [f32; 2],
    travelled: [f32; 2],
    reads_shift: bool,
    held_option: bool,
}

impl MaskSlide {
    pub fn starting(kind: MaskSlideKind, gesture: u64, start: [f32; 2]) -> Self {
        Self {
            gesture,
            kind,
            start,
            last: start,
            travelled: [0.0, 0.0],
            reads_shift: kind != MaskSlideKind::AddedFeatherVertex,
            held_option: false,
        }
    }

    pub fn first_action(&self) -> MaskAction {
        self.action_to(None)
    }

    pub fn step_to(&mut self, position: [f32; 2], modifiers: KeyModifiers) -> Option<MaskAction> {
        self.reads_shift |= !modifiers.shift;

        let slowed = if modifiers.shift && self.reads_shift { ACCURATE_FACTOR } else { 1.0 };
        let moved = [position[0] - self.last[0], position[1] - self.last[1]];
        if moved == [0.0, 0.0] && modifiers.option == self.held_option {
            return None;
        }

        self.last = position;
        self.travelled = [self.travelled[0] + slowed * moved[0], self.travelled[1] + slowed * moved[1]];
        self.held_option = modifiers.option;

        Some(self.action_to(Some([self.start[0] + self.travelled[0], self.start[1] + self.travelled[1]])))
    }

    fn action_to(&self, to: Option<[f32; 2]>) -> MaskAction {
        let location = Some(self.start);
        let gesture = Some(self.gesture);

        match self.kind {
            MaskSlideKind::Point => MaskAction::SlidePoint {
                location,
                to,
                slide_feather: None,
                is_new_point: None,
                curvature_only: Some(self.held_option),
                overall_feather: Some(self.held_option),
                accurate: None,
                gesture,
            },
            MaskSlideKind::SplineCurvature => {
                MaskAction::SlideSplineCurvature { location, to, accurate: None, gesture }
            }
            MaskSlideKind::AddedVertex => MaskAction::AddVertexSlide { location, to, gesture },
            MaskSlideKind::AddedFeatherVertex => MaskAction::AddFeatherVertexSlide { location, to, gesture },
            MaskSlideKind::Duplicate => MaskAction::DuplicateMove { offset: to.map(|_| self.travelled), gesture },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn target_of(action: Option<MaskAction>) -> Option<[f32; 2]> {
        match action? {
            MaskAction::SlidePoint { to, .. } | MaskAction::AddFeatherVertexSlide { to, .. } => to,
            _ => None,
        }
    }

    #[test]
    fn shift_slows_only_the_travel_made_while_it_is_held() {
        let mut slide = MaskSlide::starting(MaskSlideKind::Point, 7, [0.0, 0.0]);
        let shifted = KeyModifiers { shift: true, ..KeyModifiers::default() };

        assert_eq!(target_of(slide.step_to([0.5, 0.0], KeyModifiers::default())), Some([0.5, 0.0]));

        let slowed = target_of(slide.step_to([1.0, 0.0], shifted)).unwrap_or_default();

        assert!((slowed[0] - 0.6).abs() < 1e-6, "{slowed:?}");
    }

    #[test]
    fn the_shift_that_adds_a_feather_vertex_does_not_slow_its_slide() {
        let mut slide = MaskSlide::starting(MaskSlideKind::AddedFeatherVertex, 7, [0.0, 0.0]);
        let shifted = KeyModifiers { shift: true, ..KeyModifiers::default() };

        assert_eq!(target_of(slide.step_to([0.5, 0.0], shifted)), Some([0.5, 0.0]));
    }
}
