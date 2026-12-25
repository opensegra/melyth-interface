use super::cjk_edges::{compute_cjk_blue_edges, compute_cjk_edges, link_cjk_segments};
use super::cjk_metrics::CjkMetrics;
use super::glyph_hints::{Dimension, EDGE_DONE, EDGE_ROUND, GlyphEdge, GlyphHints, POINT_TOUCH_X, POINT_TOUCH_Y};
use super::hint_interpolation::{align_strong_points, align_weak_points};
use super::latin_edge_hinting::{align_blue_edges, align_linked_edge};
use super::latin_segments::compute_segments;
use crate::glyph_raster::fixed_arithmetic::{multiply_divide, pixel_floor};
use crate::glyph_raster::glyph_outline::RasterGlyphOutline;

const LIGHT_MODE_MAX_HORIZONTAL_GAP: i64 = 9;
const LIGHT_MODE_MAX_VERTICAL_GAP: i64 = 15;
const LIGHT_MODE_MAX_DELTA_ABSOLUTE: i64 = 14;

fn align_serif_edge(edges: &mut [GlyphEdge], base: usize, serif: usize) {
    edges[serif].position = edges[base].position + (edges[serif].original_position - edges[base].original_position);
}

fn stem_snap_delta(length: i64, start: i64, threshold: i64) -> i64 {
    let end = start + length;
    let mut start_above_grid = start - pixel_floor(start);
    let mut end_above_grid = end - pixel_floor(end);
    let mut start_below_grid = 64 - start_above_grid;
    let mut end_below_grid = 64 - end_above_grid;
    if start_above_grid == 0 || end_above_grid == 0 {
        return 0;
    }
    if length <= threshold {
        if end_above_grid < length {
            return if start_below_grid <= end_above_grid { start_below_grid } else { -end_above_grid };
        }
        return 0;
    }
    if threshold < 64
        && (start_above_grid >= threshold
            || start_below_grid >= threshold
            || end_above_grid >= threshold
            || end_below_grid >= threshold)
    {
        return 0;
    }

    let mut offset = length & 63;

    if offset < 32 {
        if start_below_grid <= offset || end_above_grid <= offset {
            return 0;
        }
    } else {
        offset = 64 - threshold;
    }

    start_above_grid = threshold - start_below_grid;
    start_below_grid -= offset;
    end_below_grid = threshold - end_above_grid;
    end_above_grid -= offset;
    if start_above_grid <= start_below_grid {
        start_below_grid = -start_above_grid;
    }
    if end_above_grid <= end_below_grid {
        end_below_grid = -end_above_grid;
    }

    if start_below_grid.abs() <= end_below_grid.abs() { start_below_grid } else { end_below_grid }
}

fn hint_normal_stem(edges: &mut [GlyphEdge], edge: usize, partner: usize, anchor: i64, dimension: Dimension) -> i64 {
    let both_round = edges[edge].flags & EDGE_ROUND != 0 && edges[partner].flags & EDGE_ROUND != 0;
    let threshold = match (both_round, dimension) {
        (true, Dimension::Vertical) => 64 - LIGHT_MODE_MAX_HORIZONTAL_GAP,
        (true, Dimension::Horizontal) => 64 - LIGHT_MODE_MAX_VERTICAL_GAP,
        (false, Dimension::Vertical) => 64 - LIGHT_MODE_MAX_HORIZONTAL_GAP / 3,
        (false, Dimension::Horizontal) => 64 - LIGHT_MODE_MAX_VERTICAL_GAP / 3,
    };
    let original_length = edges[partner].original_position - edges[edge].original_position;
    let current_length = original_length;
    let original_center = (edges[edge].original_position + edges[partner].original_position) / 2 + anchor;
    let start = original_center - current_length / 2;

    let delta = stem_snap_delta(current_length, start, threshold)
        .clamp(-LIGHT_MODE_MAX_DELTA_ABSOLUTE, LIGHT_MODE_MAX_DELTA_ABSOLUTE);
    let start = start + delta;

    if edges[edge].original_position < edges[partner].original_position {
        edges[edge].position = start;
        edges[partner].position = start + current_length;
    } else {
        edges[edge].position = start + current_length;
        edges[partner].position = start;
    }

    delta
}

fn align_stems(edges: &mut [GlyphEdge], mut anchor: Option<usize>, dimension: Dimension) -> i64 {
    let mut skipped = 0_i64;
    let mut delta = 0_i64;
    let mut last_stem_position: Option<i64> = None;

    for edge in 0..edges.len() {
        if edges[edge].flags & EDGE_DONE != 0 {
            continue;
        }
        let Some(partner) = edges[edge].link else {
            skipped += 1;
            continue;
        };
        if let Some(last_position) = last_stem_position
            && (edges[edge].position < last_position + 64 || edges[partner].position < last_position + 64)
        {
            skipped += 1;
            continue;
        }
        if edges[partner].blue_edge_fitted.is_some() {
            align_linked_edge(edges, partner, edge);
            edges[edge].flags |= EDGE_DONE;
            continue;
        }
        if partner < edge {
            align_linked_edge(edges, partner, edge);
            edges[edge].flags |= EDGE_DONE;
            last_stem_position = Some(edges[edge].position);
            continue;
        }

        if dimension != Dimension::Vertical && anchor.is_none() {
            delta = hint_normal_stem(edges, edge, partner, 0, Dimension::Horizontal);
        } else {
            hint_normal_stem(edges, edge, partner, delta, dimension);
        }

        anchor = Some(edge);
        edges[edge].flags |= EDGE_DONE;
        edges[partner].flags |= EDGE_DONE;
        last_stem_position = Some(edges[partner].position);
    }

    skipped
}

fn keep_lowercase_m_symmetric(edges: &mut [GlyphEdge]) {
    let (first, second, third) = match edges.len() {
        6 => (0, 2, 4),
        12 => (1, 5, 9),
        _ => return,
    };
    let dist1 = edges[second].original_position - edges[first].original_position;
    let dist2 = edges[third].original_position - edges[second].original_position;
    let span = (dist1 - dist2).abs();
    let is_linked_pairwise = edges[first].link == Some(first + 1)
        && edges[second].link == Some(second + 1)
        && edges[third].link == Some(third + 1);
    if !is_linked_pairwise || span >= 8 {
        return;
    }

    let delta = edges[third].position - (2 * edges[second].position - edges[first].position);

    edges[third].position -= delta;
    edges[third + 1].position -= delta;
    if edges.len() == 12 {
        edges[8].position -= delta;
        edges[11].position -= delta;
    }

    edges[third].flags |= EDGE_DONE;
    edges[third + 1].flags |= EDGE_DONE;
}

fn interpolate_remaining_edges(edges: &mut [GlyphEdge], mut skipped: i64) {
    for edge in 0..edges.len() {
        if edges[edge].flags & EDGE_DONE != 0 {
            continue;
        }
        if let Some(serif) = edges[edge].serif {
            align_serif_edge(edges, serif, edge);
            edges[edge].flags |= EDGE_DONE;
            skipped -= 1;
        }
    }

    if skipped == 0 {
        return;
    }

    for edge in 0..edges.len() {
        if edges[edge].flags & EDGE_DONE != 0 {
            continue;
        }

        let before = edges[..edge].iter().rposition(|candidate| candidate.flags & EDGE_DONE != 0);
        let after = edges[edge + 1..]
            .iter()
            .position(|candidate| candidate.flags & EDGE_DONE != 0)
            .map(|offset| edge + 1 + offset);

        match (before, after) {
            (None, Some(after)) => align_serif_edge(edges, after, edge),
            (Some(before), None) => align_serif_edge(edges, before, edge),
            (Some(before), Some(after)) => {
                let before_edge = edges[before];
                let after_edge = edges[after];

                edges[edge].position = if after_edge.font_position == before_edge.font_position {
                    before_edge.position
                } else {
                    before_edge.position
                        + multiply_divide(
                            i64::from(edges[edge].font_position) - i64::from(before_edge.font_position),
                            after_edge.position - before_edge.position,
                            i64::from(after_edge.font_position) - i64::from(before_edge.font_position),
                        )
                };
            }
            (None, None) => {}
        }
    }
}

fn hint_cjk_edges(hints: &mut GlyphHints, dimension: Dimension) {
    let edges = &mut hints.axes[dimension.index()].edges;
    let anchor = align_blue_edges(edges);
    let skipped = align_stems(edges, anchor, dimension);

    if dimension == Dimension::Horizontal {
        keep_lowercase_m_symmetric(edges);
    }
    if skipped != 0 {
        interpolate_remaining_edges(edges, skipped);
    }
}

fn shift_edge_points(hints: &mut GlyphHints, dimension: Dimension) {
    let GlyphHints { points, axes, .. } = hints;
    let axis = &axes[dimension.index()];

    for edge in 0..axis.edges.len() {
        let delta = axis.edges[edge].position - axis.edges[edge].original_position;
        for segment in axis.segment_ring(edge) {
            let mut point = axis.segments[segment].first;
            loop {
                match dimension {
                    Dimension::Horizontal => {
                        points[point].x += delta;
                        points[point].flags |= POINT_TOUCH_X;
                    }
                    Dimension::Vertical => {
                        points[point].y += delta;
                        points[point].flags |= POINT_TOUCH_Y;
                    }
                }

                if point == axis.segments[segment].last {
                    break;
                }

                point = points[point].next;
            }
        }
    }
}

pub fn apply_cjk_hints(hints: &mut GlyphHints, outline: &mut RasterGlyphOutline, metrics: &CjkMetrics) {
    hints.reload(outline, metrics.units_per_em);
    for dimension in [Dimension::Horizontal, Dimension::Vertical] {
        compute_segments(hints, dimension, metrics.units_per_em);
        link_cjk_segments(hints, dimension, metrics.units_per_em);
        compute_cjk_edges(hints, dimension, metrics.axes[dimension.index()].edge_distance_threshold);
        compute_cjk_blue_edges(hints, metrics, dimension);
    }

    for dimension in [Dimension::Horizontal, Dimension::Vertical] {
        hint_cjk_edges(hints, dimension);
        shift_edge_points(hints, dimension);
        align_strong_points(hints, dimension);
        align_weak_points(hints, dimension);
    }

    hints.save(outline);
}
