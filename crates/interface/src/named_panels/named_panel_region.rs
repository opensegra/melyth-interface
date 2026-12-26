use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use crate::named_panels::named_panel::NamedPanel;
use crate::named_panels::named_panel_reading::NamedPanelShown;
use crate::viewport_chrome::popover_block::PopoverBlock;

pub struct NamedPanelRegion {
    shown: NamedPanelShown,
    block: PopoverBlock,
    focuses_name: bool,
    opening_reply: Option<RegionReply>,
}

impl NamedPanelRegion {
    pub fn new(panel: NamedPanel) -> Self {
        Self {
            shown: NamedPanelShown::default(),
            block: PopoverBlock::new(panel.width_units()),
            focuses_name: panel.asks_for_one_name(),
            opening_reply: None,
        }
    }

    pub fn adopt(&mut self, shown: NamedPanelShown) {
        if shown == self.shown {
            return;
        }

        self.shown = shown;
        self.block.forget_layout();
    }

    pub fn preferred_size(&self, atlas: &mut TextMeasure) -> (f32, f32) {
        self.block.preferred_size(&self.shown.layout, atlas)
    }

    pub fn control_rect(&self, control_id: &str) -> Option<PointRect> {
        self.block.hits().targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
    }

    fn name_control(&self) -> Option<String> {
        self.block
            .hits()
            .targets
            .iter()
            .find(|target| target.enabled && matches!(target.action, HitAction::SetProperty { .. }))
            .map(|target| target.control_id.clone())
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if std::mem::take(&mut self.focuses_name) {
            self.block.laid_out((&self.shown.layout, &self.shown.values), view, atlas);

            if let Some(control_id) = self.name_control() {
                self.opening_reply = Some(self.block.edit_named_field(&control_id));
            }
        }

        self.block.laid_out((&self.shown.layout, &self.shown.values), view, atlas)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = self.block.respond(event);

        if let Some(opening) = self.opening_reply.take() {
            reply.commands.splice(0..0, opening.commands);
            reply.redraw = true;
        }

        reply
    }
}
