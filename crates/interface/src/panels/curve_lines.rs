use melyth_action_values::curve_mapping::tables::table::curve_table;
use melyth_action_values::curve_mapping::tables::{CurveMap, CurveMapping};
use melyth_action_values::curves::profile::calculate_point_handles::CurveProfile;
use melyth_interface_draw::layout_tree::CurvePoints;

const GROUND_MARGIN: f32 = 1.0;

pub fn mapping_points(mapping: &CurveMapping, map: &CurveMap) -> CurvePoints {
    let table = curve_table(mapping, map);
    let view = mapping.view;
    let mut line: Vec<[f32; 2]> = table.points.iter().map(|point| point.to_array()).collect();

    if let (Some(first), Some(last)) = (table.points.first(), table.points.last()) {
        let (before, after) = if mapping.extrapolates {
            ((*first + table.extend_in).to_array(), (*last - table.extend_out).to_array())
        } else {
            ([view.x_min.min(first.x), first.y], [view.x_max.max(last.x), last.y])
        };

        line.insert(0, before);
        line.push(after);
    }

    let floor = view.y_min - GROUND_MARGIN;
    let ground = match (line.first(), line.last()) {
        (Some(first), Some(last)) => vec![[last[0], floor], [first[0], floor]],
        _ => Vec::new(),
    };
    let clip = mapping.clip;

    CurvePoints {
        points: map.points.iter().map(|point| [point.x, point.y]).collect(),
        selected: map.points.iter().map(|point| point.selected).collect(),
        active: map.points.iter().position(|point| point.active),
        line,
        ground,
        limits: mapping.clips.then_some([clip.x_min, clip.y_min, clip.x_max, clip.y_max]),
        spans_hues: mapping.wraps,
    }
}

pub fn profile_points(profile: &CurveProfile) -> CurvePoints {
    let [x_min, _, y_min, _] = profile.view;
    let (left, bottom) = (x_min - GROUND_MARGIN, y_min - GROUND_MARGIN);
    let ground = match (x_min < 0.0, y_min < 0.0) {
        (true, true) => vec![[left, 1.0], [left, bottom], [1.0, bottom]],
        (true, false) => vec![[left, 1.0], [left, -GROUND_MARGIN]],
        (false, true) => vec![[-GROUND_MARGIN, bottom], [1.0, bottom]],
        (false, false) => vec![[-GROUND_MARGIN, -GROUND_MARGIN]],
    };

    CurvePoints {
        points: profile.points.iter().map(|point| point.position.to_array()).collect(),
        selected: profile.points.iter().map(|point| point.select).collect(),
        line: profile.table().iter().map(|sample| sample.to_array()).collect(),
        ground,
        ..CurvePoints::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bent_curve_is_drawn_through_its_table_and_reaches_both_edges() {
        let mut mapping = CurveMapping::default();

        if mapping.curves.is_empty() {
            mapping.curves.push(CurveMap::default());
        }

        let map = mapping.curves[0].clone();
        let drawn = mapping_points(&mapping, &map);

        assert_eq!(drawn.points.len(), map.points.len());
        assert!(drawn.line.len() > drawn.points.len());
        assert_eq!(drawn.ground.len(), 2);
        assert_eq!(drawn.limits.is_some(), mapping.clips);
    }

    #[test]
    fn a_profile_ends_at_the_upper_left_and_is_filled_to_the_corner() {
        let drawn = profile_points(&CurveProfile::default());

        assert_eq!(drawn.line.last(), Some(&[0.0, 1.0]));
        assert!(!drawn.ground.is_empty());
        assert_eq!(drawn.limits, None);
    }
}
