use melyth_screen_values::screen_geometry::area_frame::{AreaFrame, rect_of};
use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(
    description = "The line a toggle drag locks to once it crosses two toggles: a row at a height, or a column at an x position."
)]
pub enum LockedAxis {
    Row { y: f64 },
    Column { x: f64 },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[schemars(
    description = "A drag across toggles that sets each crossed toggle to one state: the state, the toggles crossed in order, the axis it locked to and its last point."
)]
pub struct ToggleDragPath {
    pub target_state: bool,
    pub visited: Vec<i64>,
    pub locked_axis: Option<LockedAxis>,
    pub last: ScreenPoint,
}

impl ToggleDragPath {
    pub fn new(first: i64, target_state: bool, press_point: ScreenPoint) -> Self {
        ToggleDragPath { target_state, visited: vec![first], locked_axis: None, last: press_point }
    }

    pub fn crossed(&mut self, point: ScreenPoint, frames: &[AreaFrame]) -> Vec<i64> {
        let locked = self.locking(point);
        let mut reached: Vec<(i64, ScreenRect)> = frames
            .iter()
            .filter(|frame| !self.visited.contains(&frame.area) && segment_crosses(self.last, locked, frame.rect))
            .map(|frame| (frame.area, frame.rect))
            .collect();

        reached.sort_by(|lhs, rhs| distance(self.last, lhs.1).total_cmp(&distance(self.last, rhs.1)));

        let reached: Vec<i64> = reached.into_iter().map(|(identifier, _)| identifier).collect();

        self.visited.extend(&reached);
        self.last = locked;

        if self.locked_axis.is_none() && self.visited.len() >= 2 {
            let first = self.visited.first().and_then(|identifier| rect_of(frames, *identifier));
            let second = self.visited.get(1).and_then(|identifier| rect_of(frames, *identifier));

            if let (Some(first), Some(second)) = (first, second) {
                self.locked_axis = axis_between(first, second);
            }
        }

        reached
    }

    fn locking(&self, point: ScreenPoint) -> ScreenPoint {
        match self.locked_axis {
            Some(LockedAxis::Row { y }) => ScreenPoint::new(point.x, y),
            Some(LockedAxis::Column { x }) => ScreenPoint::new(x, point.y),
            None => point,
        }
    }
}

fn rect_width(frame: ScreenRect) -> f64 {
    frame.max_x() - frame.min_x()
}

fn rect_height(frame: ScreenRect) -> f64 {
    frame.max_y() - frame.min_y()
}

fn axis_between(first: ScreenRect, second: ScreenRect) -> Option<LockedAxis> {
    if (first.mid_y() - second.mid_y()).abs() < rect_height(first).min(rect_height(second)) / 2.0 {
        return Some(LockedAxis::Row { y: first.mid_y() });
    }

    if (first.mid_x() - second.mid_x()).abs() < rect_width(first).min(rect_width(second)) / 2.0 {
        return Some(LockedAxis::Column { x: first.mid_x() });
    }

    None
}

fn distance(point: ScreenPoint, frame: ScreenRect) -> f64 {
    (frame.mid_x() - point.x).hypot(frame.mid_y() - point.y)
}

fn segment_crosses(start: ScreenPoint, end: ScreenPoint, frame: ScreenRect) -> bool {
    let delta_x = end.x - start.x;
    let delta_y = end.y - start.y;
    let mut entry = 0.0_f64;
    let mut exit = 1.0_f64;

    for (along, room) in [
        (-delta_x, start.x - frame.min_x()),
        (delta_x, frame.max_x() - start.x),
        (-delta_y, start.y - frame.min_y()),
        (delta_y, frame.max_y() - start.y),
    ] {
        if along == 0.0 {
            if room < 0.0 {
                return false;
            }

            continue;
        }

        let crossing = room / along;

        if along < 0.0 {
            entry = entry.max(crossing);
        } else {
            exit = exit.min(crossing);
        }

        if entry > exit {
            return false;
        }
    }

    true
}
