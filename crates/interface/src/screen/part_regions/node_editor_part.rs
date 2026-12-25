use crate::screen::docked_shelf::DockedShelf;
use crate::layout::header_side::HeaderSide;
use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::layout::region_view::RegionView;
use crate::node_editor::node_editor_colours::canvas_back;
use crate::node_editor::node_editor_region::NodeEditorRegion;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use crate::screen::area_family::AreaFamily;
use crate::screen::part_region::{PartRegion, append_laid_out, is_region_placed};
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::kept_region::KeptRegion;
use crate::tree::placed_tree::PlacedTree;

#[derive(Clone)]
pub struct AnimatedNodeEditor {
    pub region: NodeEditorRegion,
    pub kind: NodeEditorKind,
    animating: bool,
}

impl AnimatedNodeEditor {
    pub fn of_kind(kind: NodeEditorKind) -> AnimatedNodeEditor {
        AnimatedNodeEditor { region: NodeEditorRegion::of_kind(kind), kind, animating: false }
    }

    pub fn animate_insert_offset(&mut self, offsets: Vec<(i32, f32)>) {
        self.region.animate_insert_offset(offsets);
        self.animating = true;
    }
}

impl PartRegion for AnimatedNodeEditor {
    part_region_identity!();

    fn family(&self) -> AreaFamily {
        AreaFamily::Nodes(self.kind)
    }

    fn docked_shelf(&self) -> Option<DockedShelf> {
        (self.kind == NodeEditorKind::Compositor).then_some(DockedShelf::Compositor)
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
        Some(PartTreeView::of_sections(self.region.part_tree(), Some(canvas_back())))
    }

    fn panel_trees(&self) -> Vec<&KeptRegion> {
        self.region.panel_trees()
    }

    fn header_trees(&self) -> Vec<&PlacedTree> {
        self.region.header_trees()
    }

    fn sidebar_shown(&self) -> Option<bool> {
        Some(self.region.shows_sidebar())
    }

    fn toggle_sidebar(&mut self) -> bool {
        let shown = self.region.shows_sidebar();

        self.region.set_shows_sidebar(!shown);

        true
    }

    fn draws_region_frames(&self) -> bool {
        true
    }

    fn adopt_region_rects(&mut self, placed: &[PlacedRegion]) {
        let shows_sidebar = is_region_placed(placed, RegionType::Ui);

        self.region.set_header_side(HeaderSide::of_placed(placed));

        if self.region.shows_sidebar() != shows_sidebar {
            self.region.set_shows_sidebar(shows_sidebar);
        }
    }

    fn panel_order(&self) -> &[String] {
        self.region.panel_order()
    }

    fn restore_panel_order(&mut self, order: Vec<String>) {
        self.region.restore_panel_order(order)
    }

    fn wants_frames(&self) -> bool {
        self.animating
    }

    fn advance_time(&mut self, elapsed_seconds: f32) -> RegionReply {
        self.animating = self.region.advance_animation(elapsed_seconds);

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn hovered_tooltip(&self) -> Option<String> {
        self.region.hovered_tooltip().map(str::to_owned)
    }

    fn set_shows_menus(&mut self, shows_menus: bool) {
        self.region.set_shows_menus(shows_menus);
    }
}
