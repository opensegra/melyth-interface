use crate::glyph_raster::glyph_outline::OutlineVector;

pub const PIXEL_BITS: i32 = 8;
pub const ONE_PIXEL: i32 = 1 << PIXEL_BITS;
const RENDER_POOL_BYTES: usize = 16384;
const CELL_BYTES: usize = 24;
const CELL_POINTER_BYTES: usize = 8;
pub const CELL_POOL_CAPACITY: usize = RENDER_POOL_BYTES / CELL_BYTES;

const CELL_MAX_X_VALUE: i32 = i32::MAX;
const CUBIC_ARC_STACK_LENGTH: usize = 16 * 3 + 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RasterStop {
    InvalidOutline,
    CellPoolOverflow,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct CoverageCell {
    pub x: i32,
    pub cover: i32,
    pub area: i32,
    pub next: usize,
}

pub struct CellRasteriser {
    pub cells: Vec<CoverageCell>,
    pub row_cells: Vec<usize>,
    pub cell_null: usize,
    pub cell_free: usize,
    pub cell_current: usize,
    pub min_ex: i32,
    pub max_ex: i32,
    pub min_ey: i32,
    pub max_ey: i32,
    pub count_ey: i32,
    pub x: i64,
    pub y: i64,
}

fn truncate_to_cell(position: i64) -> i32 {
    (position >> PIXEL_BITS) as i32
}

fn fraction_in_cell(position: i64) -> i32 {
    (position & i64::from(ONE_PIXEL - 1)) as i32
}

fn upscale(position_26_6: i64) -> i64 {
    position_26_6.wrapping_mul(i64::from(ONE_PIXEL >> 6))
}

fn upscale_vector(point: OutlineVector) -> OutlineVector {
    OutlineVector { x: upscale(point.x), y: upscale(point.y) }
}

fn divide_by_reciprocal(numerator: i64, reciprocal: i64) -> i32 {
    ((numerator as u64).wrapping_mul(reciprocal as u64) >> 32) as i32
}

fn shift_left_unsigned(position: i64, shift: i32) -> i64 {
    ((position as u64) << shift) as i64
}

fn split_cubic_coordinates(coordinates: [i64; 4]) -> [i64; 7] {
    let mut first_pair = coordinates[0] + coordinates[1];
    let middle_pair = coordinates[1] + coordinates[2];
    let mut last_pair = coordinates[2] + coordinates[3];
    let fifth = last_pair >> 1;

    last_pair += middle_pair;

    let fourth = last_pair >> 2;
    let first = first_pair >> 1;

    first_pair += middle_pair;

    let second = first_pair >> 2;
    let third = (first_pair + last_pair) >> 3;

    [coordinates[0], first, second, third, fourth, fifth, coordinates[3]]
}

fn split_cubic(base: &mut [OutlineVector]) {
    let split_x = split_cubic_coordinates([base[0].x, base[1].x, base[2].x, base[3].x]);
    let split_y = split_cubic_coordinates([base[0].y, base[1].y, base[2].y, base[3].y]);

    for (index, point) in base.iter_mut().take(7).enumerate() {
        point.x = split_x[index];
        point.y = split_y[index];
    }
}

impl CellRasteriser {
    pub fn new() -> Self {
        let cell_null = CELL_POOL_CAPACITY - 1;
        let mut cells = vec![CoverageCell::default(); CELL_POOL_CAPACITY];

        cells[cell_null] = CoverageCell { x: CELL_MAX_X_VALUE, cover: 0, area: 0, next: cell_null };

        Self {
            cells,
            row_cells: Vec::new(),
            cell_null,
            cell_free: 0,
            cell_current: cell_null,
            min_ex: 0,
            max_ex: 0,
            min_ey: 0,
            max_ey: 0,
            count_ey: 0,
            x: 0,
            y: 0,
        }
    }

    pub fn begin_band(&mut self, min_ex: i32, max_ex: i32, min_ey: i32, max_ey: i32) {
        self.min_ex = min_ex;
        self.max_ex = max_ex;
        self.min_ey = min_ey;
        self.max_ey = max_ey;
        self.count_ey = max_ey - min_ey;

        let row_count = self.count_ey as usize;

        self.row_cells.clear();
        self.row_cells.resize(row_count, self.cell_null);
        self.cell_free = (row_count * CELL_POINTER_BYTES).div_ceil(CELL_BYTES);
        self.cell_current = self.cell_null;
    }

    fn integrate(&mut self, cover_delta: i32, area_factor: i32) {
        let cell = &mut self.cells[self.cell_current];

        cell.cover = cell.cover.wrapping_add(cover_delta);
        cell.area = cell.area.wrapping_add(cover_delta.wrapping_mul(area_factor));
    }

    fn set_cell(&mut self, ex: i32, ey: i32) -> Result<(), RasterStop> {
        let ey_index = ey.wrapping_sub(self.min_ey);
        if ey_index < 0 || ey_index >= self.count_ey || ex >= self.max_ex {
            self.cell_current = self.cell_null;
            return Ok(());
        }

        let ex = ex.max(self.min_ex - 1);
        let row = ey_index as usize;
        let mut previous: Option<usize> = None;
        let mut candidate = self.row_cells[row];

        loop {
            let cell = self.cells[candidate];
            if cell.x > ex {
                break;
            }
            if cell.x == ex {
                self.cell_current = candidate;
                return Ok(());
            }

            previous = Some(candidate);
            candidate = cell.next;
        }

        let allocated = self.cell_free;

        self.cell_free += 1;
        if allocated >= self.cell_null {
            return Err(RasterStop::CellPoolOverflow);
        }

        self.cells[allocated] = CoverageCell { x: ex, cover: 0, area: 0, next: candidate };
        match previous {
            Some(previous_cell) => self.cells[previous_cell].next = allocated,
            None => self.row_cells[row] = allocated,
        }

        self.cell_current = allocated;

        Ok(())
    }

    fn render_line(&mut self, to_x: i64, to_y: i64) -> Result<(), RasterStop> {
        let mut ey1 = truncate_to_cell(self.y);
        let ey2 = truncate_to_cell(to_y);
        if (ey1 >= self.max_ey && ey2 >= self.max_ey) || (ey1 < self.min_ey && ey2 < self.min_ey) {
            self.x = to_x;
            self.y = to_y;

            return Ok(());
        }

        let mut ex1 = truncate_to_cell(self.x);
        let ex2 = truncate_to_cell(to_x);
        let mut fx1 = fraction_in_cell(self.x);
        let mut fy1 = fraction_in_cell(self.y);
        let dx = to_x - self.x;
        let dy = to_y - self.y;
        let one_pixel = i64::from(ONE_PIXEL);
        if ex1 == ex2 && ey1 == ey2 {
            self.integrate(fraction_in_cell(to_y) - fy1, fx1 + fraction_in_cell(to_x));
            self.x = to_x;
            self.y = to_y;

            return Ok(());
        }
        if dy == 0 {
            self.set_cell(ex2, ey2)?;
            self.x = to_x;
            self.y = to_y;

            return Ok(());
        } else if dx == 0 {
            if dy > 0 {
                loop {
                    let fy2 = ONE_PIXEL;

                    self.integrate(fy2 - fy1, fx1 * 2);
                    fy1 = 0;
                    ey1 += 1;
                    self.set_cell(ex1, ey1)?;

                    if ey1 == ey2 {
                        break;
                    }
                }
            } else {
                loop {
                    let fy2 = 0;

                    self.integrate(fy2 - fy1, fx1 * 2);
                    fy1 = ONE_PIXEL;
                    ey1 -= 1;
                    self.set_cell(ex1, ey1)?;

                    if ey1 == ey2 {
                        break;
                    }
                }
            }
        } else {
            let mut product = dx * i64::from(fy1) - dy * i64::from(fx1);
            let dx_reciprocal = if ex1 != ex2 { 0xFFFF_FFFF_i64 / dx } else { 0 };
            let dy_reciprocal = if ey1 != ey2 { 0xFFFF_FFFF_i64 / dy } else { 0 };

            loop {
                if product - dx * one_pixel > 0 && product <= 0 {
                    let fx2 = 0;
                    let fy2 = divide_by_reciprocal(-product, -dx_reciprocal);

                    product -= dy * one_pixel;
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    fx1 = ONE_PIXEL;
                    fy1 = fy2;
                    ex1 -= 1;
                } else if product - dx * one_pixel + dy * one_pixel > 0 && product - dx * one_pixel <= 0 {
                    product -= dx * one_pixel;

                    let fx2 = divide_by_reciprocal(-product, dy_reciprocal);
                    let fy2 = ONE_PIXEL;

                    self.integrate(fy2 - fy1, fx1 + fx2);
                    fx1 = fx2;
                    fy1 = 0;
                    ey1 += 1;
                } else if product + dy * one_pixel >= 0 && product - dx * one_pixel + dy * one_pixel <= 0 {
                    product += dy * one_pixel;

                    let fx2 = ONE_PIXEL;
                    let fy2 = divide_by_reciprocal(product, dx_reciprocal);

                    self.integrate(fy2 - fy1, fx1 + fx2);
                    fx1 = 0;
                    fy1 = fy2;
                    ex1 += 1;
                } else {
                    let fx2 = divide_by_reciprocal(product, -dy_reciprocal);
                    let fy2 = 0;

                    product += dx * one_pixel;
                    self.integrate(fy2 - fy1, fx1 + fx2);
                    fx1 = fx2;
                    fy1 = ONE_PIXEL;
                    ey1 -= 1;
                }

                self.set_cell(ex1, ey1)?;

                if ex1 == ex2 && ey1 == ey2 {
                    break;
                }
            }
        }

        let fx2 = fraction_in_cell(to_x);
        let fy2 = fraction_in_cell(to_y);

        self.integrate(fy2 - fy1, fx1 + fx2);

        self.x = to_x;
        self.y = to_y;

        Ok(())
    }

    fn arc_misses_band(&self, arc: &[OutlineVector]) -> bool {
        arc.iter().all(|point| truncate_to_cell(point.y) >= self.max_ey)
            || arc.iter().all(|point| truncate_to_cell(point.y) < self.min_ey)
    }

    pub fn render_conic(&mut self, control: OutlineVector, to: OutlineVector) -> Result<(), RasterStop> {
        let p0 = OutlineVector { x: self.x, y: self.y };
        let p1 = upscale_vector(control);
        let p2 = upscale_vector(to);
        if self.arc_misses_band(&[p0, p1, p2]) {
            self.x = p2.x;
            self.y = p2.y;

            return Ok(());
        }

        let bx = p1.x - p0.x;
        let by = p1.y - p0.y;
        let ax = p2.x - p1.x - bx;
        let ay = p2.y - p1.y - by;
        let mut deviation = ax.abs().max(ay.abs());
        if deviation <= i64::from(ONE_PIXEL / 4) {
            return self.render_line(p2.x, p2.y);
        }

        let mut shift: i32 = 16;

        loop {
            deviation >>= 2;
            shift -= 1;

            if deviation <= i64::from(ONE_PIXEL / 4) {
                break;
            }
        }

        let mut count: u32 = 0x10000_u32 >> shift;
        let mut rx = shift_left_unsigned(ax, shift + shift);
        let mut ry = shift_left_unsigned(ay, shift + shift);
        let mut qx = shift_left_unsigned(bx, shift + 17).wrapping_add(rx);
        let mut qy = shift_left_unsigned(by, shift + 17).wrapping_add(ry);

        rx = rx.wrapping_mul(2);
        ry = ry.wrapping_mul(2);

        let mut px = shift_left_unsigned(p0.x, 32);
        let mut py = shift_left_unsigned(p0.y, 32);

        loop {
            px = px.wrapping_add(qx);
            py = py.wrapping_add(qy);
            qx = qx.wrapping_add(rx);
            qy = qy.wrapping_add(ry);
            self.render_line(px >> 32, py >> 32)?;
            count -= 1;

            if count == 0 {
                break;
            }
        }

        Ok(())
    }

    pub fn render_cubic(
        &mut self,
        control1: OutlineVector,
        control2: OutlineVector,
        to: OutlineVector,
    ) -> Result<(), RasterStop> {
        let mut arc = [OutlineVector::default(); CUBIC_ARC_STACK_LENGTH];

        arc[0] = upscale_vector(to);
        arc[1] = upscale_vector(control2);
        arc[2] = upscale_vector(control1);
        arc[3] = OutlineVector { x: self.x, y: self.y };
        if self.arc_misses_band(&arc[..4]) {
            self.x = arc[0].x;
            self.y = arc[0].y;

            return Ok(());
        }

        let half_pixel = i64::from(ONE_PIXEL / 2);
        let mut top = 0_usize;

        loop {
            let segment = &arc[top..top + 4];
            if (2 * segment[0].x - 3 * segment[1].x + segment[3].x).abs() > half_pixel
                || (2 * segment[0].y - 3 * segment[1].y + segment[3].y).abs() > half_pixel
                || (segment[0].x - 3 * segment[2].x + 2 * segment[3].x).abs() > half_pixel
                || (segment[0].y - 3 * segment[2].y + 2 * segment[3].y).abs() > half_pixel
            {
                split_cubic(&mut arc[top..]);
                top += 3;
                continue;
            }

            self.render_line(arc[top].x, arc[top].y)?;
            if top == 0 {
                return Ok(());
            }

            top -= 3;
        }
    }

    pub fn move_to(&mut self, to: OutlineVector) -> Result<(), RasterStop> {
        let x = upscale(to.x);
        let y = upscale(to.y);

        self.set_cell(truncate_to_cell(x), truncate_to_cell(y))?;

        self.x = x;
        self.y = y;

        Ok(())
    }

    pub fn line_to(&mut self, to: OutlineVector) -> Result<(), RasterStop> {
        self.render_line(upscale(to.x), upscale(to.y))
    }
}
