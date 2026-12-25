use super::glyph_hints::{Dimension, EDGE_ROUND, GlyphHintSegment, GlyphHints, HintPoint, POINT_CONTROL};

#[derive(Clone, Copy)]
struct SegmentExtent {
    min_position: i64,
    max_position: i64,
    min_coordinate: i64,
    max_coordinate: i64,
    min_flags: u16,
    max_flags: u16,
    min_on_coordinate: i64,
    max_on_coordinate: i64,
}

impl SegmentExtent {
    fn empty() -> Self {
        Self {
            min_position: 32000,
            max_position: -32000,
            min_coordinate: 32000,
            max_coordinate: -32000,
            min_flags: 0,
            max_flags: 0,
            min_on_coordinate: 32000,
            max_on_coordinate: -32000,
        }
    }

    fn starting_at(point: &HintPoint) -> Self {
        let (min_on_coordinate, max_on_coordinate) =
            if point.flags & POINT_CONTROL != 0 { (32000, -32000) } else { (point.scratch_v, point.scratch_v) };

        Self {
            min_position: point.scratch_u,
            max_position: point.scratch_u,
            min_coordinate: point.scratch_v,
            max_coordinate: point.scratch_v,
            min_flags: point.flags,
            max_flags: point.flags,
            min_on_coordinate,
            max_on_coordinate,
        }
    }

    fn include(&mut self, point: &HintPoint) {
        self.min_position = self.min_position.min(point.scratch_u);
        self.max_position = self.max_position.max(point.scratch_u);
        if point.scratch_v < self.min_coordinate {
            self.min_coordinate = point.scratch_v;
            self.min_flags = point.flags;
        }
        if point.scratch_v > self.max_coordinate {
            self.max_coordinate = point.scratch_v;
            self.max_flags = point.flags;
        }
        if point.flags & POINT_CONTROL == 0 {
            self.min_on_coordinate = self.min_on_coordinate.min(point.scratch_v);
            self.max_on_coordinate = self.max_on_coordinate.max(point.scratch_v);
        }
    }

    fn is_round(&self, flat_threshold: i64) -> bool {
        (self.min_flags | self.max_flags) & POINT_CONTROL != 0
            && (self.max_on_coordinate - self.min_on_coordinate) < flat_threshold
    }

    fn store_position(&self, segment: &mut GlyphHintSegment) {
        segment.position = ((self.min_position + self.max_position) >> 1) as i16;
        segment.delta = ((self.max_position - self.min_position) >> 1) as i16;
    }

    fn store_coordinates(&self, segment: &mut GlyphHintSegment) {
        segment.min_coordinate = self.min_coordinate as i16;
        segment.max_coordinate = self.max_coordinate as i16;
        segment.height = segment.max_coordinate.wrapping_sub(segment.min_coordinate);
    }

    fn merge_previous(&mut self, previous: &Self) {
        if previous.min_position < self.min_position {
            self.min_position = previous.min_position;
        }
        if previous.max_position > self.max_position {
            self.max_position = previous.max_position;
        }
    }
}

struct ContourSegmentState {
    extent: SegmentExtent,
    previous_segment: Option<usize>,
    previous_extent: SegmentExtent,
}

impl ContourSegmentState {
    fn record_new(&mut self, segment: &mut GlyphHintSegment, point: usize, flat_threshold: i64) {
        segment.last = point;
        self.extent.store_position(segment);
        if self.extent.is_round(flat_threshold) {
            segment.flags |= EDGE_ROUND;
        }

        self.extent.store_coordinates(segment);
    }

    fn close(
        &mut self,
        segments: &mut Vec<GlyphHintSegment>,
        points: &[HintPoint],
        current: usize,
        point: usize,
        flat_threshold: i64,
    ) {
        let merge_target = self.previous_segment.filter(|&previous| segments[current].first == segments[previous].last);
        let Some(previous) = merge_target else {
            self.record_new(&mut segments[current], point, flat_threshold);
            self.previous_segment = Some(current);
            self.previous_extent = self.extent;

            return;
        };

        if points[segments[previous].last].in_direction == points[point].in_direction {
            let earlier = self.previous_extent;
            let extent = &mut self.extent;

            extent.merge_previous(&earlier);
            if earlier.min_coordinate < extent.min_coordinate {
                extent.min_coordinate = earlier.min_coordinate;
                extent.min_flags = earlier.min_flags;
            }
            if earlier.max_coordinate > extent.max_coordinate {
                extent.max_coordinate = earlier.max_coordinate;
                extent.max_flags = earlier.max_flags;
            }
            if earlier.min_on_coordinate < extent.min_on_coordinate {
                extent.min_on_coordinate = earlier.min_on_coordinate;
            }
            if earlier.max_on_coordinate > extent.max_on_coordinate {
                extent.max_on_coordinate = earlier.max_on_coordinate;
            }

            let segment = &mut segments[previous];

            segment.last = point;
            extent.store_position(segment);
            if extent.is_round(flat_threshold) {
                segment.flags |= EDGE_ROUND;
            } else {
                segment.flags &= !EDGE_ROUND;
            }

            extent.store_coordinates(segment);
        } else if (self.previous_extent.max_coordinate - self.previous_extent.min_coordinate).abs()
            > (self.extent.max_coordinate - self.extent.min_coordinate).abs()
        {
            let earlier = &mut self.previous_extent;

            if self.extent.min_position < earlier.min_position {
                earlier.min_position = self.extent.min_position;
            }
            if self.extent.max_position > earlier.max_position {
                earlier.max_position = self.extent.max_position;
            }

            let segment = &mut segments[previous];

            segment.last = point;
            earlier.store_position(segment);
        } else {
            let earlier = self.previous_extent;

            self.extent.merge_previous(&earlier);
            self.record_new(&mut segments[current], point, flat_threshold);
            segments[previous] = segments[current];
            self.previous_extent = self.extent;
        }

        segments.pop();
    }
}

pub fn compute_segments(hints: &mut GlyphHints, dimension: Dimension, units_per_em: i64) {
    let flat_threshold = units_per_em / 14;
    let GlyphHints { points, contour_starts, axes, .. } = hints;
    let axis = &mut axes[dimension.index()];
    let major_direction = axis.major_direction.abs();
    let mut segment_direction = major_direction;

    axis.segments.clear();
    for point in points.iter_mut() {
        (point.scratch_u, point.scratch_v) = match dimension {
            Dimension::Horizontal => (i64::from(point.font_x), i64::from(point.font_y)),
            Dimension::Vertical => (i64::from(point.font_y), i64::from(point.font_x)),
        };
    }

    for &contour_start in contour_starts.iter() {
        let mut point = contour_start;
        let mut last = points[point].previous;
        let mut state = ContourSegmentState {
            extent: SegmentExtent::empty(),
            previous_segment: None,
            previous_extent: SegmentExtent::empty(),
        };
        let mut open_segment: Option<usize> = None;

        if points[last].out_direction.abs() == major_direction && points[point].out_direction.abs() == major_direction {
            last = point;
            loop {
                point = points[point].previous;
                if points[point].out_direction.abs() != major_direction {
                    point = points[point].next;
                    break;
                }
                if point == last {
                    break;
                }
            }
        }

        last = point;

        let mut passed = false;

        loop {
            if let Some(current) = open_segment {
                state.extent.include(&points[point]);
                if points[point].out_direction != segment_direction || point == last {
                    state.close(&mut axis.segments, points, current, point, flat_threshold);
                    open_segment = None;
                }
            }
            if point == last {
                if passed {
                    break;
                }

                passed = true;
            }

            let is_single_point = point == points[point].previous;

            if open_segment.is_none() && (points[point].out_direction.abs() == major_direction || is_single_point) {
                if axis.segments.len() > 1000 {
                    axis.segments.clear();
                    return;
                }

                segment_direction = points[point].out_direction;
                axis.segments.push(GlyphHintSegment::starting_at(point, segment_direction));

                let current = axis.segments.len() - 1;

                state.extent = SegmentExtent::starting_at(&points[point]);
                open_segment = Some(current);

                if is_single_point {
                    let segment = &mut axis.segments[current];

                    segment.position = state.extent.min_position as i16;
                    if points[point].flags & POINT_CONTROL != 0 {
                        segment.flags |= EDGE_ROUND;
                    }

                    segment.min_coordinate = points[point].scratch_v as i16;
                    segment.max_coordinate = points[point].scratch_v as i16;
                    segment.height = 0;
                    open_segment = None;
                }
            }

            point = points[point].next;
        }
    }

    for segment in axis.segments.iter_mut() {
        let first_v = points[segment.first].scratch_v;
        let last_v = points[segment.last].scratch_v;
        let before_first_v = points[points[segment.first].previous].scratch_v;
        let after_last_v = points[points[segment.last].next].scratch_v;

        if first_v < last_v {
            if before_first_v < first_v {
                segment.height = (i64::from(segment.height) + ((first_v - before_first_v) >> 1)) as i16;
            }
            if after_last_v > last_v {
                segment.height = (i64::from(segment.height) + ((after_last_v - last_v) >> 1)) as i16;
            }
        } else {
            if before_first_v > first_v {
                segment.height = (i64::from(segment.height) + ((before_first_v - first_v) >> 1)) as i16;
            }
            if after_last_v < last_v {
                segment.height = (i64::from(segment.height) + ((last_v - after_last_v) >> 1)) as i16;
            }
        }
    }
}

pub fn scale_by_units_per_em(font_units: i64, units_per_em: i64) -> i64 {
    font_units * units_per_em / 2048
}

pub fn link_segments(hints: &mut GlyphHints, dimension: Dimension, stem_widths: &[i64], units_per_em: i64) {
    let axis = &mut hints.axes[dimension.index()];
    let max_width = stem_widths.last().copied().unwrap_or(0);
    let len_threshold = scale_by_units_per_em(8, units_per_em).max(1);
    let len_score = scale_by_units_per_em(6000, units_per_em);
    let dist_score = 3000;
    let segment_count = axis.segments.len();

    for first in 0..segment_count {
        if axis.segments[first].direction != axis.major_direction {
            continue;
        }

        for second in 0..segment_count {
            let one = axis.segments[first];
            let two = axis.segments[second];
            let position_one = i64::from(one.position);
            let position_two = i64::from(two.position);
            if one.direction + two.direction != 0 || position_two <= position_one {
                continue;
            }

            let min = i64::from(one.min_coordinate).max(i64::from(two.min_coordinate));
            let max = i64::from(one.max_coordinate).min(i64::from(two.max_coordinate));
            let len = max - min;
            if len < len_threshold {
                continue;
            }

            let dist = position_two - position_one;
            let dist_demerit = if max_width != 0 {
                let delta = (dist << 10) / max_width - (1 << 10);
                if delta > 10000 {
                    32000
                } else if delta > 0 {
                    delta * delta / dist_score
                } else {
                    0
                }
            } else {
                dist
            };
            let score = dist_demerit + len_score / len;

            if score < axis.segments[first].score {
                axis.segments[first].score = score;
                axis.segments[first].link = Some(second);
            }
            if score < axis.segments[second].score {
                axis.segments[second].score = score;
                axis.segments[second].link = Some(first);
            }
        }
    }

    for first in 0..segment_count {
        let Some(second) = axis.segments[first].link else { continue };
        if axis.segments[second].link != Some(first) {
            axis.segments[first].link = None;
            axis.segments[first].serif = axis.segments[second].link;
        }
    }
}
