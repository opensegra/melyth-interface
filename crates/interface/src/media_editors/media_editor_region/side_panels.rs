use std::collections::HashMap;

use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::media_editors::clip_canvas_snapshot::ClipEditorView;
use crate::media_editors::media_editor_snapshot::{MediaEditor, ShownRegions, SidebarTab};
use crate::media_editors::sidebar_panels::{PanelSide, SidebarPanels};
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use melyth_interface_draw::point_rect::RegionPoint;

use super::{MediaEditorRegion, merge_reply};

fn keep_or_open_first(panels: &mut SidebarPanels, tabs: &[SidebarTab]) {
    if tabs.iter().any(|tab| tab.tab == panels.tab()) {
        return;
    }

    if let Some(first) = tabs.first() {
        panels.show_tab(&first.tab);
    }
}

impl MediaEditorRegion {
    pub fn sidebar_tab(&self) -> &str {
        self.sidebar.tab()
    }

    pub fn toolbar_tab(&self) -> &str {
        self.tool_panels.tab()
    }

    pub fn adopt_side_regions(&mut self, toolbar: bool, sidebar: bool, footer: bool) {
        let shown = ShownRegions { toolbar, sidebar, footer, ..self.snapshot.regions };

        if shown == self.snapshot.regions {
            return;
        }

        self.snapshot.regions = shown;
        self.forget_layout();
    }

    pub(super) fn edits_a_panel_field(&self) -> bool {
        self.sidebar.edits_a_field() || self.tool_panels.edits_a_field()
    }

    pub(super) fn regions_in_view(&self) -> ShownRegions {
        let regions = self.snapshot.regions;
        let has_side_regions =
            self.snapshot.editor() != MediaEditor::Clip || self.snapshot.header.clip_view == ClipEditorView::Clip;

        ShownRegions {
            toolbar: regions.toolbar && has_side_regions,
            sidebar: regions.sidebar && has_side_regions,
            scrubbing: timing_of(&self.snapshot).is_some_and(|timing| timing.shows_scrubbing_region),
            ..regions
        }
    }

    fn shows_tool_panels(&self) -> bool {
        self.regions_in_view().toolbar && self.snapshot.editor() == MediaEditor::Clip
    }

    pub(super) fn keep_shown_tabs(&mut self, sidebar_tabs: &[SidebarTab], toolbar_tabs: &[SidebarTab]) {
        keep_or_open_first(&mut self.sidebar, sidebar_tabs);
        keep_or_open_first(&mut self.tool_panels, toolbar_tabs);
    }

    pub fn adopt_side_panel_content(&mut self, content: &PropertiesContent) {
        let sidebar_changes = self.sidebar.adopt_content(content);
        let toolbar_changes = self.tool_panels.adopt_content(content);

        if sidebar_changes || toolbar_changes {
            self.forget_layout();
        }
    }

    pub fn side_panel_property_paths(&self) -> impl Iterator<Item = &String> {
        self.sidebar.property_paths().iter().chain(self.tool_panels.property_paths())
    }

    pub fn side_panels_need_values(&self, revision: u64) -> bool {
        (self.regions_in_view().sidebar && self.sidebar.needs_values(revision))
            || (self.shows_tool_panels() && self.tool_panels.needs_values(revision))
    }

    pub fn adopt_side_panel_values(&mut self, revision: u64, live: HashMap<String, LiveProperty>) {
        if self.shows_tool_panels() {
            self.tool_panels.adopt_values(revision, live.clone());
        }

        self.sidebar.adopt_values(revision, live);
    }

    pub(super) fn side_panels_need_paint(&self) -> bool {
        (self.regions_in_view().sidebar && self.sidebar.needs_paint())
            || (self.shows_tool_panels() && self.tool_panels.needs_paint())
    }

    pub(super) fn panels_at(&self, point: RegionPoint) -> Option<PanelSide> {
        if self.regions_in_view().sidebar && self.sidebar.contains(point) {
            return Some(PanelSide::Sidebar);
        }

        (self.shows_tool_panels() && self.tool_panels.contains(point)).then_some(PanelSide::Toolbar)
    }

    pub(super) fn respond_in_panels(&mut self, side: PanelSide, event: &RegionEvent, reply: &mut RegionReply) {
        let panels = match side {
            PanelSide::Sidebar => &mut self.sidebar,
            PanelSide::Toolbar => &mut self.tool_panels,
        };

        merge_reply(reply, panels.respond(event));
    }

    pub(super) fn respond_in_panels_at(&mut self, point: RegionPoint, event: &RegionEvent, reply: &mut RegionReply) {
        if let Some(side) = self.panels_at(point) {
            self.respond_in_panels(side, event, reply);
        }
    }

    pub(super) fn leave_panels(&mut self, event: &RegionEvent, reply: &mut RegionReply) {
        self.respond_in_panels(PanelSide::Sidebar, event, reply);
        self.respond_in_panels(PanelSide::Toolbar, event, reply);
    }
}
