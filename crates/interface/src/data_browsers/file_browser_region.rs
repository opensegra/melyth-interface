use crate::data_browsers::melyth_asset_browser_snapshot::SnapshotAssetBrowserFacts;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::drag_payload::DragPayload;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::{find_enabled_target_at, find_target_with_control, find_target_with_widget};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::HeaderSide;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::widget_id_of;
use crate::popup::popup_identity::PopupIdentity;
use crate::screen::draw_list_translation::pointer_point_of;
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::data_browsers::asset_details_layout::lay_out_asset_details;
use crate::data_browsers::file_browser_colours::region_back;
use crate::data_browsers::file_browser_commands::{
    BrowserBoxMode, BrowserWalk, BrowserWalkDirection, FILENAME_PATH, RENAME_PATH, SOURCE_LIST_PATH,
};
use crate::data_browsers::file_browser_execute_layout::lay_out_execute_bar;
use crate::data_browsers::file_browser_files_layout::{lay_out_column_heads, lay_out_entries};
use crate::data_browsers::file_browser_geometry::{
    BrowserRegionsShown, EntryGrid, FileBrowserGeometry, HORIZONTAL_COLUMN_POINTS, TileMetrics, box_between, row_points,
};
use crate::data_browsers::file_browser_operator_layout::lay_out_operator_panel;
use crate::data_browsers::file_format_form::FileFormatForm;
use crate::layout::header_strip::HeaderStrip;

use crate::data_browsers::file_browser_commands::FileBrowserCommand;
use crate::data_browsers::file_browser_header_layout::{
    lay_out_area_header, lay_out_path_bar, lay_out_places, places_content_height,
};
use crate::data_browsers::file_browser_snapshot::{BrowserDisplayMode, BrowserKind, FileBrowserSnapshot};
use crate::data_browsers::region_painter::RegionPainter;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

const DRAG_THRESHOLD_POINTS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum EntryPointer {
    Pressed { start: RegionPoint, index: Option<usize> },
    Boxing { start: RegionPoint, end: RegionPoint },
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum BrowserOptionsRegion {
    #[default]
    Standalone,
    Framed(Option<PointRect>),
}

#[derive(Clone)]
pub struct FileBrowserRegion {
    area_header_scroll: HeaderStrip,
    path_bar_scroll: HeaderStrip,
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: FileBrowserSnapshot,
    asset_facts: Option<SnapshotAssetBrowserFacts>,
    kind: BrowserKind,
    options_region: BrowserOptionsRegion,
    header_side: HeaderSide,
    behaviour: WidgetBehaviour,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: LaidOutRegion,
    part_tree: SectionedPartTree,
    entries_scroll_points: f32,
    shows_active_entry: bool,
    places_scroll_points: f32,
    asset_details_scroll_points: f32,
    asset_details_height_points: f32,
    pointer: Option<EntryPointer>,
    kept_area_header: KeptHeader,
    format_form: Option<FileFormatForm>,
    focuses_rename: bool,
    fresh: bool,
    shows_menus: bool,
    painted: bool,
}

impl Default for FileBrowserRegion {
    fn default() -> Self {
        Self::new()
    }
}

fn run_operators(browser_commands: Vec<FileBrowserCommand>) -> RegionReply {
    RegionReply {
        redraw: true,
        commands: browser_commands
            .into_iter()
            .map(|command| RegionCommand::RunOperator { operation: PressedOperation::FileBrowser(command) })
            .collect(),
        ..RegionReply::default()
    }
}

fn set_flag(path: &str, flag: bool) -> RegionReply {
    RegionReply {
        redraw: true,
        commands: vec![RegionCommand::SetProperty {
            field: path.to_owned().into(),
            value: ShownValue::Flag(flag),
            gesture: None,
        }],
        ..RegionReply::default()
    }
}

fn list_row_points(snapshot: &FileBrowserSnapshot) -> f32 {
    let shows_previews =
        snapshot.kind == BrowserKind::Assets && snapshot.display_mode == BrowserDisplayMode::HorizontalList;

    match shows_previews {
        true => {
            let preview_points =
                snapshot.asset_settings.list_display_size as f32 * reference_scale_roots().ui_scale_factor;

            preview_points.max(row_points())
        }
        false => row_points(),
    }
}

fn list_column_points(snapshot: &FileBrowserSnapshot) -> f32 {
    match snapshot.kind {
        BrowserKind::Files => HORIZONTAL_COLUMN_POINTS,
        BrowserKind::Assets => {
            snapshot.asset_settings.list_column_size as f32 * reference_scale_roots().ui_scale_factor
        }
    }
}

fn box_mode_of(modifiers: KeyModifiers) -> BrowserBoxMode {
    if modifiers.shift {
        BrowserBoxMode::Add
    } else if modifiers.command || modifiers.control {
        BrowserBoxMode::Subtract
    } else {
        BrowserBoxMode::Set
    }
}

impl FileBrowserRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.area_header_scroll.tree(), self.path_bar_scroll.tree()]
    }

    pub fn showing(kind: BrowserKind) -> Self {
        Self {
            area_header_scroll: HeaderStrip::default(),
            path_bar_scroll: HeaderStrip::default(),
            snapshot: FileBrowserSnapshot { kind, ..FileBrowserSnapshot::default() },
            asset_facts: None,
            kind,
            options_region: BrowserOptionsRegion::Standalone,
            header_side: HeaderSide::Top,
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            behaviour: WidgetBehaviour::new(),
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            part_tree: SectionedPartTree::new(TreePartId::FILE_BROWSER),
            entries_scroll_points: 0.0,
            shows_active_entry: false,
            places_scroll_points: 0.0,
            asset_details_scroll_points: 0.0,
            asset_details_height_points: 0.0,
            pointer: None,
            kept_area_header: KeptHeader::default(),
            format_form: None,
            focuses_rename: false,
            fresh: false,
            shows_menus: true,
            painted: false,
        }
    }

    pub fn kind(&self) -> BrowserKind {
        self.kind
    }

    pub fn new() -> Self {
        Self::showing(BrowserKind::Files)
    }

    pub fn snapshot(&self) -> &FileBrowserSnapshot {
        &self.snapshot
    }

    pub fn entries_scroll_points(&self) -> f32 {
        self.entries_scroll_points
    }

    pub fn adopt_assets(&mut self, snapshot: FileBrowserSnapshot, facts: SnapshotAssetBrowserFacts) {
        self.asset_facts = Some(facts);
        self.adopt(snapshot);
    }

    pub fn asset_facts(&self) -> Option<&SnapshotAssetBrowserFacts> {
        self.asset_facts.as_ref()
    }

    pub fn take_asset_facts(&mut self) -> Option<SnapshotAssetBrowserFacts> {
        self.asset_facts.take()
    }

    pub fn adopt(&mut self, snapshot: FileBrowserSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        if snapshot.directory != self.snapshot.directory || snapshot.display_mode != self.snapshot.display_mode {
            self.entries_scroll_points = 0.0;
        }
        if snapshot.renaming.is_some() && snapshot.renaming != self.snapshot.renaming {
            self.focuses_rename = true;
        }

        let was_active = self.snapshot.active;

        self.snapshot = snapshot;
        self.format_form = FileFormatForm::adopted(
            self.format_form.take(),
            self.snapshot.operator_panel.as_ref().and_then(|panel| panel.format.as_ref()),
        );
        self.clamp_scrolls();

        if self.snapshot.active != was_active {
            self.shows_active_entry = true;
        }

        self.forget_layout();
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        if let Some(tooltip) = self.format_form.as_ref().and_then(FileFormatForm::tooltip) {
            return Some(tooltip);
        }

        let hovered = self.behaviour.states().hovered?;

        find_target_with_widget(&self.laid_out.hits, hovered)?.tooltip.as_deref()
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.clamp_scrolls();
            self.forget_layout();
        }
        if self.shows_active_entry && self.view.height_points > 0.0 {
            self.shows_active_entry = false;
            self.scroll_active_into_view();
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        self.rebuild_layout(atlas);
        self.fresh = true;

        &self.laid_out
    }

    pub fn adopt_options_region(&mut self, regions: &[PlacedRegion]) {
        let side = HeaderSide::of_placed(regions);

        if side != self.header_side {
            self.header_side = side;
            self.clamp_scrolls();
            self.forget_layout();
        }

        let rect = regions.iter().find(|frame| frame.region == RegionType::ToolProps).and_then(|frame| frame.rect).map(
            |rect| {
                let (origin_x, origin_y) = regions
                    .iter()
                    .filter_map(|frame| frame.rect)
                    .fold((rect.x, rect.y), |(x, y), frame| (x.min(frame.x), y.min(frame.y)));

                PointRect::new(rect.x - origin_x, rect.y - origin_y, rect.width, rect.height)
            },
        );
        let shown = BrowserOptionsRegion::Framed(rect);
        if shown == self.options_region {
            return;
        }

        self.options_region = shown;
        self.clamp_scrolls();
        self.forget_layout();
    }

    fn geometry(&self) -> FileBrowserGeometry {
        let standalone = self.options_region == BrowserOptionsRegion::Standalone;
        let shown = BrowserRegionsShown {
            path_bar: self.snapshot.shows_bar_row(),
            places: self.snapshot.shows_places,
            execute_bar: self.snapshot.select.is_some(),
            asset_details: standalone && self.snapshot.shows_asset_details,
            tool_props: standalone && self.snapshot.operator_panel.is_some(),
        };
        let geometry = FileBrowserGeometry::of_region(
            self.view.width_points,
            self.view.height_points,
            self.snapshot.display_mode,
            shown,
        )
        .with_header_side(self.header_side);

        match self.options_region {
            BrowserOptionsRegion::Standalone => geometry,
            BrowserOptionsRegion::Framed(rect) => geometry.with_options_region(rect, self.kind),
        }
    }

    fn grid(&self, geometry: &FileBrowserGeometry) -> EntryGrid {
        EntryGrid {
            mode: self.snapshot.display_mode,
            area: geometry.entries,
            thumbnail_points: self.snapshot.thumbnail_points,
            row_points: list_row_points(&self.snapshot),
            column_points: list_column_points(&self.snapshot),
            scroll_points: self.entries_scroll_points,
            tile: TileMetrics::of_kind(self.snapshot.kind),
        }
    }

    fn selection_box(&self) -> Option<PointRect> {
        match self.pointer {
            Some(EntryPointer::Boxing { start, end }) => Some(box_between(start, end)),
            _ => None,
        }
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let geometry = self.geometry();
        let grid = self.grid(&geometry);
        let selection_box = self.selection_box();
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = Some(region_back());
        hits.targets.clear();

        let mut painter = RegionPainter::new(&mut draw, &mut hits, atlas, &self.theme, self.behaviour.states());
        let mut cuts = SectionCuts::default();

        lay_out_entries(&mut painter, &grid, &self.snapshot, selection_box);
        if let Some(heads) = geometry.column_heads {
            lay_out_column_heads(&mut painter, heads, &self.snapshot);
        }

        painter.cut_section(&mut cuts, RegionType::Window);
        if let Some(area) = geometry.places {
            lay_out_places(&mut painter, area, &self.snapshot, self.places_scroll_points);
            painter.cut_section(&mut cuts, RegionType::Tools);
        }
        if let Some(area) = geometry.asset_details {
            self.asset_details_height_points =
                lay_out_asset_details(&mut painter, area, &self.snapshot, self.asset_details_scroll_points);
            painter.cut_section(&mut cuts, RegionType::ToolProps);
        }
        if let (Some(area), Some(panel)) = (geometry.tool_props, &self.snapshot.operator_panel) {
            lay_out_operator_panel(&mut painter, area, panel, self.format_form.as_mut());
            painter.cut_section(&mut cuts, RegionType::ToolProps);
        }
        if let Some(bar) = geometry.path_bar {
            let region = match self.snapshot.kind {
                BrowserKind::Assets => RegionType::Header,
                BrowserKind::Files => RegionType::Ui,
            };

            lay_out_path_bar(
                &mut painter,
                bar,
                &self.snapshot,
                &mut self.path_bar_scroll,
                geometry.tool_props.is_some() || geometry.asset_details.is_some(),
            );
            painter.cut_section(&mut cuts, region);
        }
        if let (Some(bar), Some(select)) = (geometry.execute_bar, &self.snapshot.select) {
            lay_out_execute_bar(&mut painter, bar, select);
            painter.cut_section(&mut cuts, RegionType::Execute);
        }

        lay_out_area_header(
            &mut painter,
            geometry.area_header,
            (&self.snapshot, self.shows_menus, geometry.tool_props.is_some() || geometry.asset_details.is_some()),
            &mut self.area_header_scroll,
            &mut self.kept_area_header,
        );
        painter.cut_section(&mut cuts, RegionType::Header);

        let placed = painter.take_placed();

        let targets: Vec<_> = hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&draw.items, &targets, &placed);

        let widgets = self.area_header_scroll.tree().widget_reads().chain(self.body_tree.widget_reads());
        let reads = SectionReads::of(widgets, &|region| self.reads_of(region));
        let sections = cuts.into_sections();
        let laid = SectionsLaidOut { draws: &draw.items, targets: &hits.targets, sections: &sections };

        self.part_tree.adopt_sections(laid, &|region, target| reads.reads_of(region, target));
        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let focused = self.focus_rename_field();
        let mut reply = self.respond_with_format_form(event);

        if !focused.commands.is_empty() {
            reply.redraw = true;
            reply.commands.splice(0..0, focused.commands);
        }

        reply
    }

    fn respond_with_format_form(&mut self, event: &RegionEvent) -> RegionReply {
        let states = self.behaviour.states();
        let browser_holds_pointer = self.pointer.is_some() || states.pressed.is_some() || states.dragging.is_some();
        let Some(form) = self.format_form.as_mut() else { return self.respond_to_event(event) };

        let holds_event = browser_holds_pointer && pointer_point_of(event).is_some();
        let answered = if holds_event { None } else { form.respond(event) };

        if let Some(mut reply) = answered {
            if self.behaviour.states().hovered.is_some() || self.behaviour.states().editing.widget.is_some() {
                let left = match event {
                    RegionEvent::PointerPressed { .. } => event,
                    _ => &RegionEvent::PointerLeft,
                };
                let browser = self.respond_with_widgets(left);

                reply.redraw |= browser.redraw;
                reply.commands.splice(0..0, browser.commands);
            }
            if reply.redraw {
                self.forget_layout();
            }

            return reply;
        }

        let left = form.respond_outside(event);
        let mut reply = self.respond_to_event(event);

        if left.redraw {
            self.forget_layout();
            reply.redraw = true;
        }

        reply.commands.splice(0..0, left.commands);

        reply
    }

    fn focus_rename_field(&mut self) -> RegionReply {
        if !self.focuses_rename || !self.fresh {
            return RegionReply::default();
        }

        self.focuses_rename = false;

        let Some(field) = find_target_with_control(&self.laid_out.hits, RENAME_PATH) else {
            return RegionReply::default();
        };

        let centre =
            RegionPoint { x: field.rect.x + 0.5 * field.rect.width, y: field.rect.y + 0.5 * field.rect.height };
        let modifiers = KeyModifiers::default();
        let mut reply = self.respond_with_widgets(&RegionEvent::PointerPressed {
            point: centre,
            button: LogicalPointerButton::Primary,
            modifiers,
            clicks: 1,
        });

        reply.commands.extend(
            self.respond_with_widgets(&RegionEvent::PointerReleased {
                point: centre,
                button: LogicalPointerButton::Primary,
                modifiers,
            })
            .commands,
        );

        reply
    }

    fn widget_at(&self, point: RegionPoint) -> bool {
        find_enabled_target_at(&self.laid_out.hits, point).is_some_and(|target| target.action != HitAction::Scroll)
    }

    fn respond_to_event(&mut self, event: &RegionEvent) -> RegionReply {
        let geometry = self.geometry();
        let editing_text = self.behaviour.states().editing.widget.is_some();

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.clamp_scrolls();
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, clicks, .. }
                if !editing_text
                    && self.snapshot.prompt.is_none()
                    && geometry.entries.contains(*point)
                    && !self.widget_at(*point) =>
            {
                self.press_entries(*point, *clicks, &geometry)
            }
            RegionEvent::PointerMoved { point, .. } if self.pointer.is_some() => self.drag_entries(*point),
            RegionEvent::PointerReleased { modifiers, .. } if self.pointer.is_some() => {
                self.release_entries(*modifiers, &geometry)
            }
            RegionEvent::KeyPressed { key, .. }
                if key == "return" && self.edits_widget(FILENAME_PATH) && self.snapshot.select.is_some() =>
            {
                let mut reply = self.respond_with_widgets(event);

                reply.commands.push(RegionCommand::RunOperator {
                    operation: PressedOperation::FileBrowser(FileBrowserCommand::ExecuteSelect),
                });

                reply
            }
            RegionEvent::KeyPressed { key, .. } if self.snapshot.select.is_some() && !editing_text => {
                match key.as_str() {
                    "return" => run_operators(vec![FileBrowserCommand::ExecuteSelect]),
                    "escape" => run_operators(vec![FileBrowserCommand::CancelSelect]),
                    _ => self.respond_to_browsing_key(event),
                }
            }
            _ if matches!(event, RegionEvent::KeyPressed { .. }) && !editing_text => {
                self.respond_to_browsing_key(event)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
            | RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. }
                if geometry.area_header.contains(*point)
                    || geometry.path_bar.is_some_and(|bar| bar.contains(*point)) =>
            {
                let over_path = geometry.path_bar.is_some_and(|bar| bar.contains(*point));

                self.scroll_header_strip(over_path, *delta_x_points, *delta_y_points)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll(*point, *delta_x_points, *delta_y_points, &geometry)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } if modifiers.shift => {
                self.scroll(*point, *delta_x_points + *delta_y_points, 0.0, &geometry)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. } => {
                self.scroll(*point, *delta_x_points, *delta_y_points, &geometry)
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn edits_widget(&self, control_id: &str) -> bool {
        self.behaviour.states().editing.widget == Some(widget_id_of(control_id))
    }

    fn respond_to_browsing_key(&mut self, event: &RegionEvent) -> RegionReply {
        let geometry = self.geometry();
        let RegionEvent::KeyPressed { key, modifiers } = event else { return self.respond_with_widgets(event) };

        let lists_files = self.snapshot.kind == BrowserKind::Files;

        match (BrowserWalkDirection::of_key(key), key.as_str()) {
            (Some(direction), _) => self.walk(direction, *modifiers, &geometry),
            (None, "f2") if lists_files && self.snapshot.active.is_some() => {
                run_operators(vec![FileBrowserCommand::StartRename])
            }
            (None, "delete" | "forward_delete" | "x") if lists_files && *modifiers == KeyModifiers::default() => {
                run_operators(vec![FileBrowserCommand::Delete])
            }
            (None, "t") if *modifiers == KeyModifiers::default() => {
                set_flag(SOURCE_LIST_PATH, !self.snapshot.shows_places)
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn respond_with_widgets(&mut self, event: &RegionEvent) -> RegionReply {
        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.laid_out.hits);
        let was_renaming = states_before.editing.widget == Some(widget_id_of(RENAME_PATH));

        if &states_before != self.behaviour.states() {
            self.forget_layout();
            reply.redraw = true;
        }
        if was_renaming && self.behaviour.states().editing.widget.is_none() {
            let committed = reply.commands.iter().any(
                |command| matches!(command, RegionCommand::SetProperty { field: path, .. } if path == RENAME_PATH),
            );

            if !committed {
                reply.commands.push(RegionCommand::RunOperator {
                    operation: PressedOperation::FileBrowser(FileBrowserCommand::CancelRename),
                });
            }
        }

        for command in &mut reply.commands {
            let RegionCommand::RunOperator { operation } = command else { continue };

            if matches!(operation, PressedOperation::FileBrowser(FileBrowserCommand::ToggleAssetDetails)) {
                *command = RegionCommand::ToggleRegion { region: RegionType::ToolProps.reference_name().to_owned() };
                continue;
            }

            let opens = matches!(
                operation,
                PressedOperation::Menu { .. } | PressedOperation::FileBrowser(FileBrowserCommand::OpenPopup { .. })
            );
            if !opens {
                continue;
            }

            let id = operation.control_id();
            let Some(anchor) = find_target_with_control(&self.laid_out.hits, &id).map(|target| target.rect) else {
                continue;
            };

            *command = match operation {
                PressedOperation::FileBrowser(FileBrowserCommand::OpenPopup { popup }) => {
                    RegionCommand::OpenPopup { popup: PopupIdentity::FileBrowser(*popup), anchor }
                }
                PressedOperation::Menu { menu } => {
                    RegionCommand::OpenRecordedMenu { menu: menu.clone(), below: anchor }
                }
                _ => RegionCommand::OpenMenu { control_id: id, options: Vec::new(), below: anchor },
            };
        }

        reply
    }

    fn press_entries(&mut self, point: RegionPoint, clicks: u8, geometry: &FileBrowserGeometry) -> RegionReply {
        let index = self.grid(geometry).entry_at(point, self.snapshot.entries.len());

        if let (Some(index), true) = (index, clicks >= 2 && self.snapshot.kind == BrowserKind::Files) {
            self.pointer = None;

            return run_operators(vec![
                FileBrowserCommand::Select { index, extend: false, fill: false },
                FileBrowserCommand::Open { index },
            ]);
        }

        self.pointer = Some(EntryPointer::Pressed { start: point, index });

        RegionReply::default()
    }

    fn drag_entries(&mut self, point: RegionPoint) -> RegionReply {
        let Some(pointer) = self.pointer else { return RegionReply::default() };

        let start = match pointer {
            EntryPointer::Pressed { start, index } => {
                let travel = ((point.x - start.x).powi(2) + (point.y - start.y).powi(2)).sqrt();
                if travel < DRAG_THRESHOLD_POINTS {
                    return RegionReply::default();
                }
                if let Some(reply) = index.and_then(|index| self.started_asset_drag(index)) {
                    self.pointer = None;

                    return reply;
                }

                start
            }
            EntryPointer::Boxing { start, .. } => start,
        };

        self.pointer = Some(EntryPointer::Boxing { start, end: point });
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn started_asset_drag(&self, index: usize) -> Option<RegionReply> {
        let entry = self.snapshot.entries.get(index)?;
        let payload = DragPayload::Asset(entry.dragged.clone()?);
        let from = self.grid(&self.geometry()).entry_rect(index);
        let mut reply = match entry.selected {
            true => RegionReply::default(),
            false => run_operators(vec![FileBrowserCommand::Select { index, extend: false, fill: false }]),
        };

        reply.commands.push(RegionCommand::StartDrag { payload, from });

        Some(reply)
    }

    fn release_entries(&mut self, modifiers: KeyModifiers, geometry: &FileBrowserGeometry) -> RegionReply {
        let Some(pointer) = self.pointer.take() else { return RegionReply::default() };

        match pointer {
            EntryPointer::Boxing { start, end } => {
                let touched =
                    self.grid(geometry).entries_touching(box_between(start, end), self.snapshot.entries.len());

                self.forget_layout();

                run_operators(vec![FileBrowserCommand::BoxSelect { indices: touched, mode: box_mode_of(modifiers) }])
            }
            EntryPointer::Pressed { index: Some(index), .. } => {
                let extend = modifiers.command || modifiers.control;
                let opens_folder = self.snapshot.opens_folders_on_single_click
                    && modifiers == KeyModifiers::default()
                    && self.snapshot.entries.get(index).is_some_and(|entry| entry.is_directory);

                if opens_folder {
                    return run_operators(vec![
                        FileBrowserCommand::Select { index, extend: false, fill: false },
                        FileBrowserCommand::Open { index },
                    ]);
                }

                run_operators(vec![FileBrowserCommand::Select { index, extend, fill: modifiers.shift }])
            }
            EntryPointer::Pressed { index: None, .. } if modifiers == KeyModifiers::default() => {
                run_operators(vec![FileBrowserCommand::SelectNone])
            }
            EntryPointer::Pressed { index: None, .. } => RegionReply::default(),
        }
    }

    fn walk(
        &mut self,
        direction: BrowserWalkDirection,
        modifiers: KeyModifiers,
        geometry: &FileBrowserGeometry,
    ) -> RegionReply {
        let (columns, rows_are_columns) = self.grid(geometry).walk_columns();
        let walk = BrowserWalk {
            direction,
            columns,
            rows_are_columns,
            extend: modifiers.shift || modifiers.control,
            fill: modifiers.shift && modifiers.control,
        };

        run_operators(vec![FileBrowserCommand::Walk(walk)])
    }

    fn scroll_header_strip(&mut self, over_path: bool, delta_x_points: f32, delta_y_points: f32) -> RegionReply {
        let scroll = if over_path { &mut self.path_bar_scroll } else { &mut self.area_header_scroll };

        if !scroll.scrolled(delta_x_points, delta_y_points) {
            return RegionReply::default();
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn scroll(
        &mut self,
        point: RegionPoint,
        delta_x: f32,
        delta_y: f32,
        geometry: &FileBrowserGeometry,
    ) -> RegionReply {
        let before = (self.entries_scroll_points, self.places_scroll_points, self.asset_details_scroll_points);

        if geometry.entries.contains(point) {
            let grid = self.grid(geometry);
            let delta = if grid.scrolls_sideways() { if delta_x != 0.0 { delta_x } else { delta_y } } else { delta_y };
            let furthest = grid.furthest_scroll(self.snapshot.entries.len());

            self.entries_scroll_points = (self.entries_scroll_points - delta).clamp(0.0, furthest);
        } else if let Some(area) = geometry.places.filter(|area| area.contains(point)) {
            let furthest = (places_content_height(&self.snapshot) - area.height).max(0.0);

            self.places_scroll_points = (self.places_scroll_points - delta_y).clamp(0.0, furthest);
        } else if let Some(area) = geometry.asset_details.filter(|area| area.contains(point)) {
            let furthest = self.furthest_asset_details_scroll(area.height);

            self.asset_details_scroll_points = (self.asset_details_scroll_points - delta_y).clamp(0.0, furthest);
        }

        if (self.entries_scroll_points, self.places_scroll_points, self.asset_details_scroll_points) == before {
            return RegionReply::default();
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn furthest_asset_details_scroll(&self, area_height: f32) -> f32 {
        (self.asset_details_height_points - area_height).max(0.0)
    }

    fn scroll_active_into_view(&mut self) {
        if let Some(active) = self.snapshot.active {
            self.scroll_entry_into_view(active);
        }
    }

    pub fn frame_selected(&mut self) -> bool {
        let selected = self.snapshot.entries.iter().enumerate().filter(|(_, entry)| entry.selected);
        let framed = selected.map(|(index, _)| index).chain(self.snapshot.active);
        let ends = framed.fold(None, |ends: Option<(usize, usize)>, index| {
            Some(ends.map_or((index, index), |(first, last)| (first.min(index), last.max(index))))
        });
        let Some((first, last)) = ends else { return false };

        self.scroll_entry_into_view(last);
        self.scroll_entry_into_view(first);
        self.forget_layout();

        true
    }

    fn scroll_entry_into_view(&mut self, index: usize) {
        let geometry = self.geometry();
        let grid = self.grid(&geometry);
        let entry = grid.entry_rect(index);
        let (nearest, furthest, start, end) = if grid.scrolls_sideways() {
            (entry.x, entry.max_x(), geometry.entries.x, geometry.entries.max_x())
        } else {
            (entry.y, entry.max_y(), geometry.entries.y, geometry.entries.max_y())
        };
        let shift = if nearest < start {
            nearest - start
        } else if furthest > end {
            furthest - end
        } else {
            return;
        };

        self.entries_scroll_points += shift;
        self.clamp_scrolls();
    }

    fn clamp_scrolls(&mut self) {
        let geometry = self.geometry();
        let furthest_entries = self.grid(&geometry).furthest_scroll(self.snapshot.entries.len());
        let furthest_places =
            geometry.places.map_or(0.0, |area| (places_content_height(&self.snapshot) - area.height).max(0.0));
        let furthest_details =
            geometry.asset_details.map_or(0.0, |area| self.furthest_asset_details_scroll(area.height));

        self.entries_scroll_points = self.entries_scroll_points.clamp(0.0, furthest_entries);
        self.places_scroll_points = self.places_scroll_points.clamp(0.0, furthest_places);
        self.asset_details_scroll_points = self.asset_details_scroll_points.clamp(0.0, furthest_details);
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        if let Some(form) = self.format_form.as_mut() {
            form.forget_painting();
        }

        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.shows_menus {
            return;
        }

        self.shows_menus = shows_menus;
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
