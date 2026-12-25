use crate::glyph_raster::glyph_outline::{OutlineVector, RasterGlyphOutline};
use crate::glyph_raster::smooth::cell_rasteriser::{CellRasteriser, RasterStop};

const CURVE_TAG_CONIC: u8 = 0;
const CURVE_TAG_ON: u8 = 1;
const CURVE_TAG_CUBIC: u8 = 2;

fn curve_tag_at(outline: &RasterGlyphOutline, index: i64) -> u8 {
    outline.tags[index as usize] & 3
}

fn point_at(outline: &RasterGlyphOutline, index: i64) -> OutlineVector {
    outline.points[index as usize]
}

fn midpoint(first: OutlineVector, second: OutlineVector) -> OutlineVector {
    OutlineVector { x: (first.x + second.x) / 2, y: (first.y + second.y) / 2 }
}

impl CellRasteriser {
    pub fn decompose_outline(&mut self, outline: &RasterGlyphOutline) -> Result<(), RasterStop> {
        let point_count = outline.points.len() as i64;
        let mut last: i64 = -1;

        for &contour_end in &outline.contour_ends {
            let first = last + 1;

            last = i64::from(contour_end);
            if last < first || last >= point_count {
                return Err(RasterStop::InvalidOutline);
            }

            let mut limit = last;
            let mut v_start = point_at(outline, first);
            let v_last = point_at(outline, last);
            let mut point = first;
            let first_tag = curve_tag_at(outline, first);
            if first_tag == CURVE_TAG_CUBIC {
                return Err(RasterStop::InvalidOutline);
            }
            if first_tag == CURVE_TAG_CONIC {
                if curve_tag_at(outline, last) == CURVE_TAG_ON {
                    v_start = v_last;
                    limit -= 1;
                } else {
                    v_start = midpoint(v_start, v_last);
                }

                point -= 1;
            }

            self.move_to(v_start)?;

            let mut closed_by_curve = false;

            while point < limit && !closed_by_curve {
                point += 1;

                let tag = curve_tag_at(outline, point);

                if tag == CURVE_TAG_ON {
                    self.line_to(point_at(outline, point))?;
                } else if tag == CURVE_TAG_CONIC {
                    let mut v_control = point_at(outline, point);
                    loop {
                        if point >= limit {
                            self.render_conic(v_control, v_start)?;
                            closed_by_curve = true;
                            break;
                        }

                        point += 1;

                        let next_tag = curve_tag_at(outline, point);
                        let next_point = point_at(outline, point);
                        if next_tag == CURVE_TAG_ON {
                            self.render_conic(v_control, next_point)?;
                            break;
                        }
                        if next_tag != CURVE_TAG_CONIC {
                            return Err(RasterStop::InvalidOutline);
                        }

                        self.render_conic(v_control, midpoint(v_control, next_point))?;
                        v_control = next_point;
                    }
                } else {
                    if point >= limit || curve_tag_at(outline, point + 1) != CURVE_TAG_CUBIC {
                        return Err(RasterStop::InvalidOutline);
                    }

                    point += 2;

                    let control1 = point_at(outline, point - 2);
                    let control2 = point_at(outline, point - 1);

                    if point <= limit {
                        self.render_cubic(control1, control2, point_at(outline, point))?;
                    } else {
                        self.render_cubic(control1, control2, v_start)?;
                        closed_by_curve = true;
                    }
                }
            }

            if !closed_by_curve {
                self.line_to(v_start)?;
            }
        }

        Ok(())
    }
}
