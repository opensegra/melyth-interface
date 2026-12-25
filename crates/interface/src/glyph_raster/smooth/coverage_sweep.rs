use crate::glyph_raster::smooth::cell_rasteriser::{CellRasteriser, ONE_PIXEL, PIXEL_BITS};

const EVEN_ODD_FILL_FLAG: u32 = 0x2;
pub const OVERSAMPLING_SCALE: i32 = 1 << 2;

const EVEN_ODD_FILL_RULE: i32 = 0x100;
const NONZERO_FILL_RULE: i32 = i32::MIN;

pub struct CoveragePlane<'a> {
    pub coverage: &'a mut [u8],
    pub pitch: usize,
    pub rows: usize,
}

impl CoveragePlane<'_> {
    fn line_start_from_bottom(&self, row_from_bottom: i32) -> usize {
        (self.rows - 1 - row_from_bottom as usize) * self.pitch
    }

    fn accumulate_oversampled_span(&mut self, y: i32, span_x: i16, span_length: u16, span_coverage: u8) {
        let line_start = self.line_start_from_bottom(y / OVERSAMPLING_SCALE);
        let cover = (u32::from(span_coverage) + (OVERSAMPLING_SCALE * OVERSAMPLING_SCALE / 2) as u32)
            / (OVERSAMPLING_SCALE * OVERSAMPLING_SCALE) as u32;

        for offset in 0..span_length {
            let column = ((i32::from(span_x) + i32::from(offset)) / OVERSAMPLING_SCALE) as usize;
            let pixel = &mut self.coverage[line_start + column];
            let sum = u32::from(*pixel) + cover;

            *pixel = (sum - (sum >> 8)) as u8;
        }
    }
}

pub fn select_fill_rule(outline_flags: u32) -> i32 {
    if outline_flags & EVEN_ODD_FILL_FLAG != 0 { EVEN_ODD_FILL_RULE } else { NONZERO_FILL_RULE }
}

fn apply_fill_rule(area: i32, fill_rule: i32) -> i32 {
    let mut coverage = area >> (PIXEL_BITS * 2 + 1 - 8);

    if coverage & fill_rule != 0 {
        coverage = !coverage;
    }
    if coverage > 255 && fill_rule & i32::MIN != 0 {
        coverage = 255;
    }

    coverage
}

pub fn sweep_into_bitmap(rasteriser: &CellRasteriser, fill_rule: i32, plane: &mut CoveragePlane<'_>) {
    for y in rasteriser.min_ey..rasteriser.max_ey {
        let line_start = plane.line_start_from_bottom(y);
        let line = &mut plane.coverage[line_start..line_start + plane.pitch];
        let mut cell_index = rasteriser.row_cells[(y - rasteriser.min_ey) as usize];
        let mut x = rasteriser.min_ex;
        let mut cover: i32 = 0;

        while cell_index != rasteriser.cell_null {
            let cell = rasteriser.cells[cell_index];

            if cover != 0 && cell.x > x {
                let coverage = apply_fill_rule(cover, fill_rule);
                line[x as usize..cell.x as usize].fill(coverage as u8);
            }

            cover = cover.wrapping_add(cell.cover.wrapping_mul(ONE_PIXEL * 2));

            let area = cover.wrapping_sub(cell.area);

            if area != 0 && cell.x >= rasteriser.min_ex {
                line[cell.x as usize] = apply_fill_rule(area, fill_rule) as u8;
            }

            x = cell.x + 1;
            cell_index = cell.next;
        }

        if cover != 0 && rasteriser.max_ex > x {
            let coverage = apply_fill_rule(cover, fill_rule);
            line[x as usize..rasteriser.max_ex as usize].fill(coverage as u8);
        }
    }
}

pub fn sweep_oversampled_spans(rasteriser: &CellRasteriser, fill_rule: i32, plane: &mut CoveragePlane<'_>) {
    for y in rasteriser.min_ey..rasteriser.max_ey {
        let mut cell_index = rasteriser.row_cells[(y - rasteriser.min_ey) as usize];
        let mut x = rasteriser.min_ex;
        let mut cover: i32 = 0;

        while cell_index != rasteriser.cell_null {
            let cell = rasteriser.cells[cell_index];

            if cover != 0 && cell.x > x {
                let coverage = apply_fill_rule(cover, fill_rule);
                plane.accumulate_oversampled_span(y, x as i16, (cell.x - x) as u16, coverage as u8);
            }

            cover = cover.wrapping_add(cell.cover.wrapping_mul(ONE_PIXEL * 2));

            let area = cover.wrapping_sub(cell.area);

            if area != 0 && cell.x >= rasteriser.min_ex {
                plane.accumulate_oversampled_span(y, cell.x as i16, 1, apply_fill_rule(area, fill_rule) as u8);
            }

            x = cell.x + 1;
            cell_index = cell.next;
        }

        if cover != 0 {
            let coverage = apply_fill_rule(cover, fill_rule);
            plane.accumulate_oversampled_span(y, x as i16, (rasteriser.max_ex - x) as u16, coverage as u8);
        }
    }
}
