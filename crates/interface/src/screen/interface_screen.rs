use crate::animation_editors::animation_snapshot::FrameRange;
use std::collections::{BTreeSet, HashMap};

use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{CursorShape, RegionCommand, RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::layout::region_frame::RegionType;
use crate::screen::screen_place::ScreenPlace;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::asset_shelf_spec::AssetShelfSpec;

use crate::screen::area_dock::DOCK_DEFAULT_HEIGHT_POINTS;
use crate::screen::area_family::AreaFamily;
use crate::screen::area_pick::AreaPick;
use crate::screen::area_reader_index::AreaReaders;
use crate::screen::corner_drag::CornerDrag;
use crate::screen::docked_shelf::DockedShelf;
use crate::screen::draw_list_translation::command_in_screen;
use crate::screen::menu_hover_switch::{OpenMenu, switches_menu};
use crate::screen::paint_tally::PaintTally;
use crate::screen::screen_area::ScreenArea;
use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection, SplitLine};
use crate::screen::screen_reply::{
    AreaCommand, DividerMove, RouteStop, ScreenHitOwner, ScreenReply, ScreenRoute, WindowEdgeMove,
};
use crate::screen::screen_state::ScreenState;
use crate::screen::screen_tooltips::{HoveredControl, ScreenTooltips, hovered_control_of};
use crate::screen::window_frames::{WindowChrome, WindowEdge, WindowFrames};
use crate::screen::window_requests::WindowLayoutRequest;
use crate::screen::window_tree::WindowTree;
use crate::viewport_chrome::default_tool::DefaultToolContext;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_interface_draw::draw_list::DrawItem;

const SEE_THROUGH: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);

mod area_picking;
mod area_readers;
mod area_tree_operations;
mod corner_drags;
mod focus_mode;
mod frame_follow;
mod region_context;
pub mod render_view;
mod screen_painting;
mod shared_frames;
mod text_entry;
mod window_opening;
mod workspace_tools;

use render_view::RenderViewArea;

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
struct ToolKey {
    workspace: String,
    family: AreaFamily,
    mode: &'static str,
}

pub struct InterfaceScreen {
    screens: HashMap<String, ScreenState>,
    no_areas: Store<ScreenArea>,
    shown: Option<String>,
    width_points: f32,
    height_points: f32,
    pixels_per_point: f32,
    chrome: WindowChrome,
    frames: WindowFrames,
    window_areas: Store<ScreenArea>,
    hovered_area: Option<i64>,
    pointer_place: ScreenPlace,
    pressed_area: Option<i64>,
    focused_area: Option<i64>,
    text_editing_area: Option<i64>,
    dragged_split: Option<SplitLine>,
    dragged_corner: Option<CornerDrag>,
    dragged_edge: Option<WindowEdge>,
    active_tool: HashMap<ToolKey, String>,
    tool_context: DefaultToolContext,
    tools_project_epoch: u64,
    theme: DrawnTheme,
    painted_gaps: Vec<DrawItem>,
    composed: DrawList,
    composed_current: bool,
    changed_since_paint: bool,
    window_painted: bool,
    tally: PaintTally,
    clock_seconds: f64,
    shared_frames: Option<FrameRange>,
    tooltips: ScreenTooltips,
    shelf: Option<AssetShelfSpec>,
    shelf_revision: u64,
    compositor_shelf: Option<AssetShelfSpec>,
    compositor_shelf_revision: u64,
    revisions_given: u64,
    shelf_height_points: f32,
    asked_areas: BTreeSet<i64>,
    area_readers: AreaReaders,
    window_tree: WindowTree,
    focus_left_chrome: Option<WindowChrome>,
    window_requests: Vec<WindowLayoutRequest>,
    render_view: Option<RenderViewArea>,
    area_pick: Option<AreaPick>,
}

impl InterfaceScreen {
    pub fn new(width_points: f32, height_points: f32, pixels_per_point: f32) -> Self {
        crate::panels::panel_tables::prepare_panel_tables();
        crate::panels::recorded_tables::prepare_recorded_tables();
        crate::screen::bound_presses::prepare_bound_presses();

        let mut screen = Self {
            screens: HashMap::new(),
            no_areas: Default::default(),
            shown: None,
            width_points,
            height_points,
            pixels_per_point,
            chrome: WindowChrome::default(),
            frames: WindowFrames::default(),
            window_areas: Store::new(),
            hovered_area: None,
            pointer_place: ScreenPlace::Nowhere,
            pressed_area: None,
            focused_area: None,
            text_editing_area: None,
            dragged_split: None,
            dragged_corner: None,
            dragged_edge: None,
            active_tool: HashMap::new(),
            tool_context: DefaultToolContext::default(),
            tools_project_epoch: 0,
            theme: default_theme(),
            painted_gaps: Vec::new(),
            composed: DrawList { background: Some(SEE_THROUGH), items: Vec::new() },
            composed_current: false,
            changed_since_paint: true,
            window_painted: false,
            tally: PaintTally::default(),
            clock_seconds: 0.0,
            shared_frames: None,
            tooltips: ScreenTooltips::default(),
            shelf: None,
            shelf_revision: 0,
            compositor_shelf: None,
            compositor_shelf_revision: 0,
            revisions_given: 0,
            shelf_height_points: DOCK_DEFAULT_HEIGHT_POINTS,
            asked_areas: BTreeSet::new(),
            area_readers: AreaReaders::default(),
            window_tree: WindowTree::new(),
            focus_left_chrome: None,
            window_requests: Vec::new(),
            render_view: None,
            area_pick: None,
        };

        screen.place_window();

        screen
    }

    pub fn window_tree(&self) -> &WindowTree {
        &self.window_tree
    }

    pub fn knows_workspace(&self, workspace_id: &str) -> bool {
        self.screens.contains_key(workspace_id)
    }

    pub fn shown_workspace(&self) -> Option<&str> {
        self.shown.as_deref()
    }

    pub fn chrome(&self) -> &WindowChrome {
        &self.chrome
    }

    pub fn set_chrome(&mut self, chrome: WindowChrome) -> bool {
        if chrome == self.chrome {
            return false;
        }

        self.chrome = chrome;
        self.place_window();

        true
    }

    pub fn adopt_workspace(&mut self, workspace_id: &str, tree: ScreenAreaTree, uses_inspector: bool) -> bool {
        self.area_readers = AreaReaders::default();

        let placed_in = self.frames.tree;
        let pixels_per_point = self.pixels_per_point;
        let screen = self
            .screens
            .entry(workspace_id.to_owned())
            .or_insert_with(|| ScreenState::new(workspace_id, tree.clone(), placed_in, pixels_per_point));

        let tree_changed = screen.adopt_tree(tree);
        let inspector_changed = screen.set_uses_inspector(uses_inspector);

        if self.shown.as_deref() == Some(workspace_id) && inspector_changed {
            self.place_window();
        }

        let docks_changed = self.sync_docks();

        tree_changed || inspector_changed || docks_changed
    }

    pub fn show(&mut self, workspace_id: &str, tree: Option<ScreenAreaTree>) -> bool {
        self.area_readers = AreaReaders::default();

        match (self.screens.contains_key(workspace_id), tree) {
            (_, Some(tree)) => {
                let uses_inspector = self.screens.get(workspace_id).is_some_and(ScreenState::uses_inspector);

                self.adopt_workspace(workspace_id, tree, uses_inspector);
            }
            (true, None) => {}
            (false, None) => return false,
        }

        if self.shown.as_deref() == Some(workspace_id) {
            return true;
        }

        let inspector_before = self.shown_screen().is_some_and(ScreenState::uses_inspector);

        self.leave_hovered_area();
        self.shown = Some(workspace_id.to_owned());
        self.shelf = None;
        self.pressed_area = None;
        self.focused_area = None;
        self.text_editing_area = None;
        self.dragged_split = None;
        self.dragged_edge = None;
        self.note_window_changed();

        let inspector_after = self.shown_screen().is_some_and(ScreenState::uses_inspector);

        if inspector_before != inspector_after {
            self.place_window();
        }

        let (placed_in, pixels_per_point) = (self.frames.tree, self.pixels_per_point);

        if let Some(screen) = self.shown_screen_mut() {
            screen.place_in(placed_in, pixels_per_point);
            screen.forget_painting();
        }

        self.sync_docks();

        true
    }

    pub fn text_editing_area(&self) -> Option<i64> {
        self.text_editing_area
    }

    pub fn focus_passes_through(&self) -> bool {
        self.dialog_area().is_none() && self.text_editing_area.is_none()
    }

    pub fn keyed_area(&self) -> Option<i64> {
        self.dialog_area().or(self.text_editing_area).or(self.hovered_area)
    }

    pub fn passes_through_at(&self, point: RegionPoint) -> bool {
        if self.edge_at(point).is_some() {
            return false;
        }

        self.shown_screen().is_some_and(|screen| {
            screen.split_line_at(point).is_none()
                && screen
                    .area_at(point)
                    .is_some_and(|area| area.region().passes_through() && !area.takes_pointer_at(point))
        })
    }

    pub fn show_editor_in_area(&mut self, area_id: i64, shown: &ScreenEditor) -> bool {
        let Some(screen) = self.shown_screen_mut() else { return false };

        if !screen.show_editor_in_area(area_id, shown) {
            return false;
        }

        self.note_window_changed();
        self.sync_docks();

        true
    }

    pub fn set_asset_shelf(&mut self, shelf: Option<AssetShelfSpec>) -> bool {
        if shelf == self.shelf {
            return false;
        }

        self.shelf = shelf;
        self.revisions_given += 1;
        self.shelf_revision = self.revisions_given;

        self.sync_docks()
    }

    pub fn set_compositor_shelf(&mut self, shelf: Option<AssetShelfSpec>) -> bool {
        if shelf == self.compositor_shelf {
            return false;
        }

        self.compositor_shelf = shelf;
        self.revisions_given += 1;
        self.compositor_shelf_revision = self.revisions_given;

        self.sync_docks()
    }

    pub fn has_settling_dock(&self) -> bool {
        self.every_shown_area()
            .any(|area| area.dock.as_ref().is_some_and(|dock| dock.is_blending() || dock.is_hiding()))
    }

    pub fn sync_docks(&mut self) -> bool {
        let viewport_shelf = self.shelf.as_ref().map(|spec| (spec, self.shelf_revision));
        let compositor_shelf = self.compositor_shelf.as_ref().map(|spec| (spec, self.compositor_shelf_revision));
        let height_points = self.shelf_height_points;
        let shown = self.shown.as_deref();
        let mut changed = false;

        for (workspace_id, screen) in &mut self.screens {
            let is_shown = shown == Some(workspace_id.as_str());

            for area in screen.areas_mut().iter_mut() {
                if !is_shown {
                    changed |= area.clear_dock();
                    continue;
                }

                let shelf = match area.region().docked_shelf() {
                    Some(DockedShelf::Scene) => viewport_shelf,
                    Some(DockedShelf::Compositor) => compositor_shelf,
                    None if area.dock.is_some() => None,
                    None => continue,
                };

                changed |= area.adopt_shelf(shelf, height_points);
            }
        }

        if changed {
            self.note_window_changed();
            for screen in self.screens.values_mut() {
                screen.forget_painting();
            }
        }

        changed
    }

    pub fn bound_views(&self) -> std::collections::BTreeSet<u32> {
        self.screens.values().flat_map(ScreenState::areas).filter_map(|area| area.bound_view).collect()
    }

    pub fn bind_view(&mut self, area_id: i64, view: u32) -> bool {
        let Some(area) = self.shown_screen_mut().and_then(|screen| screen.area_mut(area_id)) else { return false };

        if area.bound_view == Some(view) {
            return true;
        }

        area.bound_view = Some(view);
        area.read_revision = None;

        true
    }

    pub fn forget_area_values(&mut self, area_id: i64) {
        if let Some(area) = self.area_mut(area_id) {
            area.read_revision = None;
        }
    }

    pub fn forget_workspace(&mut self, workspace_id: &str) {
        self.screens.remove(workspace_id);
        if self.shown.as_deref() == Some(workspace_id) {
            self.shown = None;
            self.note_window_changed();
        }
    }

    pub fn shown_screen(&self) -> Option<&ScreenState> {
        self.shown.as_ref().and_then(|id| self.screens.get(id))
    }

    pub fn shown_screen_mut(&mut self) -> Option<&mut ScreenState> {
        self.shown.as_ref().and_then(|id| self.screens.get_mut(id))
    }

    pub fn shown_areas(&self) -> &Store<ScreenArea> {
        self.shown_screen().map_or(&self.no_areas, ScreenState::areas)
    }

    pub fn window_areas(&self) -> &[ScreenArea] {
        &self.window_areas
    }

    pub fn shown_area(&self, area_id: i64) -> Option<&ScreenArea> {
        self.window_areas.by_id(area_id).or_else(|| self.shown_areas().by_id(area_id))
    }

    pub fn every_shown_area(&self) -> impl Iterator<Item = &ScreenArea> {
        self.window_areas.iter().chain(self.shown_areas().iter())
    }

    pub fn every_shown_area_mut(&mut self) -> impl Iterator<Item = &mut ScreenArea> {
        let tree_areas = match self.shown.as_ref().and_then(|id| self.screens.get_mut(id)) {
            Some(screen) => screen.areas_mut(),
            None => &mut [],
        };

        self.window_areas.iter_mut().chain(tree_areas.iter_mut())
    }

    pub fn area_mut(&mut self, area_id: i64) -> Option<&mut ScreenArea> {
        self.every_shown_area_mut().find(|area| area.id == area_id)
    }

    pub fn hovered_area(&self) -> Option<i64> {
        self.hovered_area
    }

    pub fn pointer_place(&self) -> ScreenPlace {
        self.pointer_place
    }

    fn region_place_at(&self, area_id: i64, point: RegionPoint) -> ScreenPlace {
        let region = self.shown_area(area_id).and_then(|area| {
            area.placed_regions()
                .iter()
                .filter(|placed| placed.rect.is_some_and(|rect| rect.contains(point)))
                .min_by_key(|placed| placed.region == RegionType::Window)
                .map(|placed| placed.region)
        });

        region.map_or(ScreenPlace::Nowhere, |region| ScreenPlace::Region { area: area_id, region })
    }

    pub fn dismiss_menu_of(&mut self, area_id: i64, control_id: &str) -> ScreenReply {
        self.route_to_area(area_id, &RegionEvent::MenuDismissed { control_id: control_id.to_owned() })
    }

    pub fn menu_to_switch_to(&self, open: &OpenMenu, point: RegionPoint) -> Option<String> {
        if !self.opens_from_menu_control(open.anchor) {
            return None;
        }

        let screen = self.shown_screen()?;
        let area = screen.area_at(point)?;
        let drawn = area.drawn_items();

        area.targets()
            .into_iter()
            .filter(|target| target.rect.contains(point))
            .find(|target| switches_menu(open, target, drawn, point))
            .map(|target| target.control_id)
    }

    fn opens_from_menu_control(&self, anchor: PointRect) -> bool {
        self.shown_areas().iter().any(|area| {
            area.targets()
                .iter()
                .any(|target| target.rect == anchor && target.enabled && target.kind == WidgetKind::Menu)
        })
    }

    pub fn hit_owner(&self, point: RegionPoint) -> ScreenHitOwner {
        if self.dialog_area().is_some() {
            return ScreenHitOwner::Screen;
        }
        if self.edge_at(point).is_some() || self.window_areas.iter().any(|area| area.frame.contains(point)) {
            return ScreenHitOwner::Screen;
        }

        let Some(screen) = self.shown_screen() else { return ScreenHitOwner::Screen };
        if screen.split_line_at(point).is_some() {
            return ScreenHitOwner::Screen;
        }
        let Some(area) = screen.area_at(point) else { return ScreenHitOwner::Screen };

        if area.region().draws_scene_view() && !area.takes_pointer_at(point) {
            return ScreenHitOwner::Viewport { area: area.id };
        }

        ScreenHitOwner::Screen
    }

    pub fn respond(&mut self, event: &RegionEvent) -> ScreenReply {
        if let Some(picked) = self.picked_area_for(event) {
            return picked;
        }

        let route = self.route_of(event);
        let mut reply = self.respond_unrouted(event);

        reply.route = route;

        reply
    }

    pub fn route_of(&self, event: &RegionEvent) -> Option<ScreenRoute> {
        let stopped = |stop: RouteStop| Some(ScreenRoute { stop: Some(stop), ..ScreenRoute::default() });
        let area = match event {
            RegionEvent::PointerPressed { point, .. }
            | RegionEvent::Scrolled { point, .. }
            | RegionEvent::ModifiedScroll { point, .. }
            | RegionEvent::Magnified { point, .. } => {
                if self.edge_at(*point).is_some() {
                    return stopped(RouteStop::WindowEdge);
                }
                if self.corner_zone_at(*point).is_some() {
                    return stopped(RouteStop::AreaCorner);
                }
                if self.shown_screen().is_some_and(|screen| screen.split_line_at(*point).is_some()) {
                    return stopped(RouteStop::SplitLine);
                }

                let Some(area) = self.area_id_at(*point) else { return stopped(RouteStop::NoAreaAtPoint) };

                if let Some(dialog_area) = self.dialog_area().filter(|dialog| *dialog != area) {
                    return stopped(RouteStop::BlockedByDialog { dialog_area });
                }

                area
            }
            RegionEvent::PointerReleased { .. } if self.dragged_edge.is_some() => {
                return stopped(RouteStop::WindowEdge);
            }
            RegionEvent::PointerReleased { .. } if self.dragged_split.is_some() => {
                return stopped(RouteStop::SplitLine);
            }
            RegionEvent::PointerReleased { .. } if self.dragged_corner.is_some() => {
                return stopped(RouteStop::AreaCorner);
            }
            RegionEvent::PointerReleased { .. } => {
                let Some(area) = self.pressed_area else { return stopped(RouteStop::NothingPressed) };

                area
            }
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } => {
                let Some(area) = self.keyed_area() else {
                    return stopped(RouteStop::NoFocusedArea);
                };

                area
            }
            _ => return None,
        };
        let shown = self.every_shown_area().find(|found| found.id == area)?;
        let point = match event {
            RegionEvent::PointerPressed { point, .. }
            | RegionEvent::PointerReleased { point, .. }
            | RegionEvent::Scrolled { point, .. }
            | RegionEvent::ModifiedScroll { point, .. }
            | RegionEvent::Magnified { point, .. } => Some(*point),
            _ => None,
        };
        let hit = point.and_then(|point| shown.targets().into_iter().rev().find(|target| target.rect.contains(point)));

        Some(ScreenRoute {
            area: Some(area),
            family: Some(shown.region().family()),
            control_enabled: hit.as_ref().is_some_and(|target| target.enabled),
            control: hit.map(|target| target.control_id),
            stop: None,
        })
    }

    fn respond_unrouted(&mut self, event: &RegionEvent) -> ScreenReply {
        match event {
            RegionEvent::Resized { width_points, height_points, pixels_per_point } => {
                self.resize(*width_points, *height_points, *pixels_per_point)
            }
            RegionEvent::PointerMoved { point, .. } => self.move_pointer(*point, event),
            RegionEvent::PointerPressed { point, .. } => self.press_pointer(*point, event),
            RegionEvent::PointerReleased { .. } => self.release_pointer(event),
            RegionEvent::PointerLeft => {
                self.leave_hovered_area();
                self.tooltips.leave(self.clock_seconds);

                ScreenReply { redraw: true, closes_tooltip: true, ..ScreenReply::default() }
            }
            RegionEvent::Scrolled { point, .. }
            | RegionEvent::ModifiedScroll { point, .. }
            | RegionEvent::Magnified { point, .. } => {
                self.tooltips.leave(self.clock_seconds);

                match self.area_id_at(*point) {
                    Some(area) if self.dialog_area().is_none_or(|dialog| dialog == area) => {
                        let mut answered = self.route_to_area(area, event);

                        answered.closes_tooltip = true;

                        answered
                    }
                    _ => ScreenReply { closes_tooltip: true, ..ScreenReply::default() },
                }
            }
            RegionEvent::KeyPressed { .. }
            | RegionEvent::TextTyped { .. }
            | RegionEvent::MenuChosen { .. }
            | RegionEvent::MenuDismissed { .. }
            | RegionEvent::ColourChosen { .. } => {
                self.tooltips.leave(self.clock_seconds);

                let mut answered = match self.keyed_area() {
                    Some(area) => self.route_to_area(area, event),
                    None => ScreenReply::default(),
                };

                answered.closes_tooltip = true;

                answered
            }
        }
    }

    pub fn bounds(&self) -> PointRect {
        PointRect::new(0.0, 0.0, self.width_points, self.height_points)
    }

    pub fn wants_frames(&self) -> bool {
        self.tooltips.is_timing() || self.every_shown_area().any(|area| area.region().wants_frames())
    }

    pub fn note_showing_tooltips(&mut self, shows_tooltips: bool) {
        self.tooltips.note_showing_tooltips(shows_tooltips);
    }

    pub fn hide_area_headers(&mut self) {
        for area in self.every_shown_area_mut() {
            area.hide_header_region();
        }
    }

    pub fn advance_time(&mut self, elapsed_seconds: f32) -> ScreenReply {
        let mut merged = ScreenReply::default();

        for area in self.every_shown_area_mut().filter(|area| area.region().wants_frames()) {
            let answered = area.region_mut().advance_time(elapsed_seconds);
            let area_reply = screen_reply_of(area, answered);

            merged.redraw |= area_reply.redraw;
            merged.commands.extend(area_reply.commands);
        }

        self.clock_seconds += f64::from(elapsed_seconds);

        let window = self.bounds();

        merged.tooltip_popup = self.tooltips.settled(window, self.clock_seconds);

        merged
    }

    fn place_window(&mut self) {
        let uses_inspector = self.shown_screen().is_some_and(ScreenState::uses_inspector);

        self.frames = self.chrome.frames(self.width_points, self.height_points, uses_inspector, self.pixels_per_point);

        let mut kept = std::mem::take(&mut self.window_areas).into_vec();
        let pixels_per_point = self.pixels_per_point;

        self.window_areas = self
            .frames
            .parts
            .iter()
            .map(|placed| match kept.iter().position(|area| area.matches(placed)) {
                Some(index) => {
                    let mut area = kept.swap_remove(index);

                    area.adopt_frame(placed, pixels_per_point);

                    area
                }
                None => ScreenArea::new(placed, pixels_per_point, ""),
            })
            .collect();

        let placed_in = self.frames.tree;

        if let Some(screen) = self.shown_screen_mut() {
            screen.place_in(placed_in, pixels_per_point);
        }

        self.note_window_changed();
        self.window_painted = false;
        self.sync_docks();
    }

    fn resize(&mut self, width_points: f32, height_points: f32, pixels_per_point: f32) -> ScreenReply {
        self.width_points = width_points;
        self.height_points = height_points;
        self.pixels_per_point = pixels_per_point;
        self.place_window();

        if let Some(screen) = self.shown_screen_mut() {
            screen.forget_painting();
        }

        ScreenReply { redraw: true, areas_moved: true, ..ScreenReply::default() }
    }

    fn corner_zone_at(&self, point: RegionPoint) -> Option<i64> {
        if self.dialog_area().is_some() {
            return None;
        }

        self.shown_screen().and_then(|screen| screen.corner_zone_at(point))
    }

    fn edge_at(&self, point: RegionPoint) -> Option<WindowEdge> {
        self.frames.edges.iter().find(|line| line.grab_rect().contains(point)).map(|line| line.edge)
    }

    fn move_pointer(&mut self, point: RegionPoint, event: &RegionEvent) -> ScreenReply {
        if let Some(edge) = self.dragged_edge {
            return self.drag_edge(edge, point, false);
        }
        if let Some(line) = self.dragged_split {
            return self.drag_split(line, point, false);
        }
        if self.dragged_corner.is_some() {
            return ScreenReply { cursor: CursorShape::Hand, ..ScreenReply::default() };
        }
        if let Some(area) = self.pressed_area {
            return self.route_to_area(area, event);
        }

        let edge = self.edge_at(point);
        let corner = if edge.is_some() { None } else { self.corner_zone_at(point) };
        let line = if edge.is_some() || corner.is_some() {
            None
        } else {
            self.shown_screen().and_then(|screen| screen.split_line_at(point))
        };
        let under = if edge.is_some() || corner.is_some() || line.is_some() { None } else { self.area_id_at(point) };
        let under = match self.dialog_area() {
            Some(dialog) => under.filter(|area| *area == dialog),
            None => under,
        };

        if under != self.hovered_area {
            self.leave_hovered_area();
            self.hovered_area = under;
        }

        self.pointer_place = match (edge, corner, line, under) {
            (Some(_), _, _, _) | (_, _, Some(_), _) => ScreenPlace::Border,
            (_, Some(_), _, _) => ScreenPlace::AreaCorner,
            (_, _, _, Some(area)) => self.region_place_at(area, point),
            _ => ScreenPlace::Nowhere,
        };
        if let Some(edge) = edge {
            return ScreenReply { cursor: edge_cursor_of(edge), ..ScreenReply::default() };
        }
        if corner.is_some() {
            return ScreenReply { cursor: CursorShape::Hand, ..ScreenReply::default() };
        }
        if let Some(line) = line {
            return ScreenReply { cursor: resize_cursor_of(line.direction), ..ScreenReply::default() };
        }

        let mut answered = match under {
            Some(area) => self.route_to_area(area, event),
            None => ScreenReply::default(),
        };
        let hovered_control = under.and_then(|area| self.hovered_control_at(area, point));
        let is_forced = matches!(event, RegionEvent::PointerMoved { modifiers, .. } if modifiers.option);

        self.tooltips.note_hover(hovered_control, point, is_forced, self.clock_seconds);

        answered.pointer_area = under;

        answered
    }

    fn hovered_control_at(&self, area_id: i64, point: RegionPoint) -> Option<HoveredControl> {
        let area = self.every_shown_area().find(|area| area.id == area_id)?;
        let target = area.targets().into_iter().rev().find(|target| target.rect.contains(point))?;

        hovered_control_of(area_id, &target)
    }

    pub fn dialog_area(&self) -> Option<i64> {
        self.every_shown_area().find(|area| area.region().holds_dialog()).map(|area| area.id)
    }

    fn press_pointer(&mut self, point: RegionPoint, event: &RegionEvent) -> ScreenReply {
        self.tooltips.note_pressed(self.clock_seconds);

        if let Some(dialog) = self.dialog_area() {
            if self.area_id_at(point) != Some(dialog) {
                return ScreenReply::default();
            }

            self.pressed_area = Some(dialog);
            self.focused_area = Some(dialog);

            return self.route_to_area(dialog, event);
        }
        if let Some(edge) = self.edge_at(point) {
            self.dragged_edge = Some(edge);

            return ScreenReply { cursor: edge_cursor_of(edge), ..ScreenReply::default() };
        }
        if let Some(area) = self.corner_zone_at(point) {
            self.focused_area = Some(area);
            self.start_corner_drag(area, event);

            return ScreenReply { cursor: CursorShape::Hand, corner_pressed: Some(area), ..ScreenReply::default() };
        }
        if let Some(line) = self.shown_screen().and_then(|screen| screen.split_line_at(point)) {
            self.dragged_split = Some(line);

            return ScreenReply { cursor: resize_cursor_of(line.direction), ..ScreenReply::default() };
        }

        let Some(area) = self.area_id_at(point) else { return ScreenReply::default() };

        self.pressed_area = Some(area);
        self.focused_area = Some(area);

        self.route_to_area(area, event)
    }

    fn release_pointer(&mut self, event: &RegionEvent) -> ScreenReply {
        self.tooltips.note_released();

        if let (Some(edge), RegionEvent::PointerReleased { point, .. }) = (self.dragged_edge.take(), event) {
            return self.drag_edge(edge, *point, true);
        }
        if let (Some(line), RegionEvent::PointerReleased { point, .. }) = (self.dragged_split.take(), event) {
            return self.drag_split(line, *point, true);
        }
        if let (Some(drag), RegionEvent::PointerReleased { point, .. }) = (self.dragged_corner.take(), event) {
            return self.finish_corner_drag(drag, *point);
        }

        match self.pressed_area.take() {
            Some(area) => self.route_to_area(area, event),
            None => ScreenReply::default(),
        }
    }

    fn drag_edge(&mut self, edge: WindowEdge, point: RegionPoint, finished: bool) -> ScreenReply {
        let frames = self.frames.clone();
        let moved = self.chrome.adopt_edge_point(edge, point, &frames);

        if moved {
            self.place_window();
        }

        ScreenReply {
            redraw: moved,
            cursor: edge_cursor_of(edge),
            window_edge: Some(WindowEdgeMove {
                edge,
                sidebar_width_points: self.chrome.sidebar_width_points,
                inspector_width_points: self.chrome.inspector_width_points,
                outliner_share: self.chrome.outliner_share,
                finished,
            }),
            areas_moved: moved,
            ..ScreenReply::default()
        }
    }

    fn drag_split(&mut self, line: SplitLine, point: RegionPoint, finished: bool) -> ScreenReply {
        let fraction = line.fraction_at(point);
        let moved = self.shown_screen_mut().is_some_and(|screen| screen.set_fraction(line.id, fraction));

        if moved {
            self.note_window_changed();
        }

        ScreenReply {
            redraw: moved,
            cursor: resize_cursor_of(line.direction),
            divider: Some(DividerMove { split_id: line.id, fraction, finished }),
            areas_moved: moved,
            ..ScreenReply::default()
        }
    }

    fn area_id_at(&self, point: RegionPoint) -> Option<i64> {
        if let Some(area) = self.window_areas.iter().find(|area| area.frame.contains(point)) {
            return area.receives_pointer_at(point).then_some(area.id);
        }

        let area = self.shown_screen()?.area_at(point)?;

        area.receives_pointer_at(point).then_some(area.id)
    }

    pub fn leave_hovered_area(&mut self) {
        if let Some(area) = self.hovered_area.take() {
            self.route_to_area(area, &RegionEvent::PointerLeft);
        }
    }

    fn route_to_area(&mut self, area_id: i64, event: &RegionEvent) -> ScreenReply {
        let Some(area) = self.area_mut(area_id) else {
            return ScreenReply::default();
        };

        let content_before = area.content;
        let shelf_before = area.region().docked_shelf();
        let mut answered = area.respond(event);

        area.adopt_region_menu_press(event, &mut answered.commands);

        let asks = answered.redraw || !answered.commands.is_empty();
        let shelf_moved = area.region().docked_shelf() != shelf_before;
        let moved = area.content != content_before;
        let docked_height = area.dock.as_ref().map(|dock| dock.height_points);
        let editing = text_editing_change(&answered.commands, area_id);
        let mut reply = screen_reply_of(area, answered);

        if let Some(editing) = editing {
            self.text_editing_area = editing;
        }
        if asks {
            self.asked_areas.insert(area_id);
        }

        let moved = moved || (shelf_moved && self.sync_docks());

        if moved {
            if let Some(height) = docked_height {
                self.shelf_height_points = height;
            }

            self.note_window_changed();
            reply.areas_moved = true;
            reply.redraw = true;
        }

        reply
    }
}

fn text_editing_change(commands: &[RegionCommand], area_id: i64) -> Option<Option<i64>> {
    commands.iter().find_map(|command| match command {
        RegionCommand::StartTextEditing { .. } => Some(Some(area_id)),
        RegionCommand::EndTextEditing => Some(None),
        _ => None,
    })
}

fn screen_reply_of(area: &ScreenArea, answered: RegionReply) -> ScreenReply {
    let family = area.region().family();
    let commands = answered
        .commands
        .into_iter()
        .map(|command| AreaCommand { area: area.id, family, command: command_in_screen(command, area.content) })
        .collect();

    ScreenReply {
        redraw: answered.redraw,
        cursor: answered.cursor,
        tooltip: area.hovered_tooltip().or(answered.tooltip),
        hides_cursor: answered.hides_cursor,
        commands,
        passes_through: area.region().passes_through(),
        ..ScreenReply::default()
    }
}

fn resize_cursor_of(direction: SplitDirection) -> CursorShape {
    match direction {
        SplitDirection::SideBySide => CursorShape::HorizontalResize,
        SplitDirection::Stacked => CursorShape::VerticalResize,
    }
}

fn edge_cursor_of(edge: WindowEdge) -> CursorShape {
    if edge.is_vertical() { CursorShape::HorizontalResize } else { CursorShape::VerticalResize }
}

#[cfg(test)]
mod bound_view_tests;
