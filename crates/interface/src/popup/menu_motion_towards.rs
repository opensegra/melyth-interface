use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub const TOWARDS_MARGIN_POINTS: f32 = 20.0;
pub const TOWARDS_WIGGLE_ROOM_POINTS: f32 = 64.0;
pub const TOWARDS_SECONDS: f64 = 1.0;
pub const TOWARDS_STILL_POINTS: f32 = 4.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionTowards {
    from: RegionPoint,
    since_seconds: f64,
    heading_towards: bool,
}

fn side_of(from: RegionPoint, to: RegionPoint, point: RegionPoint) -> f32 {
    (to.x - from.x) * (point.y - from.y) - (to.y - from.y) * (point.x - from.x)
}

fn is_in_triangle(point: RegionPoint, first: RegionPoint, second: RegionPoint, third: RegionPoint) -> bool {
    let one = side_of(first, second, point);
    let two = side_of(second, third, point);
    let three = side_of(third, first, point);

    (one >= 0.0 && two >= 0.0 && three >= 0.0) || (one <= 0.0 && two <= 0.0 && three <= 0.0)
}

fn widened_from(from: RegionPoint, rect: PointRect) -> RegionPoint {
    let centre_x = rect.x + rect.width * 0.5;
    let centre_y = rect.y + rect.height * 0.5;
    let away_x = from.x - centre_x;
    let away_y = from.y - centre_y;
    let length = (away_x * away_x + away_y * away_y).sqrt();

    if length <= 0.0 {
        return from;
    }

    RegionPoint {
        x: from.x + away_x / length * TOWARDS_WIGGLE_ROOM_POINTS,
        y: from.y + away_y / length * TOWARDS_WIGGLE_ROOM_POINTS,
    }
}

impl MotionTowards {
    pub fn started_at(point: RegionPoint, now_seconds: f64) -> Self {
        Self { from: point, since_seconds: now_seconds, heading_towards: true }
    }

    pub fn is_heading_towards(self) -> bool {
        self.heading_towards
    }

    pub fn checked_against(
        mut self,
        rect: PointRect,
        point: RegionPoint,
        now_seconds: f64,
        with_wiggle_room: bool,
    ) -> Self {
        if !self.heading_towards {
            return self;
        }

        let away_x = point.x - self.from.x;
        let away_y = point.y - self.from.y;
        let travelled_points_squared = away_x * away_x + away_y * away_y;
        if travelled_points_squared < TOWARDS_STILL_POINTS * TOWARDS_STILL_POINTS {
            return self;
        }

        let margin = TOWARDS_MARGIN_POINTS;
        let corners = [
            RegionPoint { x: rect.x - margin, y: rect.y - margin },
            RegionPoint { x: rect.max_x() + margin, y: rect.y - margin },
            RegionPoint { x: rect.max_x() + margin, y: rect.max_y() + margin },
            RegionPoint { x: rect.x - margin, y: rect.max_y() + margin },
        ];
        let from = if with_wiggle_room { widened_from(self.from, rect) } else { self.from };
        let closer = (0..corners.len())
            .any(|corner| is_in_triangle(point, from, corners[corner], corners[(corner + 1) % corners.len()]));

        self.heading_towards = closer && now_seconds - self.since_seconds <= TOWARDS_SECONDS;

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AWAY_RECT: PointRect = PointRect { x: 200.0, y: 200.0, width: 100.0, height: 100.0 };

    #[test]
    fn a_step_inside_the_reference_s_four_point_radius_keeps_the_heading() {
        let start = RegionPoint { x: 0.0, y: 0.0 };
        let still = MotionTowards::started_at(start, 0.0).checked_against(
            AWAY_RECT,
            RegionPoint { x: -3.0, y: -2.0 },
            0.1,
            false,
        );
        let moved = MotionTowards::started_at(start, 0.0).checked_against(
            AWAY_RECT,
            RegionPoint { x: -4.0, y: -4.0 },
            0.1,
            false,
        );

        assert!(
            still.is_heading_towards(),
            "len_squared_v2v2(oldp, newp) < 4 * 4 keeps dotowards \
             (blender/source/blender/editors/interface/interface_handlers.cc:11098-11102); a three-and-two step is \
             3.61 points away, inside the radius, though it sums to five"
        );
        assert!(
            !moved.is_heading_towards(),
            "a step past the radius away from the rect clears dotowards \
             (blender/source/blender/editors/interface/interface_handlers.cc:11098-11120)"
        );
    }

    #[test]
    fn a_step_towards_the_rect_keeps_the_heading_however_far_it_travels() {
        let heading = MotionTowards::started_at(RegionPoint { x: 0.0, y: 0.0 }, 0.0).checked_against(
            AWAY_RECT,
            RegionPoint { x: 100.0, y: 100.0 },
            0.5,
            false,
        );

        assert!(heading.is_heading_towards());
    }
}
