use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::region_frame::{
    PlacedRegion, RegionAlignment, RegionEdge, RegionFrames, RegionType, pixel_of_point,
};
use crate::layout::region_view::RegionView;
use crate::screen::area_widget_parts::AreaWidgetInputs;
use crate::screen::area_widget_tree::AreaWidgetTree;
use crate::screen::editor_part::EditorPart;
use crate::screen::paint_group::{PaintGroupId, ScreenPaint};
use crate::screen::part_work::{PartOutcome, PartWork};
use crate::screen::region_context_menu::RegionMenuKind;
use crate::screen::snapshot_read::{PendingReads, SnapshotRead};
use crate::screen::window_tree::WindowTree;
use crate::view_state::shown_changes::ShownChanges;
use melyth_action_values::data_keys::DataKey;
use melyth_foundation::part_workers::parts_prepare_off_thread;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use std::collections::{BTreeMap, BTreeSet};

use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::viewport_shelf::is_shelf_shown_at_first;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

use crate::screen::area_dock::{AreaDock, DOCK_KEEPS_AREA_POINTS, resized_height};
use crate::screen::area_operation_panel::AreaOperationPanel;
use crate::screen::area_spacing::{AREA_GAP_POINTS, AREA_TOP_INSET_POINTS};
use crate::screen::draw_list_translation::moved_event;
use crate::screen::part_region::{PartRegion, typed_part, typed_part_mut};
use crate::screen::part_region_factory::part_region_for;
use crate::screen::part_region_factory::region_frames_of;
use crate::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor};
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

pub struct ScreenArea {
    pub id: i64,
    pub editor: ScreenEditor,
    pub outer: PointRect,
    pub frame: PointRect,
    pub content: PointRect,
    region: Box<dyn PartRegion>,
    pub meets_window_top: bool,
    pub read_revision: Option<u64>,
    pub has_read: bool,
    pub bound_view: Option<u32>,
    pub dock: Option<AreaDock>,
    offered_shelf: Option<String>,
    shelf_visibility: BTreeMap<String, bool>,
    operation_panel: Option<AreaOperationPanel>,
    workspace_id: String,
    frames: RegionFrames,
    placed_regions: Vec<PlacedRegion>,
    pixels_per_point: f32,
    view: RegionView,
    translated: Option<Vec<DrawItem>>,
    targets: Store<HitTarget>,
    drawn: Vec<DrawItem>,
    widgets: AreaWidgetTree,
    repaints_every_widget: bool,
    reads_rebuilt: bool,
    region_generation: u64,
    translated_generation: Option<u64>,
    unprepared_change: bool,
    part_work: PartWork,
    pending_reads: PendingReads,
    shows_menus: bool,
}

impl ScreenArea {
    pub fn is_reached_by(&self, changes: &ShownChanges, read_through: Option<u64>) -> bool {
        changes.reaches_reader(read_through, |key| self.reads_key(key.key))
    }

    pub fn new(placed: &ScreenAreaFrame, pixels_per_point: f32, workspace_id: &str) -> Self {
        let (frame, content) = area_rects(&placed.editor, placed.rect, placed.meets_window_top);
        let view = RegionView { width_points: content.width, height_points: content.height, scroll_y_points: 0.0 };
        let region = part_region_for(&placed.editor, &view, placed.id);
        let frames = region_frames_of(&placed.editor, workspace_id, Some(content.width));

        let mut area = Self {
            id: placed.id,
            editor: placed.editor.clone(),
            outer: placed.rect,
            frame,
            content,
            region,
            meets_window_top: placed.meets_window_top,
            read_revision: None,
            has_read: false,
            bound_view: None,
            dock: None,
            offered_shelf: None,
            shelf_visibility: BTreeMap::new(),
            operation_panel: None,
            workspace_id: workspace_id.to_owned(),
            frames,
            placed_regions: Vec::new(),
            pixels_per_point,
            view,
            translated: None,
            targets: Store::new(),
            drawn: Vec::new(),
            widgets: AreaWidgetTree::default(),
            repaints_every_widget: true,
            reads_rebuilt: false,
            region_generation: 0,
            translated_generation: None,
            unprepared_change: false,
            part_work: PartWork::of_part(placed.editor.family().part()),
            pending_reads: PendingReads::default(),
            shows_menus: true,
        };

        area.place_regions();

        area
    }

    pub fn adopt_frame(&mut self, placed: &ScreenAreaFrame, pixels_per_point: f32) {
        if placed.editor != self.editor {
            if placed.editor.family() != self.editor.family() {
                self.frames = region_frames_of(&placed.editor, &self.workspace_id, Some(self.content.width));
            }

            self.region_mut().adopt_editor(&placed.editor);

            if self.part_work.part() != placed.editor.family().part() {
                self.part_work = PartWork::of_part(placed.editor.family().part());
            }

            self.editor = placed.editor.clone();
            self.region.forget_painting();
            self.read_revision = None;
        }

        let scale_changed = pixels_per_point != self.pixels_per_point;

        self.outer = placed.rect;
        self.meets_window_top = placed.meets_window_top;
        self.pixels_per_point = pixels_per_point;

        if !self.fit_rects() && scale_changed {
            self.place_regions();
        }
    }

    pub fn placed_regions(&self) -> &[PlacedRegion] {
        &self.placed_regions
    }

    pub fn is_region_shown(&self, region: RegionType) -> bool {
        self.frames.is_shown(region)
    }

    pub fn has_region(&self, region: RegionType) -> bool {
        self.frames.frame(region).is_some()
    }

    pub fn shows_operation_panel(&self) -> bool {
        self.region.family().hosts_operation_panel() && !self.frames.hides_operation_panel()
    }

    fn toggle_operation_panel(&mut self) -> bool {
        if !self.region.family().hosts_operation_panel() {
            return false;
        }

        self.frames.toggle_operation_panel();
        self.read_revision = None;
        self.place_regions();

        true
    }

    pub fn has_operation_panel_of(&self, revision: u64) -> bool {
        self.operation_panel.as_ref().is_some_and(|panel| panel.revision() == revision)
    }

    pub fn adopt_operation_panel(&mut self, panels: Option<ViewportPanelsSnapshot>, revision: u64) -> bool {
        match (panels, self.operation_panel.as_mut()) {
            (None, None) => false,
            (None, Some(_)) => {
                self.operation_panel = None;
                self.unprepared_change = true;

                true
            }
            (Some(panels), Some(panel)) => panel.adopt(panels, revision),
            (Some(panels), None) => {
                self.operation_panel = Some(AreaOperationPanel::new(panels, revision));

                true
            }
        }
    }

    fn operation_panel_rect(&self) -> PointRect {
        let window = self.placed_regions.iter().find(|placed| placed.region == RegionType::Window);
        let mut free = window.and_then(|placed| placed.rect).unwrap_or(self.content);

        for placed in self.placed_regions.iter().filter(|placed| placed.overlaps) {
            let Some(taken) = placed.rect else { continue };
            let (left, top, right, bottom) = (free.x, free.y, free.max_x(), free.max_y());
            let (left, top, right, bottom) = match placed.alignment {
                RegionAlignment::Left => (left.max(taken.max_x()), top, right, bottom),
                RegionAlignment::Right => (left, top, right.min(taken.x), bottom),
                RegionAlignment::Top => (left, top.max(taken.max_y()), right, bottom),
                RegionAlignment::Bottom => (left, top, right, bottom.min(taken.y)),
                RegionAlignment::None | RegionAlignment::Float => continue,
            };

            free = PointRect::new(left, top, (right - left).max(0.0), (bottom - top).max(0.0));
        }

        PointRect::new(free.x - self.content.x, free.y - self.content.y, free.width, free.height)
    }

    pub fn toggle_region(&mut self, region: RegionType) -> bool {
        if region == RegionType::Hud {
            return self.toggle_operation_panel();
        }
        if !self.frames.toggled(region) {
            return false;
        }

        if region == RegionType::Ui {
            self.region_mut().toggle_sidebar();
        }
        if region == RegionType::AssetShelf {
            let shown = self.frames.is_shown(RegionType::AssetShelf);

            self.frames.set_shown(RegionType::AssetShelfHeader, shown);
            if let Some(shelf) = self.offered_shelf.clone() {
                self.shelf_visibility.insert(shelf, shown);
            }
        }

        self.place_regions();

        true
    }

    pub fn show_region(&mut self, region: RegionType, shown: bool) -> bool {
        if self.frames.is_shown(region) == shown {
            return self.frames.frame(region).is_some();
        }

        self.toggle_region(region)
    }

    pub fn region_alignment(&self, region: RegionType) -> Option<RegionAlignment> {
        self.frames.frame(region).map(|frame| frame.alignment)
    }

    pub fn flip_region(&mut self, region: RegionType) -> bool {
        if !self.frames.flipped(region) {
            return false;
        }

        self.place_regions();

        true
    }

    pub fn adopt_region_menu_press(&self, event: &RegionEvent, commands: &mut Vec<RegionCommand>) {
        let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, .. } = event else {
            return;
        };

        let Some(region) = self
            .placed_regions
            .iter()
            .filter(|placed| RegionMenuKind::of_region(placed.region).is_some())
            .find(|placed| placed.rect.is_some_and(|rect| rect.contains(*point)))
            .map(|placed| placed.region)
        else {
            return;
        };

        let button_menu =
            commands.iter().position(|command| matches!(command, RegionCommand::OpenButtonContextMenu { .. }));

        if let Some(index) = button_menu {
            if let RegionCommand::OpenButtonContextMenu { choices, .. } = commands.remove(index) {
                let operation = PressedOperation::ButtonContextMenu { region, at: *point, choices };

                commands.insert(index, RegionCommand::RunOperator { operation });
            }

            return;
        }

        if !commands.is_empty() {
            return;
        }

        let over_button = self.targets().iter().any(|target| target.rect.contains(*point));
        let operation = if over_button {
            PressedOperation::ButtonContextMenu { region, at: *point, choices: Vec::new() }
        } else {
            PressedOperation::RegionContextMenu { region, at: *point }
        };

        commands.push(RegionCommand::RunOperator { operation });
    }

    pub fn shows_menus(&self) -> bool {
        self.shows_menus
    }

    pub fn toggle_header_menus(&mut self) -> bool {
        self.shows_menus = !self.shows_menus;

        let shows_menus = self.shows_menus;

        self.region_mut().set_shows_menus(shows_menus);

        true
    }

    pub fn hide_header_region(&mut self) {
        self.region_mut().hide_header();

        if !self.region.shows_execute_when_header_hidden() {
            return;
        }

        let header_was_shown = self.frames.is_shown(RegionType::Header);
        let execute_was_hidden = !self.frames.is_shown(RegionType::Execute);

        self.frames.set_shown(RegionType::Header, false);
        self.frames.set_shown(RegionType::Execute, true);

        if header_was_shown || execute_was_hidden {
            self.place_regions();
        }
    }

    fn adopt_preview_placement(&mut self) {
        let Some(placement) = self.region.preview_placement() else { return };

        if self.frames.place_preview(placement, self.content.height) {
            self.place_regions();
        }
    }

    fn place_regions(&mut self) {
        self.placed_regions = self.frames.placed(self.content, self.pixels_per_point);
        self.region_generation += 1;
        self.region.adopt_region_rects(&self.placed_regions);
        self.translated = None;

        if let Some(panel) = self.operation_panel.as_mut() {
            panel.forget_layout();
        }
    }

    fn scale(&self) -> f32 {
        self.pixels_per_point.max(1.0)
    }

    fn region_edge_at(&self, point: RegionPoint) -> Option<(RegionType, RegionEdge)> {
        if !self.content.contains(point) {
            return None;
        }

        self.frames.edge_hit(&self.placed_regions, pixel_of_point(point, self.scale()), self.scale())
    }

    fn scaled_region(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let scale = self.scale();
        let cursor_of = |edge: RegionEdge| match edge {
            RegionEdge::LeftToTopRight | RegionEdge::RightToTopLeft => CursorShape::HorizontalResize,
            RegionEdge::TopToBottomRight | RegionEdge::BottomToTopLeft => CursorShape::VerticalResize,
        };

        match event {
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } => {
                let (region, edge) = self.region_edge_at(*point)?;
                let area_pixels =
                    ((self.content.width * scale).round() as i32, (self.content.height * scale).round() as i32);

                if !self.frames.begin_scale(
                    &self.placed_regions,
                    area_pixels,
                    region,
                    edge,
                    pixel_of_point(*point, scale),
                    scale,
                ) {
                    return None;
                }

                Some(RegionReply { redraw: false, cursor: cursor_of(edge), ..RegionReply::default() })
            }
            RegionEvent::PointerMoved { point, .. } => {
                if let Some(scaling) = self.frames.scaling().copied() {
                    let changed = self.frames.continue_scale(pixel_of_point(*point, scale), scale);

                    if changed {
                        self.place_regions();
                    }

                    return Some(RegionReply {
                        redraw: changed,
                        cursor: cursor_of(scaling.edge),
                        ..RegionReply::default()
                    });
                }

                let (_, edge) = self.region_edge_at(*point)?;

                Some(RegionReply { cursor: cursor_of(edge), ..RegionReply::default() })
            }
            RegionEvent::PointerReleased { point, .. } => {
                let scaling = self.frames.scaling().copied()?;
                let pixel = pixel_of_point(*point, scale);
                let still = (pixel.0 - scaling.start_pointer_pixels.0).abs()
                    + (pixel.1 - scaling.start_pointer_pixels.1).abs()
                    <= (scale * 3.0) as i32;

                self.frames.finish_scale();

                if scaling.started_hidden && still {
                    self.frames.set_shown(scaling.region, true);
                }

                self.place_regions();

                Some(RegionReply { redraw: true, cursor: cursor_of(scaling.edge), ..RegionReply::default() })
            }
            _ => None,
        }
    }

    fn fit_rects(&mut self) -> bool {
        let (frame, mut content) = area_rects(&self.editor, self.outer, self.meets_window_top);

        if let Some(dock) = &self.dock {
            content.height = (content.height - dock.height_points).max(0.0);
        }
        if frame == self.frame && content == self.content {
            return false;
        }

        self.frame = frame;
        self.content = content;
        self.view.width_points = content.width;
        self.view.height_points = content.height;
        self.translated = None;

        let pixels_per_point = self.pixels_per_point;

        self.region_mut().respond(&RegionEvent::Resized {
            width_points: content.width,
            height_points: content.height,
            pixels_per_point,
        });
        self.place_regions();

        let (dock_rect, pixels_per_point) = (self.dock_rect(), self.pixels_per_point);

        if let (Some(dock), Some(rect)) = (self.dock.as_mut(), dock_rect) {
            dock.resize_to(rect, pixels_per_point);
        }

        true
    }

    pub fn dock_rect(&self) -> Option<PointRect> {
        let dock = self.dock.as_ref()?;

        Some(PointRect::new(self.frame.x, self.content.max_y(), self.frame.width, dock.height_points))
    }

    fn local_dock_rect(&self) -> Option<PointRect> {
        self.dock_rect()
            .map(|rect| PointRect::new(rect.x - self.content.x, rect.y - self.content.y, rect.width, rect.height))
    }

    pub fn offers_shelf(&mut self, shelf: Option<&AssetShelfSpec>) -> bool {
        self.offered_shelf = shelf.and_then(|spec| spec.shelf.clone());

        let Some(offered) = self.offered_shelf.clone() else { return shelf.is_some() };

        let shown = self.shelf_visibility.get(&offered).copied().unwrap_or_else(|| is_shelf_shown_at_first(&offered));

        if self.frames.frame(RegionType::AssetShelf).is_some() && self.frames.is_shown(RegionType::AssetShelf) != shown
        {
            self.frames.set_shown(RegionType::AssetShelf, shown);
            self.frames.set_shown(RegionType::AssetShelfHeader, shown);
            self.place_regions();
        }

        shown
    }

    pub fn adopt_shelf(&mut self, shelf: Option<(&AssetShelfSpec, u64)>, height_points: f32) -> bool {
        match (shelf, self.dock.as_mut()) {
            (None, None) => false,
            (None, Some(dock)) => {
                if !dock.is_hiding() {
                    dock.start_hiding();

                    return true;
                }
                if dock.is_blending() {
                    return false;
                }

                self.dock = None;

                self.fit_rects()
            }
            (Some((spec, revision)), Some(dock)) => {
                if dock.revision() == revision {
                    return false;
                }

                let rect = PointRect::new(0.0, 0.0, self.frame.width, dock.height_points);

                dock.adopt(spec.clone(), revision, rect);
                self.translated = None;

                true
            }
            (Some((spec, revision)), None) => {
                self.dock = Some(AreaDock::new(spec.clone(), revision, height_points));
                self.fit_rects()
            }
        }
    }

    pub fn clear_dock(&mut self) -> bool {
        if self.dock.take().is_none() {
            return false;
        }

        self.fit_rects()
    }

    fn resize_dock(&mut self, height_points: f32) -> bool {
        let tallest = (self.frame.height - DOCK_KEEPS_AREA_POINTS).max(0.0);
        let Some(dock) = self.dock.as_mut() else { return false };

        dock.height_points = dock.snapped_height_points(height_points.min(tallest));

        self.fit_rects()
    }

    pub fn matches(&self, placed: &ScreenAreaFrame) -> bool {
        self.id == placed.id
            && (self.editor == placed.editor
                || (self.region.family() == placed.editor.family() && placed.editor.adopts_in_place()))
    }

    pub fn needs_paint(&self) -> bool {
        self.translated.is_none()
            || self.unprepared_change
            || self.region.needs_paint()
            || self.part_work.is_preparing()
            || !self.pending_reads.is_empty()
            || self.dock.as_ref().is_some_and(AreaDock::needs_paint)
            || self.operation_panel.as_ref().is_some_and(AreaOperationPanel::needs_paint)
    }

    pub fn read_snapshot_on_part(&mut self, read: SnapshotRead) {
        if !parts_prepare_off_thread() {
            read.apply_to(self.region.as_mut());
            self.region_generation += 1;
            self.adopt_preview_placement();

            return;
        }

        self.pending_reads.queue(read);
    }

    pub fn forget_painting(&mut self) {
        self.region_mut().forget_painting();
        self.unprepared_change = true;
        self.repaints_every_widget = true;

        if let Some(dock) = self.dock.as_mut() {
            dock.forget_painting();
        }
        if let Some(panel) = self.operation_panel.as_mut() {
            panel.forget_painting();
        }
    }

    pub fn note_painted(&mut self) {
        self.absorb_region_change();
        self.region.note_painted();

        if let Some(dock) = self.dock.as_mut() {
            dock.note_painted();
        }
    }

    pub fn append_items(&mut self, window: &mut WindowTree, target: &mut Vec<DrawItem>, atlas: &mut TextMeasure) {
        self.refreshed_widgets(window, atlas);

        target.extend_from_slice(&self.drawn);
    }

    pub fn add_painted_widgets(
        &mut self,
        window: &mut WindowTree,
        paint: &mut ScreenPaint,
        atlas: &mut TextMeasure,
    ) -> bool {
        let refreshed = self.refreshed_widgets(window, atlas);
        let changed = match (refreshed, self.repaints_every_widget) {
            (_, true) => self.widgets.every_group(window),
            (true, false) => self.widgets.changed_groups(window),
            (false, false) => Vec::new(),
        };

        self.repaints_every_widget = false;

        let changed_ids: BTreeSet<PaintGroupId> = changed.iter().map(|group| group.id).collect();

        for group in changed {
            paint.push(group);
        }

        for id in self.widgets.shown_group_ids().filter(|id| !changed_ids.contains(id)) {
            paint.keep(id);
        }

        std::mem::take(&mut self.reads_rebuilt)
    }

    fn absorb_region_change(&mut self) {
        if self.region.needs_paint() && self.translated_generation != Some(self.region_generation) {
            self.unprepared_change = true;
        }
    }

    fn items_current(&self) -> bool {
        self.translated.is_some() && !self.unprepared_change && self.pending_reads.is_empty()
    }

    fn refreshed_widgets(&mut self, window: &mut WindowTree, atlas: &mut TextMeasure) -> bool {
        self.absorb_region_change();

        let region_stale = !self.items_current();
        let preparing = self.part_work.is_preparing();
        let dock_stale = self.dock.as_ref().is_some_and(AreaDock::needs_paint);
        let seated = self.widgets.area_node().is_some() && window.area_node(self.id) == self.widgets.area_node();
        let panel_stale = self.operation_panel.as_ref().is_some_and(AreaOperationPanel::needs_paint);
        let kept = !dock_stale && !panel_stale && self.widgets.is_built() && seated;

        if !region_stale && !preparing && kept {
            return false;
        }

        let landed = (region_stale || preparing) && self.prepared_region(atlas);

        if !landed && kept {
            return false;
        }

        if self.translated.is_none() && self.part_work.is_preparing() {
            return false;
        }

        self.drawn.clear();
        if let Some(items) = &self.translated {
            self.drawn.extend_from_slice(items);
        }

        let translated_len = self.drawn.len();

        let dock_rect = self.dock_rect();

        if let (Some(rect), Some(dock)) = (dock_rect, self.dock.as_mut()) {
            dock.append_items(rect, &mut self.drawn, atlas);
        }

        let (content, panel_rect) = (self.content, self.operation_panel_rect());

        if let Some(panel) = self.operation_panel.as_mut() {
            panel.append_items(content, panel_rect, &mut self.drawn, atlas);
        }

        let targets = self.targets();
        let control_reads = self.region.control_reads();
        let region = &self.region;
        let region_reads = |shown: RegionType| region.reads_of(shown);
        let inputs = AreaWidgetInputs {
            area_id: self.id,
            placed_regions: &self.placed_regions,
            content: self.content,
            items: &self.drawn,
            translated_len,
            targets: &targets,
            control_reads: &control_reads,
            region_reads: &region_reads,
            part_tree: region.part_tree(),
        };

        self.reads_rebuilt |= self.widgets.adopt(window, &inputs);

        true
    }

    fn prepared_region(&mut self, atlas: &mut TextMeasure) -> bool {
        if !parts_prepare_off_thread() {
            self.translated = Some(self.translated_items(atlas));
            self.translated_generation = Some(self.region_generation);
            self.unprepared_change = false;

            return true;
        }

        let landed = match self.part_work.take_outcome() {
            Some(PartOutcome::Prepared(prepared)) => {
                atlas.learn_from(prepared.measure);

                if prepared.generation == self.region_generation {
                    self.region = prepared.region;
                    self.pending_reads.adopted();
                    self.unprepared_change = false;
                    self.adopt_preview_placement();
                } else {
                    self.pending_reads.discarded();
                }

                self.targets = prepared.targets.into();
                self.translated = Some(prepared.items);
                self.translated_generation = Some(prepared.generation);

                true
            }
            Some(PartOutcome::Restarted) => {
                self.restart_part();
                self.pending_reads.discarded();

                false
            }
            None => false,
        };

        if !self.items_current() && !self.part_work.is_preparing() {
            let reads = self.pending_reads.sent_with_ask();

            self.part_work.ask(self.region.as_ref(), self.region_generation, (self.view, self.content), atlas, reads);
        }

        landed
    }

    fn restart_part(&mut self) {
        let order = self.region.panel_order().to_vec();

        self.region = part_region_for(&self.editor, &self.view, self.id);
        self.region.restore_panel_order(order);
        self.region.adopt_region_rects(&self.placed_regions);
        self.region.set_shows_menus(self.shows_menus);
        self.region_generation += 1;
        self.unprepared_change = true;
        self.read_revision = None;
        self.has_read = false;
        self.reads_rebuilt = true;
    }

    pub fn region(&self) -> &dyn PartRegion {
        self.region.as_ref()
    }

    pub fn region_mut(&mut self) -> &mut dyn PartRegion {
        self.region_generation += 1;

        self.region.as_mut()
    }

    pub fn typed_region<Region: PartRegion>(&self) -> Option<&Region> {
        typed_part(self.region.as_ref())
    }

    pub fn typed_region_mut<Region: PartRegion>(&mut self) -> Option<&mut Region> {
        let typed = typed_part_mut(self.region.as_mut())?;

        self.region_generation += 1;

        Some(typed)
    }

    pub fn part(&self) -> EditorPart {
        self.part_work.part()
    }

    pub fn part_work(&self) -> &PartWork {
        &self.part_work
    }

    pub fn widget_tree(&self) -> &AreaWidgetTree {
        &self.widgets
    }

    pub fn reads_key(&self, changed: DataKey) -> bool {
        !self.widgets.is_built() || self.widgets.reads_key(changed)
    }

    pub fn step_region_blend(&mut self) -> bool {
        let Some(dock) = self.dock.as_mut() else { return false };

        if !dock.step_blend() {
            return false;
        }

        self.region_mut().forget_painting();
        self.unprepared_change = true;

        true
    }

    pub fn drawn_items(&self) -> &[DrawItem] {
        &self.drawn
    }

    pub fn targets(&self) -> Vec<HitTarget> {
        let mut targets = self.targets.to_vec();

        if let Some(dock) = &self.dock {
            targets.extend_from_slice(dock.targets());
        }
        if let Some(panel) = &self.operation_panel {
            targets.extend_from_slice(panel.targets());
        }

        targets
    }

    pub fn target_with_control(&self, control_id: &str) -> Option<&HitTarget> {
        self.targets
            .by_name(control_id)
            .or_else(|| self.dock.as_ref()?.target_with_control(control_id))
            .or_else(|| self.operation_panel.as_ref()?.target_with_control(control_id))
    }

    pub fn hovered_tooltip(&self) -> Option<String> {
        self.dock
            .as_ref()
            .and_then(AreaDock::hovered_tooltip)
            .or_else(|| self.operation_panel.as_ref()?.hovered_tooltip())
            .map(str::to_owned)
            .or_else(|| self.region.hovered_tooltip())
    }

    pub fn local_point(&self, point: RegionPoint) -> RegionPoint {
        RegionPoint { x: point.x - self.content.x, y: point.y - self.content.y }
    }

    pub fn receives_pointer_at(&self, point: RegionPoint) -> bool {
        self.content.contains(point) || self.dock_rect().is_some_and(|rect| rect.contains(point))
    }

    pub fn takes_pointer_at(&self, point: RegionPoint) -> bool {
        self.frames.scaling().is_some()
            || self.region_edge_at(point).is_some()
            || self.dock_rect().is_some_and(|rect| rect.contains(point))
            || self.operation_panel.as_ref().is_some_and(|panel| panel.contains(self.local_point(point)))
            || (self.content.contains(point) && self.region.takes_pointer_at(self.local_point(point)))
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(answered) = self.scaled_region(event) {
            return answered;
        }

        let local = moved_event(event, RegionPoint { x: -self.content.x, y: -self.content.y });

        let local_dock_rect = self.local_dock_rect();

        if let (Some(rect), Some(dock)) = (local_dock_rect, self.dock.as_mut())
            && dock.takes(rect, &local)
        {
            let mut answered = dock.respond(rect, &local);

            if let Some(height) = resized_height(&answered.commands) {
                answered.redraw |= self.resize_dock(height);
            }

            return answered;
        }

        let mut left_panel = false;

        if let Some(panel) = self.operation_panel.as_mut() {
            if panel.takes(&local) {
                return panel.respond(&local);
            }

            left_panel = panel.forget_pointer();
        }

        let mut answered = self.region_mut().respond(&local);

        answered.redraw |= left_panel;

        let toggled: Vec<RegionType> = answered
            .commands
            .iter()
            .filter_map(|command| match command {
                RegionCommand::ToggleRegion { region } => RegionType::of_reference_name(region),
                _ => None,
            })
            .collect();

        if !toggled.is_empty() {
            answered.commands.retain(|command| !matches!(command, RegionCommand::ToggleRegion { .. }));

            for region in toggled {
                answered.redraw |= self.toggle_region(region);
            }
        }

        answered
    }

    fn translated_items(&mut self, atlas: &mut TextMeasure) -> Vec<DrawItem> {
        let mut items = Vec::new();

        self.targets = self.region.append_translated_items(&mut items, &self.view, self.content, atlas).into();

        items
    }
}

pub fn area_rects(editor: &ScreenEditor, rect: PointRect, meets_window_top: bool) -> (PointRect, PointRect) {
    if editor.family().belongs_to_window() {
        return (rect, rect);
    }

    let mut frame = rect.inset(AREA_GAP_POINTS / 2.0);

    if meets_window_top {
        let top_points = rect.y + AREA_TOP_INSET_POINTS;

        frame = PointRect::new(frame.x, top_points, frame.width, frame.max_y() - top_points);
    }

    (frame, frame)
}

impl StoredBlock for ScreenArea {
    type Key = i64;

    fn store_key(&self) -> i64 {
        self.id
    }
}
