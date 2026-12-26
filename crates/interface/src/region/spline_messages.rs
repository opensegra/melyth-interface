use melyth_action_values::io::export::property::PropertyValue;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::region::strip_tab_reading::read_property;

const TOO_FEW_POINTS: &str = "At least two points required";
const FEWER_POINTS_THAN_ORDER: &str = "Must have more control points than Order";
const NURBS_TYPE: &str = "NURBS";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SplineDirection {
    U,
    V,
}

impl SplineDirection {
    fn letter(self) -> char {
        match self {
            SplineDirection::U => 'U',
            SplineDirection::V => 'V',
        }
    }

    fn suffix(self) -> char {
        self.letter().to_ascii_lowercase()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct DirectionSettings {
    points: i64,
    order: i64,
    is_cyclic: bool,
    is_bezier: bool,
    reaches_ends: bool,
}

impl DirectionSettings {
    fn points_needed_for_bezier(self) -> i64 {
        if !self.is_bezier {
            return 0;
        }

        let segment = (self.order - 1).max(1);

        match self.points % segment {
            remainder if self.is_cyclic && remainder > 0 => segment - remainder,
            _ if !self.is_cyclic && !self.reaches_ends && self.points <= self.order => self.order + 1 - self.points,
            _ => 0,
        }
    }

    fn message(self, direction: SplineDirection, is_surface: bool) -> Option<String> {
        if self.points <= 1 {
            return (direction == SplineDirection::U).then(|| TOO_FEW_POINTS.to_owned());
        }
        if self.points < self.order {
            return Some(FEWER_POINTS_THAN_ORDER.to_owned());
        }

        match self.points_needed_for_bezier() {
            0 => None,
            needed if is_surface => Some(format!("{needed} more {} row(s) needed for Bézier", direction.letter())),
            needed => Some(format!("{needed} more point(s) needed for Bézier")),
        }
    }
}

fn whole_of(engine: &dyn SnapshotReads, path: &str) -> i64 {
    match read_property(engine, path) {
        Some(PropertyValue::Int(number)) => number,
        _ => 0,
    }
}

fn flag_of(engine: &dyn SnapshotReads, path: &str) -> bool {
    read_property(engine, path).and_then(|found| found.as_boolean()).unwrap_or(false)
}

fn settings_of(engine: &dyn SnapshotReads, spline: &str, direction: SplineDirection) -> DirectionSettings {
    let suffix = direction.suffix();

    DirectionSettings {
        points: whole_of(engine, &format!("{spline}.point_count_{suffix}")),
        order: whole_of(engine, &format!("{spline}.order_{suffix}")),
        is_cyclic: flag_of(engine, &format!("{spline}.use_cyclic_{suffix}")),
        is_bezier: flag_of(engine, &format!("{spline}.use_bezier_{suffix}")),
        reaches_ends: flag_of(engine, &format!("{spline}.use_endpoint_{suffix}")),
    }
}

fn messages_of(along_u: DirectionSettings, along_v: DirectionSettings) -> Vec<String> {
    let is_surface = along_v.points > 1;

    [(SplineDirection::U, along_u), (SplineDirection::V, along_v)]
        .into_iter()
        .filter_map(|(direction, settings)| settings.message(direction, is_surface))
        .collect()
}

pub fn spline_messages(engine: &dyn SnapshotReads, spline: &str) -> Vec<String> {
    let kind = read_property(engine, &format!("{spline}.type"));

    if kind.as_ref().and_then(PropertyValue::as_text) != Some(NURBS_TYPE) {
        return Vec::new();
    }

    messages_of(settings_of(engine, spline, SplineDirection::U), settings_of(engine, spline, SplineDirection::V))
}

#[cfg(test)]
mod tests {
    use super::*;

    const CURVE_V: DirectionSettings =
        DirectionSettings { points: 1, order: 1, is_cyclic: false, is_bezier: false, reaches_ends: false };

    fn along(points: i64, order: i64) -> DirectionSettings {
        DirectionSettings { points, order, ..DirectionSettings::default() }
    }

    #[test]
    fn a_curve_names_what_its_points_lack_and_never_speaks_of_its_missing_v_direction() {
        assert_eq!(messages_of(along(1, 4), CURVE_V), [TOO_FEW_POINTS]);
        assert_eq!(messages_of(along(3, 4), CURVE_V), [FEWER_POINTS_THAN_ORDER]);
        assert!(messages_of(along(4, 4), CURVE_V).is_empty());
    }

    #[test]
    fn a_bezier_knot_curve_counts_the_points_it_still_needs() {
        let open = DirectionSettings { is_bezier: true, ..along(4, 4) };
        let closed = DirectionSettings { is_cyclic: true, ..DirectionSettings { points: 8, ..open } };
        let ended = DirectionSettings { reaches_ends: true, ..open };

        assert_eq!(messages_of(open, CURVE_V), ["1 more point(s) needed for Bézier"]);
        assert_eq!(messages_of(closed, CURVE_V), ["1 more point(s) needed for Bézier"]);
        assert!(messages_of(ended, CURVE_V).is_empty());
    }

    #[test]
    fn a_surface_names_the_direction_that_lacks_rows() {
        let short = DirectionSettings { is_bezier: true, ..along(4, 4) };

        assert_eq!(messages_of(along(4, 4), short), ["1 more V row(s) needed for Bézier"]);
    }
}
