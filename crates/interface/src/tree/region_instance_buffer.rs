use std::ops::Range;

use crate::tree::node_rect::TreeNodeRect;

#[derive(Clone, Debug)]
pub struct RegionInstanceBuffer<Item> {
    pub region_index: u32,
    pub instances: Vec<Item>,
    pub scroll_offset_y: f32,
    free_ranges: Vec<Range<u32>>,
    upload_ranges: Vec<Range<u32>>,
    damage: Vec<TreeNodeRect>,
}

impl<Item: Clone + Default> RegionInstanceBuffer<Item> {
    pub fn new(region_index: u32) -> RegionInstanceBuffer<Item> {
        RegionInstanceBuffer {
            region_index,
            instances: Vec::new(),
            scroll_offset_y: 0.0,
            free_ranges: Vec::new(),
            upload_ranges: Vec::new(),
            damage: Vec::new(),
        }
    }

    pub fn reserve_range(&mut self, count: u32) -> u32 {
        if let Some(position) = self.free_ranges.iter().position(|free| free.end - free.start == count) {
            return self.free_ranges.swap_remove(position).start;
        }

        let start = self.instances.len() as u32;

        self.instances.resize(self.instances.len() + count as usize, Item::default());

        start
    }

    pub fn release_range(&mut self, start: u32, count: u32) {
        if count == 0 {
            return;
        }

        let released = start..start + count;

        for instance in &mut self.instances[released.start as usize..released.end as usize] {
            *instance = Item::default();
        }

        self.mark_uploaded(released.clone());
        self.free_ranges.push(released);
    }

    pub fn mark_uploaded(&mut self, range: Range<u32>) {
        if let Some(last) = self.upload_ranges.last_mut()
            && last.end == range.start
        {
            last.end = range.end;
            return;
        }

        self.upload_ranges.push(range);
    }

    pub fn mark_damaged(&mut self, rect: TreeNodeRect) {
        self.damage.push(rect);
    }

    pub fn upload_ranges(&self) -> &[Range<u32>] {
        &self.upload_ranges
    }

    pub fn damage_rects(&self) -> &[TreeNodeRect] {
        &self.damage
    }

    pub fn clear_frame_changes(&mut self) {
        self.upload_ranges.clear();
        self.damage.clear();
    }

    pub fn memory_bytes(&self) -> usize {
        self.instances.capacity() * std::mem::size_of::<Item>()
            + (self.free_ranges.capacity() + self.upload_ranges.capacity()) * std::mem::size_of::<Range<u32>>()
            + self.damage.capacity() * std::mem::size_of::<TreeNodeRect>()
    }
}
