const INITIAL_SIDE_PIXELS: u32 = 1024;
const MAXIMUM_SIDE_PIXELS: u32 = 4096;
const GLYPH_PADDING_PIXELS: u32 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtlasSlot {
    pub x_pixels: u32,
    pub y_pixels: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct AtlasShelf {
    top_pixels: u32,
    height_pixels: u32,
    next_x_pixels: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AtlasShelfPacker {
    coverage: Vec<u8>,
    side_pixels: u32,
    shelves: Vec<AtlasShelf>,
    next_shelf_top_pixels: u32,
}

impl AtlasShelfPacker {
    pub fn new() -> Self {
        Self {
            coverage: vec![0; (INITIAL_SIDE_PIXELS * INITIAL_SIDE_PIXELS) as usize],
            side_pixels: INITIAL_SIDE_PIXELS,
            shelves: Vec::new(),
            next_shelf_top_pixels: 0,
        }
    }

    pub fn coverage(&self) -> &[u8] {
        &self.coverage
    }

    pub fn side_pixels(&self) -> u32 {
        self.side_pixels
    }

    pub fn clear(&mut self) {
        *self = Self::new();
    }

    pub fn can_ever_hold(width_pixels: u32, height_pixels: u32) -> bool {
        width_pixels + GLYPH_PADDING_PIXELS <= MAXIMUM_SIDE_PIXELS
            && height_pixels + GLYPH_PADDING_PIXELS <= MAXIMUM_SIDE_PIXELS
    }

    pub fn reserve_slot(&mut self, width_pixels: u32, height_pixels: u32) -> Option<AtlasSlot> {
        let padded_width = width_pixels + GLYPH_PADDING_PIXELS;
        let padded_height = height_pixels + GLYPH_PADDING_PIXELS;

        loop {
            if let Some(slot) = self.place_on_shelf(padded_width, padded_height) {
                return Some(slot);
            }
            if self.side_pixels >= MAXIMUM_SIDE_PIXELS {
                return None;
            }

            self.grow_coverage();
        }
    }

    pub fn write_coverage(&mut self, slot: AtlasSlot, width_pixels: u32, bitmap: &[u8]) {
        let side = self.side_pixels as usize;
        let width = width_pixels as usize;
        if width == 0 {
            return;
        }

        for (row_index, bitmap_row) in bitmap.chunks_exact(width).enumerate() {
            let row_start = (slot.y_pixels as usize + row_index) * side + slot.x_pixels as usize;
            if let Some(atlas_row) = self.coverage.get_mut(row_start..row_start + width) {
                atlas_row.copy_from_slice(bitmap_row);
            }
        }
    }

    fn place_on_shelf(&mut self, padded_width: u32, padded_height: u32) -> Option<AtlasSlot> {
        let side = self.side_pixels;
        let best_shelf = self
            .shelves
            .iter_mut()
            .filter(|shelf| shelf.height_pixels >= padded_height && shelf.next_x_pixels + padded_width <= side)
            .min_by_key(|shelf| shelf.height_pixels);

        if let Some(shelf) = best_shelf {
            let slot = AtlasSlot { x_pixels: shelf.next_x_pixels, y_pixels: shelf.top_pixels };

            shelf.next_x_pixels += padded_width;

            return Some(slot);
        }

        if padded_width > side || self.next_shelf_top_pixels + padded_height > side {
            return None;
        }

        let slot = AtlasSlot { x_pixels: 0, y_pixels: self.next_shelf_top_pixels };

        self.shelves.push(AtlasShelf {
            top_pixels: self.next_shelf_top_pixels,
            height_pixels: padded_height,
            next_x_pixels: padded_width,
        });
        self.next_shelf_top_pixels += padded_height;

        Some(slot)
    }

    fn grow_coverage(&mut self) {
        let old_side = self.side_pixels as usize;
        let new_side = old_side * 2;
        let mut grown = vec![0; new_side * new_side];

        for (row_index, old_row) in self.coverage.chunks_exact(old_side).enumerate() {
            let row_start = row_index * new_side;
            grown[row_start..row_start + old_side].copy_from_slice(old_row);
        }

        self.coverage = grown;
        self.side_pixels = new_side as u32;
    }
}
