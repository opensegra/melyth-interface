use super::cjk_metrics::{CJK_BLUE_ACTIVE, CJK_BLUE_TOP, CjkMetrics};
use super::glyph_hints::{AxisHints, Dimension, EDGE_ROUND, GlyphEdge, GlyphHintSegment, GlyphHints};
use super::latin_edges::link_segments_to_edges;
use super::latin_segments::scale_by_units_per_em;
use crate::glyph_raster::fixed_arithmetic::{divide_fixed, multiply_fixed};

fn axis_scale(hints: &GlyphHints, dimension: Dimension) -> i64 {
    match dimension {
        Dimension::Horizontal => hints.x_scale,
        Dimension::Vertical => hints.y_scale,
    }
}

fn segment_distance(first: &GlyphHintSegment, second: &GlyphHintSegment) -> i64 {
    (i64::from(first.position) - i64::from(second.position)).abs()
}

fn is_closer_link(dist: i64, len: i64, segment: &GlyphHintSegment) -> bool {
    dist * 8 < segment.score * 9 && (dist * 8 < segment.score * 7 || segment.overlap_length < len)
}

fn detach_serifs(axis: &mut AxisHints, dist_threshold: i64) {
    let segment_count = axis.segments.len();
    for first in 0..segment_count {
        let Some(first_link) = axis.segments[first].link else { continue };
        if axis.segments[first_link].link != Some(first)
            || axis.segments[first_link].position <= axis.segments[first].position
            || axis.segments[first].score >= dist_threshold
        {
            continue;
        }

        for second in 0..segment_count {
            if axis.segments[second].position > axis.segments[first].position || first == second {
                continue;
            }
            let Some(second_link) = axis.segments[second].link else { continue };
            if axis.segments[second_link].link != Some(second)
                || axis.segments[second_link].position < axis.segments[first_link].position
            {
                continue;
            }
            if axis.segments[first].position == axis.segments[second].position
                && axis.segments[first_link].position == axis.segments[second_link].position
            {
                continue;
            }

            let first_score = axis.segments[first].score;
            let second_score = axis.segments[second].score;
            if second_score <= first_score || first_score * 4 <= second_score {
                continue;
            }

            if axis.segments[first].overlap_length >= axis.segments[second].overlap_length * 3 {
                for segment in &mut axis.segments {
                    if segment.link == Some(second) {
                        segment.link = None;
                        segment.serif = Some(first_link);
                    } else if segment.link == Some(second_link) {
                        segment.link = None;
                        segment.serif = Some(first);
                    }
                }
            } else {
                axis.segments[first].link = None;
                axis.segments[first_link].link = None;
                break;
            }
        }
    }
}

pub fn link_cjk_segments(hints: &mut GlyphHints, dimension: Dimension, units_per_em: i64) {
    let dist_threshold = divide_fixed(64 * 3, axis_scale(hints, dimension));
    let axis = &mut hints.axes[dimension.index()];
    let major_direction = axis.major_direction;
    let len_threshold = scale_by_units_per_em(8, units_per_em);
    let segment_count = axis.segments.len();

    for first in 0..segment_count {
        if axis.segments[first].direction != major_direction {
            continue;
        }

        for second in 0..segment_count {
            let one = axis.segments[first];
            let two = axis.segments[second];
            if second == first || one.direction + two.direction != 0 {
                continue;
            }

            let dist = i64::from(two.position) - i64::from(one.position);
            if dist < 0 {
                continue;
            }

            let min = i64::from(one.min_coordinate).max(i64::from(two.min_coordinate));
            let max = i64::from(one.max_coordinate).min(i64::from(two.max_coordinate));
            let len = max - min;
            if len < len_threshold {
                continue;
            }
            if is_closer_link(dist, len, &one) {
                let segment = &mut axis.segments[first];

                segment.score = dist;
                segment.overlap_length = len;
                segment.link = Some(second);
            }
            if is_closer_link(dist, len, &axis.segments[second]) {
                let segment = &mut axis.segments[second];

                segment.score = dist;
                segment.overlap_length = len;
                segment.link = Some(first);
            }
        }
    }

    detach_serifs(axis, dist_threshold);

    for first in 0..segment_count {
        let Some(second) = axis.segments[first].link else { continue };
        if axis.segments[second].link != Some(first) {
            axis.segments[first].link = None;
            if axis.segments[second].score < dist_threshold
                || axis.segments[first].score < axis.segments[second].score * 4
            {
                axis.segments[first].serif = axis.segments[second].link;
            }
        }
    }
}

fn can_join_edge(axis: &AxisHints, segment: usize, edge: usize, threshold: i64) -> bool {
    let Some(link) = axis.segments[segment].link else { return true };

    let mut dist = 0;

    for member in axis.segment_ring(edge) {
        if let Some(member_link) = axis.segments[member].link {
            dist = segment_distance(&axis.segments[link], &axis.segments[member_link]);
            if dist >= threshold {
                break;
            }
        }
    }

    dist < threshold
}

pub fn compute_cjk_edges(hints: &mut GlyphHints, dimension: Dimension, edge_distance_threshold_units: i64) {
    let scale = axis_scale(hints, dimension);
    let axis = &mut hints.axes[dimension.index()];

    axis.edges.clear();

    let edge_distance_threshold = if multiply_fixed(edge_distance_threshold_units, scale) > 64 / 4 {
        divide_fixed(64 / 4, scale)
    } else {
        edge_distance_threshold_units
    };

    for segment in 0..axis.segments.len() {
        let current = axis.segments[segment];
        let mut found: Option<usize> = None;
        let mut best = 0xFFFF_i64;

        for edge in 0..axis.edges.len() {
            if axis.edges[edge].direction != current.direction {
                continue;
            }

            let dist = (i64::from(current.position) - i64::from(axis.edges[edge].font_position)).abs();

            if dist < edge_distance_threshold
                && dist < best
                && can_join_edge(axis, segment, edge, edge_distance_threshold)
            {
                best = dist;
                found = Some(edge);
            }
        }

        match found {
            Some(found) => {
                let first = axis.edges[found].first;
                let last = axis.edges[found].last;

                axis.segments[segment].edge_next = Some(first);
                axis.segments[last].edge_next = Some(segment);
                axis.edges[found].last = segment;
            }
            None => {
                let edge = GlyphEdge::for_segment(segment, current.position, current.direction, scale);

                axis.insert_edge(edge, false);
                axis.segments[segment].edge_next = Some(segment);
            }
        }
    }

    link_segments_to_edges(axis);

    for edge in 0..axis.edges.len() {
        let mut round_count = 0;
        let mut straight_count = 0;

        for segment in axis.segment_ring(edge) {
            let current = axis.segments[segment];

            if current.flags & EDGE_ROUND != 0 {
                round_count += 1;
            } else {
                straight_count += 1;
            }

            let is_serif = current.serif.is_some_and(|serif| axis.segments[serif].edge != Some(edge));
            if current.link.is_none() && !is_serif {
                continue;
            }

            let (partner_segment, partner_edge) =
                if is_serif { (current.serif, axis.edges[edge].serif) } else { (current.link, axis.edges[edge].link) };
            let Some(partner_segment) = partner_segment else { continue };

            let partner_segment_edge = axis.segments[partner_segment].edge;
            let resolved_edge = match partner_edge {
                Some(partner_edge) => {
                    let edge_delta = (i64::from(axis.edges[edge].font_position)
                        - i64::from(axis.edges[partner_edge].font_position))
                    .abs();
                    let segment_delta = segment_distance(&current, &axis.segments[partner_segment]);

                    if segment_delta < edge_delta { partner_segment_edge } else { Some(partner_edge) }
                }
                None => partner_segment_edge,
            };

            if is_serif {
                axis.edges[edge].serif = resolved_edge;
            } else {
                axis.edges[edge].link = resolved_edge;
            }
        }

        let edge_record = &mut axis.edges[edge];

        edge_record.flags = 0;
        if round_count > 0 && round_count >= straight_count {
            edge_record.flags |= EDGE_ROUND;
        }
        if edge_record.serif.is_some() && edge_record.link.is_some() {
            edge_record.serif = None;
        }
    }
}

pub fn compute_cjk_blue_edges(hints: &mut GlyphHints, metrics: &CjkMetrics, dimension: Dimension) {
    let axis = &mut hints.axes[dimension.index()];
    let major_direction = axis.major_direction;
    let cjk_axis = &metrics.axes[dimension.index()];
    let scale = cjk_axis.scale;
    let initial_best_dist = multiply_fixed(metrics.units_per_em / 40, scale).min(64 / 2);

    for edge in &mut axis.edges {
        let mut best_blue: Option<i64> = None;
        let mut best_dist = initial_best_dist;
        let font_position = i64::from(edge.font_position);

        for blue in &cjk_axis.blues {
            if blue.flags & CJK_BLUE_ACTIVE == 0 {
                continue;
            }

            let is_top_right_blue = blue.flags & CJK_BLUE_TOP != 0;
            let is_major_direction = edge.direction == major_direction;
            if !(is_top_right_blue ^ is_major_direction) {
                continue;
            }

            let compare = if (font_position - blue.reference.font_units).abs()
                > (font_position - blue.overshoot.font_units).abs()
            {
                blue.overshoot
            } else {
                blue.reference
            };
            let dist = multiply_fixed((font_position - compare.font_units).abs(), scale);

            if dist < best_dist {
                best_dist = dist;
                best_blue = Some(compare.fitted);
            }
        }

        if best_blue.is_some() {
            edge.blue_edge_fitted = best_blue;
        }
    }
}
