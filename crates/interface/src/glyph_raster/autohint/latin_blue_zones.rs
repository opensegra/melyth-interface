use super::blue_stringsets::{
    BLUE_LATIN_LONG, BLUE_LATIN_NEUTRAL, BLUE_LATIN_SUB_TOP, BLUE_LATIN_TOP, BLUE_LATIN_X_HEIGHT, BlueString,
};
use super::outline_geometry::is_outline_well_formed;
use super::stem_widths::{BlueWidth, sort_positions};
use crate::glyph_raster::glyph_outline::RasterGlyphOutline;
use crate::glyph_raster::unscaled_glyph_source::UnscaledGlyphSource;

pub const LATIN_BLUE_ACTIVE: u32 = 1;
pub const LATIN_BLUE_TOP: u32 = 2;
pub const LATIN_BLUE_SUB_TOP: u32 = 4;
pub const LATIN_BLUE_NEUTRAL: u32 = 8;
pub const LATIN_BLUE_ADJUSTMENT: u32 = 16;

const INT_MIN: i64 = i32::MIN as i64;
const INT_MAX: i64 = i32::MAX as i64;

#[derive(Clone, Copy, Debug, Default)]
pub struct LatinBlue {
    pub reference: BlueWidth,
    pub overshoot: BlueWidth,
    pub ascender: i64,
    pub descender: i64,
    pub flags: u32,
}

struct BlueOutline<'outline> {
    outline: &'outline RasterGlyphOutline,
}

impl BlueOutline<'_> {
    fn x(&self, index: i64) -> i64 {
        self.outline.points[index as usize].x
    }

    fn y(&self, index: i64) -> i64 {
        self.outline.points[index as usize].y
    }

    fn is_on(&self, index: i64) -> bool {
        self.outline.tags[index as usize] & 3 == 1
    }
}

struct ContourExtremum {
    best_point: i64,
    best_y: i64,
    contour_first: i64,
    contour_last: i64,
}

struct BlueGlyphScan {
    is_top: bool,
    is_top_or_sub_top: bool,
    is_neutral: bool,
    is_long: bool,
    flat_threshold: i64,
    units_per_em: i64,
}

impl BlueGlyphScan {
    fn find_extremum(&self, shape: &BlueOutline, ascender: &mut i64, descender: &mut i64) -> ContourExtremum {
        let mut extremum = ContourExtremum { best_point: -1, best_y: 0, contour_first: -1, contour_last: -1 };
        let mut last: i64 = -1;

        for &contour_end in &shape.outline.contour_ends {
            let first = last + 1;

            last = i64::from(contour_end);
            if last <= first {
                continue;
            }

            for point in first..=last {
                let y = shape.y(point);
                if self.is_top_or_sub_top {
                    if extremum.best_point < 0 || y > extremum.best_y {
                        extremum.best_point = point;
                        extremum.best_y = y;
                        *ascender = (*ascender).max(y);
                    } else {
                        *descender = (*descender).min(y);
                    }
                } else if extremum.best_point < 0 || y < extremum.best_y {
                    extremum.best_point = point;
                    extremum.best_y = y;
                    *descender = (*descender).min(y);
                } else {
                    *ascender = (*ascender).max(y);
                }
            }

            if extremum.best_point > extremum.contour_last {
                extremum.contour_first = first;
                extremum.contour_last = last;
            }
        }

        extremum
    }

    fn measure_glyph(
        &self,
        outline: &RasterGlyphOutline,
        ascender: &mut i64,
        descender: &mut i64,
    ) -> Option<(i64, bool)> {
        let shape = BlueOutline { outline };
        let extremum = self.find_extremum(&shape, ascender, descender);
        let mut best_y = extremum.best_y;
        if extremum.best_point < 0 {
            return Some((best_y, false));
        }

        let best_point = extremum.best_point;
        let contour_first = extremum.contour_first;
        let contour_last = extremum.contour_last;
        let best_x = shape.x(best_point);
        let mut segment_first = best_point;
        let mut segment_last = best_point;
        let (mut on_point_first, mut on_point_last) =
            if shape.is_on(best_point) { (best_point, best_point) } else { (-1, -1) };
        let mut previous = best_point;
        let mut next = previous;
        let mut dist;

        loop {
            previous = if previous > contour_first { previous - 1 } else { contour_last };
            dist = (shape.y(previous) - best_y).abs();
            if dist > 5 && (shape.x(previous) - best_x).abs() <= 20 * dist {
                break;
            }

            segment_first = previous;
            if shape.is_on(previous) {
                on_point_first = previous;
                if on_point_last < 0 {
                    on_point_last = previous;
                }
            }
            if previous == best_point {
                break;
            }
        }

        loop {
            next = if next < contour_last { next + 1 } else { contour_first };
            dist = (shape.y(next) - best_y).abs();
            if dist > 5 && (shape.x(next) - best_x).abs() <= 20 * dist {
                break;
            }

            segment_last = next;
            if shape.is_on(next) {
                on_point_last = next;
                if on_point_first < 0 {
                    on_point_first = next;
                }
            }
            if next == best_point {
                break;
            }
        }

        if self.is_long {
            let length_threshold = self.units_per_em / 25;

            dist = (shape.x(segment_last) - shape.x(segment_first)).abs();

            if dist < length_threshold && segment_last - segment_first + 2 <= contour_last - contour_first {
                let height_threshold = self.units_per_em / 4;
                let mut on_first: i64 = 0;
                let mut on_last: i64 = 0;

                previous = best_point;
                loop {
                    previous = if previous > contour_first { previous - 1 } else { contour_last };
                    if shape.x(previous) != best_x || previous == best_point {
                        break;
                    }
                }

                if previous == best_point {
                    return None;
                }

                let left_to_right = shape.x(previous) < shape.x(best_point);
                let mut first = segment_last;
                let mut last = first;
                let mut hit = false;

                loop {
                    if !hit {
                        first = last;
                        (on_first, on_last) = if shape.is_on(first) { (first, first) } else { (-1, -1) };
                        hit = true;
                    }

                    last = if last < contour_last { last + 1 } else { contour_first };
                    if (best_y - shape.y(first)).abs() > height_threshold {
                        hit = false;
                    } else {
                        dist = (shape.y(last) - shape.y(first)).abs();
                        if dist > 5 && (shape.x(last) - shape.x(first)).abs() <= 20 * dist {
                            hit = false;
                        } else {
                            if shape.is_on(last) {
                                on_last = last;
                                if on_first < 0 {
                                    on_first = last;
                                }
                            }

                            let is_left_to_right = shape.x(first) < shape.x(last);
                            let length = (shape.x(last) - shape.x(first)).abs();

                            if is_left_to_right == left_to_right && length >= length_threshold {
                                loop {
                                    last = if last < contour_last { last + 1 } else { contour_first };

                                    let vertical = (shape.y(last) - shape.y(first)).abs();
                                    if vertical > 5 && (shape.x(next) - shape.x(first)).abs() <= 20 * dist {
                                        last = if last > contour_first { last - 1 } else { contour_last };
                                        break;
                                    }

                                    on_last = last;
                                    if shape.is_on(last) {
                                        on_last = last;
                                        if on_first < 0 {
                                            on_first = last;
                                        }
                                    }
                                    if last == segment_first {
                                        break;
                                    }
                                }

                                best_y = shape.y(first);
                                segment_first = first;
                                segment_last = last;
                                on_point_first = on_first;
                                on_point_last = on_last;
                                break;
                            }
                        }
                    }

                    if last == segment_first {
                        break;
                    }
                }
            }
        }

        let is_flat = on_point_first >= 0
            && on_point_last >= 0
            && (shape.x(on_point_last) - shape.x(on_point_first)).abs() > self.flat_threshold;
        let round = !is_flat && (!shape.is_on(segment_first) || !shape.is_on(segment_last));
        if round && self.is_neutral {
            return None;
        }

        Some((best_y, round))
    }
}

fn compute_zone<S: UnscaledGlyphSource>(source: &S, blue_string: &BlueString, units_per_em: i64) -> Option<LatinBlue> {
    let properties = blue_string.properties;
    let scan = BlueGlyphScan {
        is_top: properties & BLUE_LATIN_TOP != 0,
        is_top_or_sub_top: properties & (BLUE_LATIN_TOP | BLUE_LATIN_SUB_TOP) != 0,
        is_neutral: properties & BLUE_LATIN_NEUTRAL != 0,
        is_long: properties & BLUE_LATIN_LONG != 0,
        flat_threshold: units_per_em / 14,
        units_per_em,
    };
    let mut flats: Vec<i64> = Vec::new();
    let mut rounds: Vec<i64> = Vec::new();
    let mut ascender = 0_i64;
    let mut descender = 0_i64;

    for cluster in blue_string.characters.split(' ').filter(|cluster| !cluster.is_empty()) {
        let mut characters = cluster.chars();
        let (Some(character), None) = (characters.next(), characters.next()) else { continue };

        let mut best_y_extremum = if scan.is_top { INT_MIN } else { INT_MAX };
        let mut best_round = false;
        let glyph_index = source.glyph_index(u32::from(character));
        let measured = if glyph_index == 0 {
            None
        } else {
            match source.unscaled_glyph(glyph_index) {
                Ok(glyph) if glyph.outline.points.len() > 2 && is_outline_well_formed(&glyph.outline) => {
                    scan.measure_glyph(&glyph.outline, &mut ascender, &mut descender)
                }
                _ => None,
            }
        };

        if let Some((best_y, round)) = measured {
            let is_better = if scan.is_top { best_y > best_y_extremum } else { best_y < best_y_extremum };
            if is_better {
                best_y_extremum = best_y;
                best_round = round;
            }
        }
        if best_y_extremum != INT_MIN && best_y_extremum != INT_MAX {
            if best_round {
                rounds.push(best_y_extremum);
            } else {
                flats.push(best_y_extremum);
            }
        }
    }

    if flats.is_empty() && rounds.is_empty() {
        return None;
    }

    sort_positions(&mut rounds);
    sort_positions(&mut flats);

    let (mut reference, mut overshoot) = match (flats.get(flats.len() / 2), rounds.get(rounds.len() / 2)) {
        (Some(&flat), Some(&round)) => (flat, round),
        (Some(&flat), None) => (flat, flat),
        (None, Some(&round)) => (round, round),
        (None, None) => return None,
    };

    if overshoot != reference && (scan.is_top_or_sub_top ^ (overshoot > reference)) {
        reference = (overshoot + reference) / 2;
        overshoot = reference;
    }

    let mut flags = 0;

    if properties & BLUE_LATIN_TOP != 0 {
        flags |= LATIN_BLUE_TOP;
    }
    if properties & BLUE_LATIN_SUB_TOP != 0 {
        flags |= LATIN_BLUE_SUB_TOP;
    }
    if properties & BLUE_LATIN_NEUTRAL != 0 {
        flags |= LATIN_BLUE_NEUTRAL;
    }
    if properties & BLUE_LATIN_X_HEIGHT != 0 {
        flags |= LATIN_BLUE_ADJUSTMENT;
    }

    Some(LatinBlue {
        reference: BlueWidth { font_units: reference, ..BlueWidth::default() },
        overshoot: BlueWidth { font_units: overshoot, ..BlueWidth::default() },
        ascender,
        descender,
        flags,
    })
}

fn is_top_like(blue: &LatinBlue) -> bool {
    blue.flags & (LATIN_BLUE_TOP | LATIN_BLUE_SUB_TOP) != 0
}

fn order_blue_zones(blues: &mut [LatinBlue]) {
    let mut sorted: Vec<usize> = (0..blues.len()).collect();

    for index in 1..sorted.len() {
        let mut current = index;
        while current > 0 {
            let lower = &blues[sorted[current - 1]];
            let upper = &blues[sorted[current]];
            let lower_key = if is_top_like(lower) { lower.reference.font_units } else { lower.overshoot.font_units };
            let upper_key = if is_top_like(upper) { upper.reference.font_units } else { upper.overshoot.font_units };
            if upper_key >= lower_key {
                break;
            }

            sorted.swap(current, current - 1);
            current -= 1;
        }
    }

    for pair in sorted.windows(2) {
        let upper = blues[pair[1]];
        let upper_value = if is_top_like(&upper) { upper.overshoot.font_units } else { upper.reference.font_units };
        let lower = &mut blues[pair[0]];
        let lower_value =
            if is_top_like(lower) { &mut lower.overshoot.font_units } else { &mut lower.reference.font_units };

        if *lower_value > upper_value {
            *lower_value = upper_value;
        }
    }
}

pub fn compute_latin_blue_zones<S: UnscaledGlyphSource>(
    source: &S,
    stringset: &[BlueString],
    units_per_em: i64,
) -> Vec<LatinBlue> {
    let mut blues: Vec<LatinBlue> =
        stringset.iter().filter_map(|blue_string| compute_zone(source, blue_string, units_per_em)).collect();

    order_blue_zones(&mut blues);

    blues
}
