use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::panel_row::RegionLayout;
use crate::viewport_chrome::last_operation_layout::last_operation_values;
use crate::viewport_chrome::popover_block::PopoverBlock;
use crate::viewport_chrome::popover_transform::expanded_transform_values;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;

pub fn shown_values_of(snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    expanded_transform_values(&snapshot.panels.values)
}

fn values_of(popup: ViewportPopup, snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    match popup {
        ViewportPopup::LastOperation => last_operation_values(snapshot),
        _ => shown_values_of(snapshot),
    }
}

pub struct ViewportPopoverRegion {
    popup: ViewportPopup,
    snapshot: ViewportChromeSnapshot,
    layout: RegionLayout,
    values: HashMap<String, ShownValue>,
    block: PopoverBlock,
}

impl ViewportPopoverRegion {
    pub fn new(popup: ViewportPopup) -> Self {
        let snapshot = ViewportChromeSnapshot::default();

        Self {
            popup,
            layout: popup.layout_of(&snapshot),
            values: values_of(popup, &snapshot),
            snapshot,
            block: PopoverBlock::new(popup.width_units()),
        }
    }

    pub fn popup(&self) -> ViewportPopup {
        self.popup
    }

    pub fn layout(&self) -> &RegionLayout {
        &self.layout
    }

    pub fn snapshot(&self) -> &ViewportChromeSnapshot {
        &self.snapshot
    }

    pub fn adopt(&mut self, snapshot: ViewportChromeSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.layout = self.popup.layout_of(&snapshot);
        self.values = values_of(self.popup, &snapshot);
        self.snapshot = snapshot;
        self.block.forget_layout();
    }

    pub fn width_points(&self) -> f32 {
        self.block.width_points()
    }

    pub fn preferred_size(&self, atlas: &mut TextMeasure) -> (f32, f32) {
        self.block.preferred_size(&self.layout, atlas)
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        self.block.laid_out((&self.layout, &self.values), view, atlas)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        self.block.respond(event)
    }

    pub fn needs_paint(&self) -> bool {
        self.block.needs_paint()
    }

    pub fn note_painted(&mut self) {
        self.block.note_painted();
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.block.hovered_tooltip()
    }
}
