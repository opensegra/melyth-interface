use super::glyph_hints::{AxisHints, Dimension, EDGE_NEUTRAL, EDGE_ROUND, GlyphEdge, GlyphHints};
use super::latin_blue_zones::{LATIN_BLUE_ACTIVE, LATIN_BLUE_NEUTRAL, LATIN_BLUE_SUB_TOP, LATIN_BLUE_TOP};
use super::latin_metrics::LatinMetrics;
use super::outline_geometry::DIRECTION_NONE;
use crate::glyph_raster::fixed_arithmetic::{divide_fixed, multiply_fixed};

fn find_edge_near(axis: &AxisHints, position: i64, direction: Option<i8>, threshold: i64) -> Option<usize> {
    axis.edges.iter().position(|edge| {
        let dist = (position - i64::from(edge.font_position)).abs();
        dist < threshold && direction.is_none_or(|direction| edge.direction == direction)
    })
}

fn append_segment_to_edge(axis: &mut AxisHints, segment: usize, edge: usize) {
    let first = axis.edges[edge].first;
    let last = axis.edges[edge].last;

    axis.segments[segment].edge_next = Some(first);
    axis.segments[last].edge_next = Some(segment);
    axis.edges[edge].last = segment;
}

pub fn link_segments_to_edges(axis: &mut AxisHints) {
    for edge in 0..axis.edges.len() {
        for segment in axis.segment_ring(edge) {
            axis.segments[segment].edge = Some(edge);
        }
    }
}

pub fn compute_vertical_edges(hints: &mut GlyphHints, edge_distance_threshold_units: i64, top_to_bottom_hinting: bool) {
    let scale = hints.y_scale;
    let axis = &mut hints.axes[Dimension::Vertical.index()];
    let segment_width_threshold = divide_fixed(32, scale);

    axis.edges.clear();

    let edge_distance_threshold = divide_fixed(multiply_fixed(edge_distance_threshold_units, scale).min(64 / 4), scale);

    for segment in 0..axis.segments.len() {
        let current = axis.segments[segment];
        if current.height < 0
            || i64::from(current.delta) > segment_width_threshold
            || current.direction == DIRECTION_NONE
        {
            continue;
        }

        let position = i64::from(current.position);

        match find_edge_near(axis, position, Some(current.direction), edge_distance_threshold) {
            Some(found) => append_segment_to_edge(axis, segment, found),
            None => {
                let edge = GlyphEdge::for_segment(segment, current.position, current.direction, scale);

                axis.insert_edge(edge, top_to_bottom_hinting);
                axis.segments[segment].edge_next = Some(segment);
            }
        }
    }

    for segment in 0..axis.segments.len() {
        if axis.segments[segment].direction != DIRECTION_NONE {
            continue;
        }

        let position = i64::from(axis.segments[segment].position);

        if let Some(found) = find_edge_near(axis, position, None, edge_distance_threshold) {
            append_segment_to_edge(axis, segment, found);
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

            let serif_edge = current.serif.and_then(|serif| axis.segments[serif].edge);
            let is_serif = serif_edge.is_some_and(|serif_edge| serif_edge != edge);
            let link_edge = current.link.and_then(|link| axis.segments[link].edge);
            if link_edge.is_none() && !is_serif {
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
                    let segment_delta =
                        (i64::from(current.position) - i64::from(axis.segments[partner_segment].position)).abs();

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

pub fn compute_vertical_blue_edges(hints: &mut GlyphHints, metrics: &LatinMetrics) {
    let axis = &mut hints.axes[Dimension::Vertical.index()];
    let major_direction = axis.major_direction;
    let scale = metrics.vertical_scale;

    for edge in &mut axis.edges {
        let mut best_blue: Option<i64> = None;
        let mut best_blue_is_neutral = false;
        let mut best_dist = multiply_fixed(metrics.units_per_em / 40, scale).min(64 / 2);

        for blue in &metrics.blues {
            if blue.flags & LATIN_BLUE_ACTIVE == 0 {
                continue;
            }

            let is_top_blue = blue.flags & (LATIN_BLUE_TOP | LATIN_BLUE_SUB_TOP) != 0;
            let is_neutral_blue = blue.flags & LATIN_BLUE_NEUTRAL != 0;
            let is_major_direction = edge.direction == major_direction;
            let is_candidate = (is_top_blue ^ is_major_direction) || is_neutral_blue;
            if !is_candidate {
                continue;
            }

            let font_position = i64::from(edge.font_position);
            let dist = multiply_fixed((font_position - blue.reference.font_units).abs(), scale);

            if dist < best_dist {
                best_dist = dist;
                best_blue = Some(blue.reference.fitted);
                best_blue_is_neutral = is_neutral_blue;
            }
            if edge.flags & EDGE_ROUND != 0 && dist != 0 && !is_neutral_blue {
                let is_under_reference = font_position < blue.reference.font_units;
                if is_top_blue ^ is_under_reference {
                    let overshoot_dist = multiply_fixed((font_position - blue.overshoot.font_units).abs(), scale);
                    if overshoot_dist < best_dist {
                        best_dist = overshoot_dist;
                        best_blue = Some(blue.overshoot.fitted);
                        best_blue_is_neutral = is_neutral_blue;
                    }
                }
            }
        }

        if best_blue.is_some() {
            edge.blue_edge_fitted = best_blue;
            if best_blue_is_neutral {
                edge.flags |= EDGE_NEUTRAL;
            }
        }
    }
}
