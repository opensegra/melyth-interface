use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::ops::Range;

use crate::render_interface_painter::paint_batch::PaintSegment;
use crate::render_interface_painter::paint_instance::PaintInstance;
use crate::render_interface_painter::pixel_clip::{PixelClip, PixelScissor};

pub const BACKGROUND_SLOT: u32 = 0;
const TILE_PIXELS: f32 = 64.0;

#[derive(Clone, Debug)]
struct RetainedWidget {
    instances: Range<u32>,
    segments: Vec<PaintSegment>,
    bounds: PixelClip,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameDamage {
    pub clip: PixelClip,
    pub scissor: PixelScissor,
}

#[derive(Debug)]
pub struct RetainedWidgets {
    size_pixels: (u32, u32),
    widgets: BTreeMap<u64, RetainedWidget>,
    widgets_by_tile: HashMap<(u32, u32), Vec<u64>>,
    damaged_widgets: BTreeSet<u64>,
    instances: Vec<PaintInstance>,
    free_ranges: Vec<Range<u32>>,
    changed_ranges: Vec<Range<u32>>,
    damage: Option<PixelClip>,
    every_instance_changed: bool,
    drawn_segments: Vec<PaintSegment>,
}

impl RetainedWidgets {
    pub fn new(size_pixels: (u32, u32)) -> RetainedWidgets {
        RetainedWidgets {
            size_pixels,
            widgets: BTreeMap::new(),
            widgets_by_tile: HashMap::new(),
            damaged_widgets: BTreeSet::new(),
            instances: vec![PaintInstance::default()],
            free_ranges: Vec::new(),
            changed_ranges: Vec::new(),
            damage: Some(PixelClip::covering_target(size_pixels)),
            every_instance_changed: true,
            drawn_segments: Vec::new(),
        }
    }

    pub fn size_pixels(&self) -> (u32, u32) {
        self.size_pixels
    }

    pub fn instances(&self) -> &[PaintInstance] {
        &self.instances
    }

    pub fn instance_count(&self) -> usize {
        self.instances.len()
    }

    pub fn widget_count(&self) -> usize {
        self.widgets.len()
    }

    pub fn widget_instances(&self, widget: u64) -> Option<Range<u32>> {
        self.widgets.get(&widget).map(|kept| kept.instances.clone())
    }

    pub fn set_widget(
        &mut self,
        widget: u64,
        instances: &[PaintInstance],
        segments: &[PaintSegment],
        bounds: PixelClip,
    ) {
        let count = instances.len() as u32;
        let previous = self.widgets.remove(&widget);

        if let Some(kept) = &previous {
            self.unindex_widget(widget, kept.bounds);
        }

        let start = match &previous {
            Some(kept) if kept.instances.end - kept.instances.start == count => kept.instances.start,
            Some(kept) => {
                self.release_range(kept.instances.clone());
                self.reserve_range(count)
            }
            None => self.reserve_range(count),
        };
        let range = start..start + count;

        self.instances[range.start as usize..range.end as usize].copy_from_slice(instances);
        self.mark_changed(range.clone());
        if let Some(kept) = previous {
            self.mark_damaged(kept.bounds);
        }

        self.mark_damaged(bounds);

        let segments = segments
            .iter()
            .map(|segment| PaintSegment {
                instances: segment.instances.start + start..segment.instances.end + start,
                ..segment.clone()
            })
            .collect();

        self.index_widget(widget, bounds);
        self.widgets.insert(widget, RetainedWidget { instances: range, segments, bounds });
    }

    pub fn remove_widget(&mut self, widget: u64) {
        let Some(removed) = self.widgets.remove(&widget) else { return };

        self.unindex_widget(widget, removed.bounds);
        self.release_range(removed.instances);
        self.mark_damaged(removed.bounds);
    }

    pub fn resized(&mut self, size_pixels: (u32, u32)) {
        self.size_pixels = size_pixels;
        self.damage = Some(PixelClip::covering_target(size_pixels));
    }

    pub fn damage_whole(&mut self) {
        self.mark_damaged(PixelClip::covering_target(self.size_pixels));
    }

    pub fn take_damage(&mut self) -> Option<FrameDamage> {
        let clip = self.damage.take()?.intersected(&PixelClip::covering_target(self.size_pixels));
        let scissor = clip.scissor();
        if clip.is_empty() || scissor.width == 0 || scissor.height == 0 {
            return None;
        }

        Some(FrameDamage { clip, scissor })
    }

    pub fn set_background(&mut self, instance: PaintInstance) {
        self.instances[BACKGROUND_SLOT as usize] = instance;
        self.mark_changed(BACKGROUND_SLOT..BACKGROUND_SLOT + 1);
    }

    pub fn change_every_instance(&mut self) {
        self.every_instance_changed = true;
    }

    pub fn take_uploads(&mut self) -> Vec<Range<u32>> {
        if self.every_instance_changed {
            self.every_instance_changed = false;
            self.changed_ranges.clear();

            let every_instance = 0..self.instances.len() as u32;

            return vec![every_instance];
        }

        std::mem::take(&mut self.changed_ranges)
    }

    pub fn segments_in(&mut self, damage: &FrameDamage) -> (u32, &[PaintSegment]) {
        self.damaged_widgets.clear();
        self.drawn_segments.clear();

        for tile in tiles_of(damage.clip) {
            if let Some(listed) = self.widgets_by_tile.get(&tile) {
                self.damaged_widgets.extend(listed.iter().copied());
            }
        }

        let mut widgets_drawn = 0;
        let damaged = self.damaged_widgets.iter().filter_map(|id| self.widgets.get(id));

        for widget in damaged.filter(|widget| widget.bounds.overlaps(&damage.clip)) {
            widgets_drawn += 1;

            for segment in &widget.segments {
                let clipped = scissor_intersection(segment.scissor, damage.scissor);
                if clipped.width == 0 || clipped.height == 0 {
                    continue;
                }

                self.drawn_segments.push(PaintSegment { scissor: clipped, ..segment.clone() });
            }
        }

        (widgets_drawn, &self.drawn_segments)
    }

    fn index_widget(&mut self, widget: u64, bounds: PixelClip) {
        for tile in tiles_of(bounds) {
            self.widgets_by_tile.entry(tile).or_default().push(widget);
        }
    }

    fn unindex_widget(&mut self, widget: u64, bounds: PixelClip) {
        for tile in tiles_of(bounds) {
            if let Some(listed) = self.widgets_by_tile.get_mut(&tile) {
                listed.retain(|listed_widget| *listed_widget != widget);
            }
        }
    }

    fn reserve_range(&mut self, count: u32) -> u32 {
        if let Some(position) = self.free_ranges.iter().position(|free| free.end - free.start == count) {
            return self.free_ranges.swap_remove(position).start;
        }

        let start = self.instances.len() as u32;

        self.instances.resize(self.instances.len() + count as usize, PaintInstance::default());

        start
    }

    fn release_range(&mut self, released: Range<u32>) {
        if released.is_empty() {
            return;
        }

        self.free_ranges.push(released);
    }

    fn mark_changed(&mut self, range: Range<u32>) {
        if range.is_empty() {
            return;
        }

        if let Some(last) = self.changed_ranges.last_mut()
            && last.end == range.start
        {
            last.end = range.end;
            return;
        }

        self.changed_ranges.push(range);
    }

    fn mark_damaged(&mut self, bounds: PixelClip) {
        self.damage = Some(match self.damage {
            Some(damage) => PixelClip {
                min_x: damage.min_x.min(bounds.min_x),
                min_y: damage.min_y.min(bounds.min_y),
                max_x: damage.max_x.max(bounds.max_x),
                max_y: damage.max_y.max(bounds.max_y),
            },
            None => bounds,
        });
    }
}

fn tiles_of(bounds: PixelClip) -> impl Iterator<Item = (u32, u32)> {
    let first_x = (bounds.min_x.max(0.0) / TILE_PIXELS) as u32;
    let first_y = (bounds.min_y.max(0.0) / TILE_PIXELS) as u32;
    let last_x = (bounds.max_x.max(0.0) / TILE_PIXELS) as u32;
    let last_y = (bounds.max_y.max(0.0) / TILE_PIXELS) as u32;

    (first_y..=last_y).flat_map(move |tile_y| (first_x..=last_x).map(move |tile_x| (tile_x, tile_y)))
}

fn scissor_intersection(first: PixelScissor, second: PixelScissor) -> PixelScissor {
    let x = first.x.max(second.x);
    let y = first.y.max(second.y);
    let right = (first.x + first.width).min(second.x + second.width);
    let bottom = (first.y + first.height).min(second.y + second.height);

    PixelScissor { x, y, width: right.saturating_sub(x), height: bottom.saturating_sub(y) }
}
