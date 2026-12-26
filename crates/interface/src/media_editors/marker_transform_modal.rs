use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_clip::clip_action_choices::ClipMarkerTransform;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::mask_overlay::mask_pivot::MaskPivot;
use crate::mask_overlay::mask_transform_modal::MaskModalKind;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasSpot {
    pub point: RegionPoint,
    pub position: [f32; 2],
}

#[derive(Clone, Debug, PartialEq)]
pub struct MarkerModal {
    pub gesture: u64,
    pub speed_curves: bool,
    kind: MaskModalKind,
    start: CanvasSpot,
    pivot: MaskPivot,
    alternative: bool,
    axis: Option<usize>,
    sent: Option<ClipMarkerTransform>,
}

fn angle_from(pivot: RegionPoint, point: RegionPoint) -> f32 {
    (pivot.y - point.y).atan2(point.x - pivot.x)
}

impl MarkerModal {
    pub fn starting(
        kind: MaskModalKind,
        (gesture, speed_curves): (u64, bool),
        start: CanvasSpot,
        pivot: MaskPivot,
    ) -> Self {
        Self { gesture, speed_curves, kind, start, pivot, alternative: false, axis: None, sent: None }
    }

    pub fn press_key(&mut self, key: &str) -> bool {
        match key {
            "g" => self.choose_kind(MaskModalKind::Move),
            "r" => self.choose_kind(MaskModalKind::Rotate),
            "s" => self.choose_kind(MaskModalKind::Scale),
            "x" => self.lock_axis(0),
            "y" => self.lock_axis(1),
            _ => return false,
        }

        true
    }

    fn choose_kind(&mut self, kind: MaskModalKind) {
        self.alternative = self.kind == kind && kind != MaskModalKind::Rotate && !self.alternative;
        self.kind = kind;
    }

    fn lock_axis(&mut self, axis: usize) {
        self.axis = (self.axis != Some(axis)).then_some(axis);
    }

    pub fn step_to(&mut self, reached: CanvasSpot) -> Option<ClipAction> {
        let transform = self.transform_at(reached);
        let rests = self.sent.is_none() && reached.point == self.start.point;

        if rests || self.sent == Some(transform) {
            return None;
        }

        self.sent = Some(transform);

        Some(ClipAction::TransformMarkers { transform, clip: None, frame: None, gesture: Some(self.gesture) })
    }

    fn along_axis(&self, free: [f32; 2], rest: f32) -> [f32; 2] {
        match self.axis {
            Some(0) => [free[0], rest],
            Some(_) => [rest, free[1]],
            None => free,
        }
    }

    fn transform_at(&self, reached: CanvasSpot) -> ClipMarkerTransform {
        let transform = ClipMarkerTransform {
            pivot: self.pivot.position,
            individual_origins: self.pivot.individual_origins.then_some(true),
            alternative: self.alternative.then_some(true),
            speed_curves: self.speed_curves.then_some(true),
            ..ClipMarkerTransform::default()
        };

        match self.kind {
            MaskModalKind::Rotate => {
                let turned =
                    angle_from(self.pivot.place, reached.point) - angle_from(self.pivot.place, self.start.point);

                ClipMarkerTransform { rotate: Some(turned), ..transform }
            }
            MaskModalKind::Scale => {
                let pivot = self.pivot.place;
                let distance = |point: RegionPoint| (point.x - pivot.x).hypot(point.y - pivot.y);
                let ratio = distance(reached.point) / distance(self.start.point).max(1.0);

                ClipMarkerTransform { scale: Some(self.along_axis([ratio, ratio], 1.0)), ..transform }
            }
            MaskModalKind::Move | MaskModalKind::Feather => {
                let moved =
                    [reached.position[0] - self.start.position[0], reached.position[1] - self.start.position[1]];

                ClipMarkerTransform { translate: Some(self.along_axis(moved, 0.0)), ..transform }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spot(x: f32, y: f32) -> CanvasSpot {
        CanvasSpot { point: RegionPoint { x: x * 100.0, y: (1.0 - y) * 100.0 }, position: [x, y] }
    }

    fn modal(kind: MaskModalKind) -> MarkerModal {
        MarkerModal::starting(kind, (9, false), spot(0.6, 0.5), MaskPivot::at(spot(0.5, 0.5).point))
    }

    fn sent(modal: &mut MarkerModal, reached: CanvasSpot) -> Option<ClipMarkerTransform> {
        match modal.step_to(reached)? {
            ClipAction::TransformMarkers { transform, gesture: Some(9), .. } => Some(transform),
            _ => None,
        }
    }

    #[test]
    fn every_step_is_the_whole_move_from_the_start() {
        let mut moving = modal(MaskModalKind::Move);

        assert_eq!(sent(&mut moving, spot(0.6, 0.5)), None, "a rest sends nothing");
        sent(&mut moving, spot(0.7, 0.5));

        let Some([across, up]) = sent(&mut moving, spot(0.8, 0.6)).and_then(|step| step.translate) else {
            panic!("the second step moves the tracks");
        };

        assert!((across - 0.2).abs() < 1e-6 && (up - 0.1).abs() < 1e-6, "{across} {up}");
    }

    #[test]
    fn an_axis_key_locks_the_move_and_scale_to_one_side() {
        let mut moving = modal(MaskModalKind::Move);
        let mut scaling = modal(MaskModalKind::Scale);

        assert!(moving.press_key("x") && scaling.press_key("y"));

        let moved = sent(&mut moving, spot(0.8, 0.9)).and_then(|step| step.translate);
        let scaled = sent(&mut scaling, spot(0.7, 0.5)).and_then(|step| step.scale);

        assert!(moved.is_some_and(|[across, up]| (across - 0.2).abs() < 1e-6 && up == 0.0), "{moved:?}");
        assert!(scaled.is_some_and(|[across, up]| across == 1.0 && (up - 2.0).abs() < 1e-3), "{scaled:?}");
    }

    #[test]
    fn the_same_key_again_takes_the_other_form_and_another_key_changes_the_kind() {
        let mut held = modal(MaskModalKind::Move);

        assert!(held.press_key("g"));
        assert_eq!(sent(&mut held, spot(0.7, 0.5)).and_then(|step| step.alternative), Some(true));
        assert!(held.press_key("s"));

        let scaled = sent(&mut held, spot(0.7, 0.5));

        assert!(scaled.is_some_and(|step| step.scale.is_some() && step.alternative.is_none()), "{scaled:?}");
    }
}
