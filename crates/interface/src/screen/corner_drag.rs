use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::region_event::KeyModifiers;
use crate::screen::screen_area_tree::{SMALLEST_AREA_POINTS, SplitDirection};

pub const WIDGET_UNIT_POINTS: f32 = 20.0;

pub const SPLIT_THRESHOLD_POINTS: f32 = 1.2 * WIDGET_UNIT_POINTS;

pub const JOIN_THRESHOLD_POINTS: f32 = 0.6 * WIDGET_UNIT_POINTS;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CornerDrag {
    pub area: i64,
    pub start: RegionPoint,
    pub modifiers: KeyModifiers,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerAction {
    Split(SplitDirection),
    Join { removed: i64 },
    Swap { other: i64 },
    DuplicateIntoWindow,
}

pub fn corner_action_of(drag: &CornerDrag, point: RegionPoint, over: Option<i64>) -> Option<CornerAction> {
    let across = (point.x - drag.start.x).abs();
    let along = (point.y - drag.start.y).abs();
    let moved = across.max(along);

    if drag.modifiers.shift {
        return Some(CornerAction::DuplicateIntoWindow);
    }

    let over = over?;

    if drag.modifiers.control {
        return (over != drag.area).then_some(CornerAction::Swap { other: over });
    }
    if over == drag.area {
        let direction = if across >= along { SplitDirection::SideBySide } else { SplitDirection::Stacked };

        return (moved > SPLIT_THRESHOLD_POINTS).then_some(CornerAction::Split(direction));
    }

    (moved > JOIN_THRESHOLD_POINTS).then_some(CornerAction::Join { removed: over })
}

pub fn split_fraction_at(frame: PointRect, direction: SplitDirection, point: RegionPoint) -> Option<f32> {
    let (start, length, along) = match direction {
        SplitDirection::SideBySide => (frame.x, frame.width, point.x),
        SplitDirection::Stacked => (frame.y, frame.height, point.y),
    };
    let first = along - start;

    if first < SMALLEST_AREA_POINTS || length - first < SMALLEST_AREA_POINTS {
        return None;
    }

    Some(first / length)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drag_from(area: i64, modifiers: KeyModifiers) -> CornerDrag {
        CornerDrag { area, start: RegionPoint { x: 100.0, y: 100.0 }, modifiers }
    }

    #[test]
    fn a_drag_inside_its_own_area_splits_across_the_dominant_direction() {
        let drag = drag_from(1, KeyModifiers::default());

        assert_eq!(
            corner_action_of(&drag, RegionPoint { x: 160.0, y: 110.0 }, Some(1)),
            Some(CornerAction::Split(SplitDirection::SideBySide))
        );
        assert_eq!(
            corner_action_of(&drag, RegionPoint { x: 105.0, y: 170.0 }, Some(1)),
            Some(CornerAction::Split(SplitDirection::Stacked))
        );
        assert_eq!(
            corner_action_of(&drag, RegionPoint { x: 110.0, y: 100.0 }, Some(1)),
            None,
            "under the reference's split threshold of 1.2 widget units"
        );
    }

    #[test]
    fn a_drag_into_a_neighbour_joins_and_with_control_swaps() {
        let plain = drag_from(1, KeyModifiers::default());
        let control = drag_from(1, KeyModifiers { control: true, ..KeyModifiers::default() });
        let shift = drag_from(1, KeyModifiers { shift: true, ..KeyModifiers::default() });
        let point = RegionPoint { x: 100.0, y: 140.0 };

        assert_eq!(corner_action_of(&plain, point, Some(2)), Some(CornerAction::Join { removed: 2 }));
        assert_eq!(corner_action_of(&control, point, Some(2)), Some(CornerAction::Swap { other: 2 }));
        assert_eq!(corner_action_of(&shift, point, Some(2)), Some(CornerAction::DuplicateIntoWindow));
        assert_eq!(corner_action_of(&plain, point, None), None, "no area under the pointer");
    }

    #[test]
    fn a_split_leaves_both_parts_at_least_the_smallest_area() {
        let frame = PointRect::new(0.0, 0.0, 400.0, 300.0);

        assert_eq!(split_fraction_at(frame, SplitDirection::SideBySide, RegionPoint { x: 100.0, y: 10.0 }), Some(0.25));
        assert_eq!(split_fraction_at(frame, SplitDirection::SideBySide, RegionPoint { x: 10.0, y: 10.0 }), None);
        assert_eq!(split_fraction_at(frame, SplitDirection::Stacked, RegionPoint { x: 10.0, y: 290.0 }), None);
    }
}
