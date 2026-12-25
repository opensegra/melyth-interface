use super::glyph_hints::{Dimension, EDGE_DONE, EDGE_NEUTRAL, GlyphEdge, GlyphHints};
use super::hint_interpolation::{align_edge_points_to_edges, align_strong_points, align_weak_points};
use super::latin_edges::{compute_vertical_blue_edges, compute_vertical_edges};
use super::latin_metrics::LatinMetrics;
use super::latin_segments::{compute_segments, link_segments};
use crate::glyph_raster::fixed_arithmetic::{multiply_divide, pixel_round};
use crate::glyph_raster::glyph_outline::RasterGlyphOutline;

pub fn align_linked_edge(edges: &mut [GlyphEdge], base: usize, stem: usize) {
    let dist = edges[stem].original_position - edges[base].original_position;
    edges[stem].position = edges[base].position + dist;
}

fn is_out_of_order(top_to_bottom_hinting: bool, position: i64, neighbour_position: i64) -> bool {
    if top_to_bottom_hinting { position > neighbour_position } else { position < neighbour_position }
}

pub fn align_blue_edges(edges: &mut [GlyphEdge]) -> Option<usize> {
    let mut anchor = None;

    for edge in 0..edges.len() {
        if edges[edge].flags & EDGE_DONE != 0 {
            continue;
        }

        let mut linked = edges[edge].link;

        if let Some(partner) = linked
            && edges[edge].blue_edge_fitted.is_some()
            && edges[partner].blue_edge_fitted.is_some()
        {
            if edges[partner].flags & EDGE_NEUTRAL != 0 {
                edges[partner].blue_edge_fitted = None;
                edges[partner].flags &= !EDGE_NEUTRAL;
            } else if edges[edge].flags & EDGE_NEUTRAL != 0 {
                edges[edge].blue_edge_fitted = None;
                edges[edge].flags &= !EDGE_NEUTRAL;
            }
        }

        let (aligned, blue_fitted) = match (edges[edge].blue_edge_fitted, linked) {
            (Some(fitted), _) => (edge, fitted),
            (None, Some(partner)) => match edges[partner].blue_edge_fitted {
                Some(fitted) => {
                    linked = Some(edge);
                    (partner, fitted)
                }
                None => continue,
            },
            (None, None) => continue,
        };

        edges[aligned].position = blue_fitted;
        edges[aligned].flags |= EDGE_DONE;
        if let Some(stem) = linked
            && edges[stem].blue_edge_fitted.is_none()
        {
            align_linked_edge(edges, aligned, stem);
            edges[stem].flags |= EDGE_DONE;
        }
        if anchor.is_none() {
            anchor = Some(edge);
        }
    }

    anchor
}

fn centred_stem_position(original_center: i64, length: i64) -> i64 {
    let (up_offset, down_offset) = if length <= 64 { (32, 32) } else { (38, 26) };
    let rounded = pixel_round(original_center);
    let error_up = (original_center - (rounded - up_offset)).abs();
    let error_down = (original_center - (rounded + down_offset)).abs();

    if error_up < error_down { rounded - up_offset } else { rounded + down_offset }
}

fn align_stem_edges(
    edges: &mut [GlyphEdge],
    mut anchor: Option<usize>,
    top_to_bottom_hinting: bool,
) -> (Option<usize>, bool) {
    let mut has_serifs = false;

    for edge in 0..edges.len() {
        if edges[edge].flags & EDGE_DONE != 0 {
            continue;
        }
        let Some(partner) = edges[edge].link else {
            has_serifs = true;
            continue;
        };
        if edges[partner].blue_edge_fitted.is_some() {
            align_linked_edge(edges, partner, edge);
            edges[edge].flags |= EDGE_DONE;
            continue;
        }

        let original_length = edges[partner].original_position - edges[edge].original_position;
        let current_length = original_length;
        let Some(anchor_edge) = anchor else {
            if current_length < 96 {
                let original_center = edges[edge].original_position + (original_length >> 1);
                let center = centred_stem_position(original_center, current_length);

                edges[edge].position = center - current_length / 2;
                edges[partner].position = edges[edge].position + current_length;
            } else {
                edges[edge].position = pixel_round(edges[edge].original_position);
            }

            anchor = Some(edge);
            edges[edge].flags |= EDGE_DONE;
            align_linked_edge(edges, edge, partner);
            continue;
        };

        let original_position =
            edges[anchor_edge].position + (edges[edge].original_position - edges[anchor_edge].original_position);
        let original_center = original_position + (original_length >> 1);

        if edges[partner].flags & EDGE_DONE != 0 {
            edges[edge].position = edges[partner].position - current_length;
        } else if current_length < 96 {
            let center = centred_stem_position(original_center, current_length);

            edges[edge].position = center - current_length / 2;
            edges[partner].position = center + current_length / 2;
        } else {
            let start_rounded = pixel_round(original_position);
            let start_error = (start_rounded + (current_length >> 1) - original_center).abs();
            let end_rounded = pixel_round(original_position + original_length) - current_length;
            let end_error = (end_rounded + (current_length >> 1) - original_center).abs();

            edges[edge].position = if start_error < end_error { start_rounded } else { end_rounded };
            edges[partner].position = edges[edge].position + current_length;
        }

        edges[edge].flags |= EDGE_DONE;
        edges[partner].flags |= EDGE_DONE;

        if edge > 0
            && is_out_of_order(top_to_bottom_hinting, edges[edge].position, edges[edge - 1].position)
            && (edges[partner].position - edges[edge - 1].position).abs() > 16
        {
            edges[edge].position = edges[edge - 1].position;
        }
    }

    (anchor, has_serifs)
}

fn align_remaining_edges(edges: &mut [GlyphEdge], mut anchor: Option<usize>) {
    for edge in 0..edges.len() {
        if edges[edge].flags & EDGE_DONE != 0 {
            continue;
        }

        let serif_distance =
            edges[edge].serif.map(|serif| (edges[serif].original_position - edges[edge].original_position).abs());

        match (edges[edge].serif.zip(serif_distance), anchor) {
            (Some((serif, distance)), _) if distance < 64 + 16 => {
                edges[edge].position =
                    edges[serif].position + (edges[edge].original_position - edges[serif].original_position);
            }
            (_, None) => {
                edges[edge].position = pixel_round(edges[edge].original_position);
                anchor = Some(edge);
            }
            (_, Some(anchor_edge)) => {
                let before = edges[..edge].iter().rposition(|candidate| candidate.flags & EDGE_DONE != 0);
                let after = edges[edge + 1..]
                    .iter()
                    .position(|candidate| candidate.flags & EDGE_DONE != 0)
                    .map(|offset| edge + 1 + offset);

                edges[edge].position = match before.zip(after) {
                    Some((before, after)) => {
                        let before_edge = edges[before];
                        let after_edge = edges[after];

                        if after_edge.original_position == before_edge.original_position {
                            before_edge.position
                        } else {
                            before_edge.position
                                + multiply_divide(
                                    edges[edge].original_position - before_edge.original_position,
                                    after_edge.position - before_edge.position,
                                    after_edge.original_position - before_edge.original_position,
                                )
                        }
                    }
                    None => {
                        edges[anchor_edge].position
                            + ((edges[edge].original_position - edges[anchor_edge].original_position + 16) & !31)
                    }
                };
            }
        }

        edges[edge].flags |= EDGE_DONE;
    }
}

fn hint_vertical_edges(hints: &mut GlyphHints, top_to_bottom_hinting: bool) {
    let edges = &mut hints.axes[Dimension::Vertical.index()].edges;
    let anchor = align_blue_edges(edges);
    let (anchor, has_serifs) = align_stem_edges(edges, anchor, top_to_bottom_hinting);

    if has_serifs || anchor.is_none() {
        align_remaining_edges(edges, anchor);
    }
}

pub fn apply_latin_hints(
    hints: &mut GlyphHints,
    outline: &mut RasterGlyphOutline,
    metrics: &LatinMetrics,
    top_to_bottom_hinting: bool,
    is_nonbase: bool,
) {
    hints.reload(outline, metrics.units_per_em);
    compute_segments(hints, Dimension::Vertical, metrics.units_per_em);
    link_segments(hints, Dimension::Vertical, &metrics.vertical_widths_font_units, metrics.units_per_em);
    compute_vertical_edges(hints, metrics.vertical_edge_distance_threshold, top_to_bottom_hinting);
    if !is_nonbase {
        compute_vertical_blue_edges(hints, metrics);
    }

    hint_vertical_edges(hints, top_to_bottom_hinting);
    align_edge_points_to_edges(hints, Dimension::Vertical);
    align_strong_points(hints, Dimension::Vertical);
    align_weak_points(hints, Dimension::Vertical);
    hints.save(outline);
}
