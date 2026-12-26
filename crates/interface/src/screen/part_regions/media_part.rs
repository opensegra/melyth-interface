use crate::animation_editors::animation_snapshot::FrameRange;
use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::header_side::HeaderSide;
use crate::layout::region_frame::{PlacedRegion, PreviewPlacement, RegionAlignment, RegionType};
use crate::layout::region_view::RegionView;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::media_editors::media_editor_region::MediaEditorRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::{PartRegion, append_laid_out, is_region_placed};
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::placed_tree::PlacedTree;

#[derive(Clone)]
pub struct MediaPartRegion {
    pub kind: MediaEditorKind,
    pub region: MediaEditorRegion,
}

impl MediaPartRegion {
    pub fn of_kind(kind: MediaEditorKind) -> MediaPartRegion {
        MediaPartRegion { kind, region: MediaEditorRegion::default() }
    }
}

impl PartRegion for MediaPartRegion {
    part_region_identity!();

    fn family(&self) -> AreaFamily {
        AreaFamily::Media(self.kind)
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn preview_placement(&self) -> Option<PreviewPlacement> {
        Some(self.region.snapshot().preview_placement())
    }

    fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        self.region.respond(event)
    }

    fn needs_paint(&self) -> bool {
        self.region.needs_paint()
    }

    fn forget_painting(&mut self) {
        self.region.forget_painting()
    }

    fn note_painted(&mut self) {
        self.region.note_painted()
    }

    fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        self.region.reads_of(region)
    }

    fn append_translated_items(
        &mut self,
        target: &mut Vec<DrawItem>,
        view: &RegionView,
        content: PointRect,
        atlas: &mut TextMeasure,
    ) -> Vec<HitTarget> {
        let laid = self.region.laid_out(view, atlas);

        append_laid_out(target, laid, content)
    }

    fn part_tree(&self) -> Option<PartTreeView<'_>> {
        Some(PartTreeView::of_sections(self.region.part_tree(), None))
    }

    fn body_trees(&self) -> Vec<&PlacedTree> {
        self.region.body_trees()
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        self.region.header_trees()
    }

    fn passes_through(&self) -> bool {
        self.kind == MediaEditorKind::Clip
    }

    fn takes_pointer_at(&self, point: RegionPoint) -> bool {
        self.region.takes_pointer_at(point)
    }

    fn hovered_tooltip(&self) -> Option<String> {
        self.region.hovered_tooltip().map(str::to_owned)
    }

    fn hide_header(&mut self) {
        self.region.hide_header()
    }

    fn shared_frames(&self) -> Option<FrameRange> {
        self.region.shared_frames()
    }

    fn adopt_shared_frames(&mut self, frames: FrameRange) {
        self.region.adopt_shared_frames(frames);
    }

    fn visible_frames(&self) -> Option<FrameRange> {
        self.region.visible_frames()
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        self.region.set_shows_menus(shows_menus);
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let footer_on_top =
            placed.iter().any(|shown| shown.region == RegionType::Footer && shown.alignment == RegionAlignment::Top);

        self.region.adopt_region_sides(HeaderSide::of_placed(placed) == HeaderSide::Bottom, footer_on_top);
        self.region.adopt_side_regions(
            is_region_placed(placed, RegionType::Tools),
            is_region_placed(placed, RegionType::Ui),
            is_region_placed(placed, RegionType::Footer),
        );
    }
}
