use crate::animation_editors::animation_snapshot::FrameRange;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
use std::any::Any;
use std::collections::HashMap;

use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::{PlacedRegion, PreviewPlacement, RegionType};
use crate::layout::region_view::RegionView;
use crate::screen::area_family::AreaFamily;
use crate::screen::docked_shelf::DockedShelf;
use crate::screen::draw_list_translation::{append_translated, translated_targets};
use crate::screen::part_tree_view::PartTreeView;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::tree::kept_region::KeptRegion;
use crate::tree::placed_tree::PlacedTree;

pub trait PartRegion: Any + Send {
    fn box_clone(&self) -> Box<dyn PartRegion>;

    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn family(&self) -> AreaFamily;

    fn respond(&mut self, event: &RegionEvent) -> RegionReply;

    fn needs_paint(&self) -> bool;

    fn forget_painting(&mut self);

    fn note_painted(&mut self);

    fn reads_of(&self, region: RegionType) -> Vec<DataKey>;

    fn append_translated_items(
        &mut self,
        target: &mut Vec<DrawItem>,
        view: &RegionView,
        content: PointRect,
        atlas: &mut TextMeasure,
    ) -> Vec<HitTarget>;

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        None
    }

    fn panel_trees(&self) -> Vec<&KeptRegion> {
        Vec::new()
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        Vec::new()
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        Vec::new()
    }

    fn control_reads(&self) -> HashMap<String, Vec<DataKey>> {
        let mut reads: HashMap<String, Vec<DataKey>> = HashMap::new();
        let placed = self.header_trees().into_iter().chain(self.body_trees()).flat_map(|tree| tree.widget_reads());
        let panels = self.panel_trees();
        let kept = panels.iter().flat_map(|kept| kept.widget_reads().iter());

        for widget in placed.chain(kept) {
            reads.entry(widget.control_id.clone()).or_default().extend_from_slice(&widget.reads);
        }

        reads
    }

    fn docked_shelf(&self) -> Option<DockedShelf> {
        None
    }

    fn draws_scene_view(&self) -> bool {
        false
    }

    fn adopt_editor(&mut self, _editor: &ScreenEditor) -> bool {
        false
    }

    fn sidebar_shown(&self) -> Option<bool> {
        None
    }

    fn toggle_sidebar(&mut self) -> bool {
        false
    }

    fn draws_region_frames(&self) -> bool {
        false
    }

    fn preview_placement(&self) -> Option<PreviewPlacement> {
        None
    }

    fn adopt_region_rects(&mut self, _placed: &[PlacedRegion]) {}

    fn panel_order(&self) -> &[String] {
        &[]
    }

    fn restore_panel_order(&mut self, _order: Vec<String>) {}

    fn wants_frames(&self) -> bool {
        false
    }

    fn shared_frames(&self) -> Option<FrameRange> {
        None
    }

    fn adopt_shared_frames(&mut self, _frames: FrameRange) {}

    fn visible_frames(&self) -> Option<FrameRange> {
        None
    }

    fn advance_time(&mut self, _elapsed_seconds: f32) -> RegionReply {
        RegionReply::default()
    }

    fn passes_through(&self) -> bool {
        false
    }

    fn hovered_tooltip(&self) -> Option<String> {
        None
    }

    fn holds_dialog(&self) -> bool {
        false
    }

    fn takes_pointer_at(&self, _point: RegionPoint) -> bool {
        true
    }

    fn hide_header(&mut self) {}

    fn set_shows_menus(&mut self, _shows_menus: bool) {}

    fn visible_tabs(&self) -> Option<Vec<(PropertiesTab, bool)>> {
        None
    }

    fn toggle_visible_tab(&mut self, _tab: PropertiesTab) -> bool {
        false
    }

    fn shows_execute_when_header_hidden(&self) -> bool {
        false
    }
}

pub fn typed_part<T: PartRegion>(region: &dyn PartRegion) -> Option<&T> {
    region.as_any().downcast_ref::<T>()
}

pub fn typed_part_mut<T: PartRegion>(region: &mut dyn PartRegion) -> Option<&mut T> {
    region.as_any_mut().downcast_mut::<T>()
}

pub(crate) fn is_region_placed(placed: &[PlacedRegion], region: RegionType) -> bool {
    placed.iter().any(|shown| shown.region == region && shown.rect.is_some())
}

pub fn append_laid_out(target: &mut Vec<DrawItem>, laid: &LaidOutRegion, content: PointRect) -> Vec<HitTarget> {
    append_translated(target, &laid.draw, content);

    translated_targets(&laid.hits.targets, content)
}
