use melyth_action_values::operator_connection::OperatorId;
use melyth_interface::screen::bound_presses::pressed_operation_of_bound;
use melyth_interface::screen::screen_place::ScreenPlace;
use std::collections::{BTreeSet, HashSet};
use std::time::Instant;

use glam::Vec2;
use melyth_actions::keymap_requests::keymap_spaces::KeymapSpaces;
use melyth_application::engine_host::hosted_engine_of;
use melyth_control::control_pump::{poll_control, start_control};
use melyth_engine_rpc::control_edge::ControlEdge;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_screen::file_select_actions::opened_project_file;
use melyth_hosting::ffi_screen::melyth_popup_hosted::{adopt_hosted_events, hosted_popover_of};
use melyth_hosting::ffi_screen::melyth_screen_app_operators::{PointerPlace, pointer_place_of, ran_app_operator};
use melyth_hosting::ffi_screen::melyth_screen_commands::{advanced_screen, drop_node_asset, routed_event};
use melyth_hosting::ffi_screen::melyth_screen_drop::dropped_on_property;
use melyth_hosting::ffi_screen::melyth_screen_keymap_runs::{binding_polls, ran_pressed_binding};
use melyth_hosting::ffi_screen::melyth_screen_operator::{
    ran_operator_in_area, ran_operator_in_screen, set_engine_mode,
};
use melyth_hosting::ffi_screen::melyth_screen_operator_reach::operator_reach;
use melyth_hosting::ffi_screen::melyth_screen_pointer_keys::pointer_operation_of;
use melyth_hosting::ffi_screen::melyth_screen_refresh::refresh_reached_areas;
use melyth_hosting::ffi_screen::melyth_screen_tool_keys::shown_viewport_mode;
use melyth_hosting::interface_orchestrator::pointer_picks::{RegionGesture, applied_region_gesture};
use melyth_hosting::interface_region_content::melyth_region_properties::refresh_properties_values;
use melyth_hosting::part_hosts::properties_host::{properties_editor_of, properties_editor_of_mut};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::region_event::{CursorShape, KeyModifiers, RegionEvent};
use melyth_interface::screen::melyth_popup_hosted::supply_hosted;
use melyth_interface::screen::melyth_screen_commands::forget_window_bar_values;
use melyth_interface::screen::melyth_screen_drop::drop_target_at;
use melyth_interface::screen::melyth_screen_editor_types::shown_editor_chosen;
use melyth_interface::screen::melyth_screen_keymap_runs::KeymapRun;
use melyth_interface::screen::melyth_screen_keymap_runs::binding_polls_over;
use melyth_interface::screen::melyth_screen_menus::{chosen_session_operation, reference_menu_popup_spec};
use melyth_interface::screen::melyth_screen_operator::mode_operation;
use melyth_interface::screen::melyth_screen_operator::viewport_area_of_screen;
use melyth_interface::screen::melyth_screen_operator_reach::OperatorReach;
use melyth_interface::screen::melyth_screen_tool_keys::active_object_data;
use melyth_interface::screen::melyth_screen_tool_keys::engine_mode_identifier;
use melyth_interface::screen::melyth_screen_tool_keys::live_keymaps;
use melyth_interface::screen::recent_files_menu::list_recent_files;
use melyth_interface::view_state::file_select_operation::FileSelectOperation;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_orchestrator::ffi_view::view::orbit_pivot::OrbitPivot;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_interface_orchestrator::open_eyedropper::OpenEyedropper;

use melyth_engine_session::tool_gizmo_values::EditToolGizmoKind;
use melyth_interface::screen::melyth_screen_tool_keys::polled_keymaps;
use melyth_interface::view_state::hosted_popover::HostedPopover;
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::view_state::window_facts::WindowFacts;
use melyth_render_core::interface_icons::icon_atlas_pack::packed_icon_atlas;
use melyth_screen_values::gizmo_tool::GizmoTool;
use melyth_screen_values::l16_ui_tools::AnglePick;

use crate::component_shot::offscreen_surface_with_alpha;
use crate::engine_start::started_melyth_engine;
use crate::host_shot_composite::{ViewportPixels, composed_shot};
use crate::host_shown_area::ShownArea;
use crate::interface_session::session_dialogs::SessionDialogs;
use crate::interface_session::session_recovery::SessionRecovery;
use crate::splash_popup::{laid_out_splash, splash_popup_spec, splash_properties, splash_size_points};
use melyth_actions::render_gpu_core::camera::orbit_camera_startup::{OrbitSettings, ZoomSettings};
use melyth_foundation::interface_theme::text_caret::note_caret_phase;
use melyth_interface::hit_path::menu_choice::{ChoiceMenuOperation, MenuChoice};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::shortcut_edit::ShortcutEdit;
use melyth_interface::popup::hosted_region::menu_choice_of;
use melyth_interface::popup::popup_event::PopupEvent;
use melyth_interface::popup::popup_openers::PopupOpeners;
use melyth_interface::popup::popup_reply::{PickedValue, PopupId};
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface::screen::window_frames::WindowChrome;
use melyth_screen_values::navigation_drag::NavigationDrag;
use melyth_session::user_state::{UserState, read_default_user_state, write_default_user_state};

use crate::host_error::HostError;
use crate::host_keymap::pressed_operators;
use crate::host_pointer_gesture::HostPointerGesture;
use crate::host_preferences::{PreferencesState, default_preferences_state};
use crate::host_viewport::{ViewportDrag, ViewportScroll, modifier_flags_of};
use crate::host_window::write_pasteboard_text;
use crate::interface_style::InterfaceStyle;
use melyth_actions::keymap::bound_operation::BoundOperation;
use melyth_actions::keymap::pressed_binding::opened_menu_of_pressed;
use melyth_actions::operator_names::help_links::property_guide_url;
use melyth_control::control_pump;
use melyth_engine::part_workers::any_part_preparing;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::operator_enum_menus::opens_enum_menu_over;
use melyth_interface::screen::paint_tally::PaintTally;
use melyth_io_core::rpc_server::RpcError;
use melyth_render::renderer_core_viewport_new::{gpu::Gpu, window_surface::WindowSurface};
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;
use melyth_screen_values::screen_layout::edit_mesh_tools::EditMeshTools;
use melyth_screen_values::screen_layout::object_mode_tools::ObjectModeTools;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

mod animation_framing;
mod area_refresh;
mod area_tree_runs;
mod batch_rename;
mod canvas_views;
mod child_window_store;
mod child_windows;
mod clear_recent;
mod clip_view;
mod context_setters;
mod eyedropper;
mod file_select;
mod first_person;
mod icon_supply;
mod interface_choice;
pub mod key_route;
mod menu_search;
mod modal_status;
mod modal_transform;
mod operator_outcomes;
mod painting;
mod panels;
mod pointer;
mod popups;
pub mod project_files;
pub mod repeated_operations;
pub mod save_prompt;
mod screen_targets;
mod sequencer_view;
mod session_dialogs;
pub mod session_recovery;
mod shelf_popover;
mod shortcut_capture;
mod tool_modals;
mod tool_rows;
pub mod twin_digest;
mod twin_digest_replies;
mod twin_regions;
mod twin_steps;
mod viewports;
pub mod window_commands;
mod workspace_rows;

use child_window_store::ChildWindows;
use icon_supply::{SuppliedIcons, supply_icons};

const GIZMO_REACH_POINTS: f32 = 10.0;
const ESCAPE_KEY: &str = "escape";

pub struct InterfaceSession {
    melyth: MelythEngine,
    control: ControlEdge,
    entry: ScreenEntry,
    popups: PopupStack,
    popup_openers: PopupOpeners,
    eyedropper: Option<OpenEyedropper>,
    capturing_shortcut: Option<(ShortcutEdit, PopupId)>,
    popups_drawn_over: bool,
    opened_at: Instant,
    pixels_per_point: f32,
    supplied_icons: SuppliedIcons,
    atlas: GlyphAtlas,
    cursor: CursorShape,
    hides_cursor: bool,
    hosted: std::collections::BTreeMap<u32, HostedPopover>,
    known_workspaces: std::collections::BTreeMap<String, (ScreenAreaTree, bool)>,
    workspace_order: Vec<String>,
    gesture: Option<HostPointerGesture>,
    viewport_navigation: Option<(ViewportDrag, RegionPoint)>,
    angle_pick: Option<(u32, AnglePick, RegionPoint)>,
    region_gesture: Option<RegionGesture>,
    waiting_region_operation: Option<PressedOperation>,
    splash_popup: Option<PopupId>,
    dialogs: SessionDialogs,
    last_key_route: Option<key_route::KeyRoute>,
    gizmo_drag: Option<u32>,
    next_gizmo_gesture: u64,
    panel: Option<ScreenEntry>,
    panel_icons: SuppliedIcons,
    panel_wanted: Option<ScreenEditor>,
    child_windows: ChildWindows,
    views_animating: bool,
    first_person_last_pixel: Option<Vec2>,
    last_pointer_point: Option<RegionPoint>,
    sculpt_stroke: Option<u32>,
    user_state: UserState,
    preferences_state: PreferencesState,
    interface_style: InterfaceStyle,
    areas_asked: bool,
    areas_refreshed_through: u64,
    recovery: SessionRecovery,
}

impl InterfaceSession {
    pub fn started(
        surface: RetainedWindow,
        width_points: f32,
        height_points: f32,
        pixels_per_point: f32,
    ) -> Result<Self, HostError> {
        let mut screen = InterfaceScreen::new(width_points, height_points, pixels_per_point);

        screen.note_showing_tooltips(true);

        let physical_memory_bytes = objc2_foundation::NSProcessInfo::processInfo().physicalMemory();
        let melyth = started_melyth_engine(physical_memory_bytes)?;

        let preferences_state = default_preferences_state();

        Ok(Self {
            melyth,
            control: ControlEdge::default(),
            entry: ScreenEntry {
                screen,
                drawn_theme_revision: 0,
                surface,
                facts: WindowFacts::default(),
                hosts: ScreenHosts { preferences_values: Some(preferences_state.snapshot()), ..ScreenHosts::default() },
                opened_popups: Vec::new(),
                popups_drawn: 0,
                areas_read_through: 0,
            },
            atlas: GlyphAtlas::new(INTERFACE_FONT_BYTES, pixels_per_point)?,
            cursor: CursorShape::Arrow,
            hides_cursor: false,
            pixels_per_point,
            supplied_icons: SuppliedIcons::default(),
            popups: PopupStack::new(),
            popup_openers: PopupOpeners::default(),
            eyedropper: None,
            capturing_shortcut: None,
            popups_drawn_over: false,
            opened_at: Instant::now(),
            hosted: std::collections::BTreeMap::new(),
            known_workspaces: std::collections::BTreeMap::new(),
            workspace_order: Vec::new(),
            gesture: None,
            viewport_navigation: None,
            angle_pick: None,
            region_gesture: None,
            waiting_region_operation: None,
            splash_popup: None,
            dialogs: SessionDialogs::default(),
            last_key_route: None,
            gizmo_drag: None,
            next_gizmo_gesture: 1,
            panel: None,
            panel_icons: SuppliedIcons::default(),
            panel_wanted: None,
            child_windows: ChildWindows::default(),
            views_animating: false,
            first_person_last_pixel: None,
            last_pointer_point: None,
            sculpt_stroke: None,
            user_state: read_default_user_state(),
            preferences_state,
            interface_style: InterfaceStyle::default(),
            areas_asked: true,
            areas_refreshed_through: 0,
            recovery: SessionRecovery::off(),
        })
    }

    pub fn show_workspace(&mut self, workspace: &str, tree: Option<ScreenAreaTree>) -> bool {
        if !self.entry.screen.show(workspace, tree) {
            return false;
        }

        self.areas_asked = true;
        self.entry.screen.ask_window_areas();
        self.sync_properties_tabs();

        true
    }

    pub fn adopt_workspace(&mut self, workspace: &str, tree: ScreenAreaTree, uses_inspector: bool) -> bool {
        if !self.known_workspaces.contains_key(workspace) {
            self.workspace_order.push(workspace.to_owned());
        }

        self.known_workspaces.insert(workspace.to_owned(), (tree.clone(), uses_inspector));

        self.entry.screen.adopt_workspace(workspace, tree, uses_inspector)
    }

    pub fn set_chrome(&mut self, chrome: WindowChrome) -> bool {
        if !self.entry.screen.set_chrome(chrome) {
            return false;
        }

        self.areas_asked = true;
        self.entry.screen.ask_window_areas();
        self.sync_properties_tabs();

        true
    }

    fn sync_properties_tabs(&mut self) {
        let melyth = &mut self.melyth;

        for area in self.entry.screen.every_shown_area_mut() {
            let Some(editor) = properties_editor_of_mut(area) else { continue };

            let tab = editor.chosen_tab().to_owned();

            if !tab.is_empty() && editor.shown_tab() != tab {
                refresh_properties_values(editor, melyth, &tab);
            }
        }
    }

    pub fn set_facts(&mut self, facts: WindowFacts) {
        if self.entry.facts != facts {
            self.areas_asked = true;
            self.entry.screen.ask_window_areas();
        }

        self.entry.facts = facts;
    }

    pub fn melyth(&mut self) -> &mut MelythEngine {
        &mut self.melyth
    }

    pub fn hides_cursor(&self) -> bool {
        self.hides_cursor
    }

    pub fn cursor(&self) -> CursorShape {
        self.cursor
    }

    pub fn refreshed_areas(&mut self) {
        refresh_reached_areas(&mut self.melyth, &mut self.entry);
    }

    pub fn respond(&mut self, event: &RegionEvent) -> bool {
        self.areas_asked = true;

        match event {
            RegionEvent::PointerMoved { point, .. }
            | RegionEvent::PointerPressed { point, .. }
            | RegionEvent::PointerReleased { point, .. } => {
                self.last_pointer_point = Some(*point);
            }
            RegionEvent::PointerLeft => {
                self.last_pointer_point = None;
            }
            _ => {}
        }

        if let RegionEvent::PointerPressed { .. } = event {
            let pressed_at_seconds = self.seconds();

            self.popups.hold_tooltips_until_movement(pressed_at_seconds);
        }

        if self.responded_shortcut_capture(event) || self.switched_menu(event) {
            return true;
        }

        if !self.popups.is_empty() {
            let reply = self.popups.respond(&PopupEvent::Region(event.clone()), self.seconds(), &mut self.atlas);

            self.dismissed_popup_openers(&reply);

            if self.answered_dialog(&reply) {
                return true;
            }

            let splash_picks: Vec<PressedOperation> = reply
                .choices
                .iter()
                .filter(|choice| self.splash_popup == Some(choice.popup))
                .filter_map(|choice| match &choice.picked {
                    PickedValue::Operation(ChoiceMenuOperation::Session(operation)) => Some(operation.clone()),
                    _ => None,
                })
                .collect();

            for operation in &splash_picks {
                if self.responded_splash_choice(operation) {
                    self.refreshed_areas();
                }
            }

            let chosen: Vec<RegionEvent> = reply
                .choices
                .iter()
                .filter(|choice| self.splash_popup != Some(choice.popup))
                .filter_map(|choice| {
                    let chosen = match &choice.picked {
                        PickedValue::Pressed => Some(MenuChoice::Value(choice.control_id.clone())),
                        picked => menu_choice_of(picked),
                    };

                    chosen
                        .map(|chosen| RegionEvent::MenuChosen { control_id: choice.control_id.clone(), choice: chosen })
                })
                .collect();

            self.ran_chosen_menu_rows(chosen);

            if !reply.closed.is_empty() && self.popups.is_empty() {
                self.repaint_every_region();
            }

            if reply.consumed {
                return reply.redraw || self.entry.screen.needs_paint();
            }
        }

        if self.responded_eyedropper(event)
            || self.responded_first_person(event)
            || self.responded_modal_transform(event)
            || self.responded_tool_modal(event)
        {
            return true;
        }

        if let Some(ran) = self.ran_side_button(event) {
            return ran;
        }

        let outcome = routed_event(&mut self.melyth, &mut self.entry, event);

        self.cursor = outcome.cursor;
        self.hides_cursor = outcome.hides_cursor;

        if let Some(shown) = &outcome.workspace_shown {
            self.show_opening_mode(shown);
            self.refreshed_areas();
        }

        if let Some((_, request)) = outcome.cache_file_open {
            self.asked_file_select(FileSelectOperation::OpenCacheFile(request));
        }

        if outcome.file_open.is_some() {
            self.asked_file_select(FileSelectOperation::OpenText);
        }

        if let Some(started) = &outcome.drag {
            self.carry_drag(started.payload.clone(), started.from);
        }

        if let Some(text) = &outcome.clipboard {
            write_pasteboard_text(text);
        }

        let left_to_app = match outcome.operator {
            Some((operation, area)) => self.ran_left_over_operator(&operation, area, event),
            None => false,
        };
        let carried = self.followed_carried_drag(event);

        self.open_requested_popups();

        let taken = carried || left_to_app || self.entry.screen.needs_paint() || !self.popups.is_empty();

        if self.popups.is_empty()
            && let RegionEvent::KeyPressed { key, modifiers } = event
            && self.entry.screen.focus_passes_through()
        {
            return self.run_pressed_key(key, *modifiers) || taken;
        }

        if self.popups.is_empty() {
            return self.ran_pointer_event(event) || taken;
        }

        taken
    }

    fn ran_left_over_operator(&mut self, operation: &PressedOperation, area: i64, event: &RegionEvent) -> bool {
        if let Some(changed) = self.ran_screen_operation(operation, Some(area)) {
            return changed;
        }

        if let PressedOperation::PropertyManual { path } = operation {
            let url = property_guide_url(path);
            let opened = crate::host_menu_choices::open_help_url(&url);

            return opened;
        }

        if operation.operator() == Some(OperatorId::WM_SPLASH) {
            return self.open_splash();
        }

        if let Some(ran) = self.ran_session_operator(operation) {
            return ran;
        }

        if self.started_eyedropper(operation) {
            return true;
        }

        if let Some(editor) = panel_operator_editor(operation) {
            self.ask_for_panel(editor);

            return true;
        }

        let place = match event {
            RegionEvent::PointerPressed { point, modifiers, .. } => {
                pointer_place_of(&self.entry.screen, *point, self.pixels_per_point, false, *modifiers)
            }
            _ => None,
        };

        if !ran_app_operator(&mut self.melyth, operation, place) {
            return false;
        }

        self.entry.hosts.record_operator(&operation.control_id());
        self.refreshed_areas();

        true
    }

    fn run_pressed_key(&mut self, key: &str, modifiers: KeyModifiers) -> bool {
        if key == ESCAPE_KEY && self.waiting_region_operation.take().is_some() {
            return true;
        }

        let hovered = self.entry.screen.hovered_area();
        let family = self
            .entry
            .screen
            .every_shown_area()
            .find(|area| Some(area.id) == hovered)
            .map(|area| area.region().family());
        let live = self.live_keymaps(family);
        let candidates: Vec<_> = pressed_operators(key, modifier_flags_of(modifiers), &live)
            .into_iter()
            .filter(|binding| binding_polls_over(&binding.bound, family))
            .collect();
        let matched = candidates.len();
        let Some(pressed) = candidates.into_iter().find(|binding| binding_polls(&mut self.melyth, &binding.bound))
        else {
            self.last_key_route = Some(key_route::KeyRoute::unbound(matched));

            return false;
        };

        if let Some(menu) = opened_menu_of_pressed(&pressed) {
            self.last_key_route = Some(key_route::KeyRoute::of(&pressed, "menu"));

            return self.open_named_menu(menu, hovered);
        }
        if let BoundOperation::Operator { operator, choice } = &pressed.bound
            && let Some(menu) = opens_enum_menu_over(&self.melyth.engine.published_snapshot(), *operator, choice)
        {
            self.last_key_route = Some(key_route::KeyRoute::of(&pressed, "operator menu"));

            return self.open_operator_enum_menu(&menu, hovered);
        }
        if let Some(run) = ran_pressed_binding(&mut self.melyth, &mut self.entry, &pressed.bound) {
            self.last_key_route = Some(key_route::KeyRoute::of(&pressed, "screen binding"));

            return self.finished_keymap_run(run);
        }

        self.last_key_route = Some(key_route::KeyRoute::of(&pressed, "operator"));

        let place = self
            .last_pointer_point
            .and_then(|point| pointer_place_of(&self.entry.screen, point, self.pixels_per_point, false, modifiers))
            .or_else(|| {
                self.entry.screen.every_shown_area().find(|area| Some(area.id) == hovered).and_then(|area| {
                    let point = RegionPoint {
                        x: area.content.x + area.content.width * 0.5,
                        y: area.content.y + area.content.height * 0.5,
                    };

                    pointer_place_of(&self.entry.screen, point, self.pixels_per_point, false, modifiers)
                })
            });

        let Some(operation) = pressed_operation_of_bound(&pressed.bound) else { return false };

        self.run_operator_at(&operation, place)
    }

    fn finished_keymap_run(&mut self, run: KeymapRun) -> bool {
        match run {
            KeymapRun::Ran => {
                self.refreshed_areas();

                true
            }
            KeymapRun::ShowNextWorkspace { backwards } => self.shown_next_workspace(backwards),
            KeymapRun::ToggleEditMode => {
                let wanted = match self.shown_mode() {
                    ViewportMode::Object => ViewportMode::Edit,
                    _ => ViewportMode::Object,
                };

                self.shown_in_mode(wanted)
            }
        }
    }

    fn shown_in_mode(&mut self, wanted: ViewportMode) -> bool {
        let Some(area_id) = viewport_area_of_screen(&self.entry.screen) else {
            return set_engine_mode(&mut self.melyth, wanted);
        };

        let ran = ran_operator_in_area(&mut self.melyth, &mut self.entry, area_id, &mode_operation(wanted));

        self.open_requested_popups();

        ran.is_some()
    }

    fn shown_next_workspace(&mut self, backwards: bool) -> bool {
        let known = self.shelved_workspaces();
        let Some(shown) = self.entry.screen.shown_workspace().map(str::to_owned) else {
            return false;
        };
        let Some(place) = known.iter().position(|workspace| *workspace == shown) else {
            return false;
        };

        let step = if backwards { known.len() - 1 } else { 1 };
        let Some(wanted) = known.get((place + step) % known.len()).cloned() else {
            return false;
        };

        self.shown_screen_again(&wanted)
    }

    fn shown_mode(&self) -> ViewportMode {
        shown_viewport_mode(&self.entry.screen)
    }

    pub(crate) fn open_named_menu(&mut self, menu: &str, area: Option<i64>) -> bool {
        let bounds = self.entry.screen.bounds();
        let anchor = area
            .and_then(|area_id| self.entry.screen.every_shown_area().find(|shown| shown.id == area_id))
            .map(|shown| shown.content)
            .unwrap_or(bounds);
        let _control_id = PressedOperation::Menu { menu: menu.to_owned() }.control_id();
        let Some(mut spec) = reference_menu_popup_spec(menu, anchor, bounds, false) else {
            return false;
        };

        list_recent_files(&mut spec, &self.user_state.recent_files);

        self.popups.open(spec, &mut self.atlas).is_ok()
    }

    fn seconds(&self) -> f64 {
        self.opened_at.elapsed().as_secs_f64()
    }

    pub fn preferences_window_size_points(&self) -> (f32, f32) {
        self.user_state.valid_preferences_window_size()
    }

    pub fn note_preferences_window_size(&mut self, width_points: f32, height_points: f32) {
        if self.user_state.preferences_window_size_points == Some((width_points, height_points)) {
            return;
        }

        self.user_state.preferences_window_size_points = Some((width_points, height_points));

        let _ = write_default_user_state(&self.user_state);
    }

    pub fn operator_reach(&mut self, id: &str, under_control: &BTreeSet<String>) -> OperatorReach {
        operator_reach(&mut self.melyth, &mut self.entry, id, under_control)
    }

    pub fn shown_properties_tabs(&self) -> Vec<String> {
        self.entry
            .screen
            .every_shown_area()
            .filter_map(properties_editor_of)
            .map(|editor| editor.shown_tab().to_owned())
            .collect()
    }

    pub fn area_frames(&self) -> Vec<(i64, PointRect)> {
        self.entry.screen.every_shown_area().map(|area| (area.id, area.content)).collect()
    }

    pub fn start_control(&mut self, dir: &std::path::Path) -> std::io::Result<()> {
        start_control(&mut self.control, dir)
    }

    pub fn poll_control(&mut self) -> bool {
        let MelythEngine { engine, views, .. } = &mut self.melyth;
        let Some(engine) = hosted_engine_of(engine.as_mut()) else {
            return false;
        };

        poll_control(engine, views, &mut self.control)
    }

    pub fn hovered_family(&self) -> Option<AreaFamily> {
        let hovered = self.entry.screen.hovered_area()?;

        self.entry.screen.every_shown_area().find(|area| area.id == hovered).map(|area| area.region().family())
    }

    pub fn pointer_place(&self) -> ScreenPlace {
        self.entry.screen.pointer_place()
    }

    pub fn hovered_area_id(&self) -> Option<i64> {
        self.entry.screen.hovered_area()
    }

    pub fn focus_passes_through(&self) -> bool {
        self.entry.screen.focus_passes_through()
    }

    pub fn keymap_mode(&self) -> ViewportMode {
        self.shown_mode()
    }

    pub fn live_keymaps(&mut self, family: Option<AreaFamily>) -> HashSet<String> {
        let snapshot = self.melyth.engine.published_snapshot();
        let engine_mode = engine_mode_identifier(&snapshot, self.shown_mode());
        let tool = self.entry.screen.active_tool();
        let editor = self.hovered_screen_editor();
        let named = live_keymaps(family, editor.as_ref(), engine_mode, active_object_data(&snapshot), tool);
        let mut live = polled_keymaps(named, &self.entry.screen);
        let over_control = self.last_pointer_point.and_then(|point| self.control_at(point)).is_some();

        if over_control {
            live.insert(KeymapSpaces::USER_INTERFACE_KEYMAP.to_owned());
        } else {
            live.remove(KeymapSpaces::USER_INTERFACE_KEYMAP);
        }

        live
    }

    fn hovered_screen_editor(&self) -> Option<ScreenEditor> {
        let hovered = self.entry.screen.hovered_area()?;

        self.entry.screen.every_shown_area().find(|area| area.id == hovered).map(|area| area.editor.clone())
    }

    pub fn active_tool(&self) -> Option<String> {
        self.entry.screen.active_tool().map(str::to_owned)
    }

    pub fn viewport_tool_gizmo(&self) -> GizmoTool {
        self.entry
            .screen
            .active_tool_of(AreaFamily::Viewport)
            .and_then(ObjectModeTools::gizmo)
            .unwrap_or(GizmoTool::None)
    }

    pub fn viewport_edit_tool_gizmo(&self) -> EditToolGizmoKind {
        match self.shown_mode() {
            ViewportMode::Object => EditToolGizmoKind::Hidden,
            _ => self
                .entry
                .screen
                .active_tool_of(AreaFamily::Viewport)
                .map(EditMeshTools::gizmo)
                .unwrap_or(EditToolGizmoKind::Hidden),
        }
    }

    fn engine_mode(&self) -> ViewportMode {
        let project = self.melyth.engine.project();

        if !project.editing().is_empty() {
            ViewportMode::Edit
        } else if !project.weight_painting().is_empty() {
            ViewportMode::WeightPaint
        } else if !project.sculpting().is_empty() {
            ViewportMode::Sculpt
        } else if !project.vertex_painting().is_empty() {
            ViewportMode::VertexPaint
        } else if !project.texture_painting().is_empty() {
            ViewportMode::TexturePaint
        } else if !project.posing().is_empty() {
            ViewportMode::Pose
        } else if !project.curves_sculpting().is_empty() {
            ViewportMode::SculptCurves
        } else {
            ViewportMode::Object
        }
    }

    pub fn show_opening_mode(&mut self, workspace: &str) -> bool {
        let wanted = WorkspaceLayoutStore::default().object_mode_of(workspace);

        if self.engine_mode() == wanted {
            return false;
        }

        self.shown_in_mode(wanted)
    }

    pub fn passes_through_at(&self, point: RegionPoint) -> bool {
        self.entry.screen.passes_through_at(point)
    }

    pub fn shown_screen_again(&mut self, workspace: &str) -> bool {
        self.entry.screen.leave_hovered_area();
        self.entry.screen.forget_workspace(workspace);

        let known = self.known_workspaces.get(workspace).map(|(tree, uses_inspector)| (tree.clone(), *uses_inspector));
        let Some((tree, uses_inspector)) = known else { return false };

        self.entry.screen.adopt_workspace(workspace, tree, uses_inspector);
        self.entry.screen.show(workspace, None);
        forget_window_bar_values(&mut self.entry.screen);
        self.entry.screen.forget_painting();
        self.show_opening_mode(workspace);
        self.refreshed_areas();

        true
    }

    pub fn shown_viewport_mode(&self) -> ViewportMode {
        self.shown_mode()
    }

    pub fn advance(&mut self, elapsed_seconds: f32) -> bool {
        let views_moved = self.advanced_views();
        let jobs_advanced = self.melyth.engine.advance_jobs();

        self.auto_saved_when_due(Instant::now());

        let published = self.melyth.delivered_published_keys();

        advanced_screen(&mut self.melyth, &mut self.entry, elapsed_seconds);
        self.open_requested_popups();

        self.pumped_hosted_popups();

        let reply = self.popups.respond(&PopupEvent::FrameTick, self.seconds(), &mut self.atlas);

        self.dismissed_popup_openers(&reply);

        if !reply.closed.is_empty() && self.popups.is_empty() {
            self.repaint_every_region();
        }

        views_moved || jobs_advanced || published || reply.redraw || reply.animating || self.entry.screen.needs_paint()
    }

    pub fn wants_frames(&self) -> bool {
        self.entry.screen.wants_frames()
            || !self.popups.is_empty()
            || self.blinks_a_caret()
            || self.views_animating
            || self.melyth.engine.evaluation_pending()
            || self.melyth.engine.jobs_running()
            || any_part_preparing()
    }

    pub fn stepped_region_blends(&mut self) -> bool {
        let mut blending = self.entry.screen.step_region_blend();

        if let Some(panel) = self.panel.as_mut() {
            blending |= panel.screen.step_region_blend();
        }

        blending
    }

    fn blinks_a_caret(&self) -> bool {
        self.entry.screen.text_editing_area().is_some()
    }

    pub fn blinked_caret(&mut self, seconds: f32) -> bool {
        if !note_caret_phase(seconds) {
            return false;
        }
        if !self.blinks_a_caret() && self.popups.is_empty() {
            return false;
        }

        self.repaint_text_editing_region();

        if !self.popups.is_empty() {
            self.popups.forget_painting();
        }

        true
    }

    pub fn forget_painting(&mut self) {
        self.entry.screen.forget_painting();
    }

    pub fn needs_paint(&self) -> bool {
        self.entry.screen.needs_paint()
    }

    pub fn shown_workspace(&self) -> Option<String> {
        self.entry.screen.shown_workspace().map(str::to_owned)
    }

    pub fn engine_revision(&self) -> u64 {
        self.melyth.shown_changes.latest()
    }

    pub fn evaluation_arrived(&mut self) -> bool {
        self.melyth.engine.applied_finished_evaluation()
    }

    pub fn viewports_reading_changes_since(&self, revision: u64) -> Vec<i64> {
        let changed = self.melyth.shown_changes.keys_since(revision);
        let views = &self.melyth.views;

        self.entry
            .screen
            .every_shown_area()
            .filter_map(|area| Some((area.id, views.get(&area.bound_view?)?)))
            .filter(|(_, view)| changed.as_ref().is_none_or(|keys| keys.iter().any(|key| view.reads_key(key.key))))
            .map(|(area_id, _)| area_id)
            .collect()
    }

    pub fn paint_tally(&self) -> PaintTally {
        self.entry.screen.paint_tally()
    }

    pub fn forget_paint_tally(&mut self) {
        self.entry.screen.forget_paint_tally();
    }

    pub fn next_app_request(&mut self) -> Option<(i64, serde_json::Value)> {
        control_pump::next_app_request(&mut self.control).map(|(ticket, action)| (ticket as i64, action))
    }

    pub fn answer_app_request(&mut self, ticket: i64, answer: Result<serde_json::Value, RpcError>) {
        let Some(engine) = hosted_engine_of(self.melyth.engine.as_mut()) else {
            return;
        };

        control_pump::answer_app_request(engine, &mut self.control, ticket as u64, answer);
    }

    pub fn area_families(&self) -> std::collections::BTreeMap<i64, &'static str> {
        self.entry.screen.every_shown_area().map(|area| (area.id, area.region().family().name())).collect()
    }

    pub fn shown_area_frames(&self) -> Vec<ShownArea> {
        self.entry
            .screen
            .every_shown_area()
            .map(|area| ShownArea {
                id: area.id,
                family: area.region().family().name(),
                outer: area.outer,
                frame: area.frame,
                content: area.content,
            })
            .collect()
    }

    pub fn screen_bounds(&self) -> PointRect {
        self.entry.screen.bounds()
    }

    pub fn hovered_area(&self) -> Option<i64> {
        self.entry.screen.hovered_area()
    }

    pub fn active_part_name(&self) -> Option<String> {
        let project = self.melyth.engine.project();
        let active = project.active_part()?;

        project.parts().by_id(active).map(|part| part.name.to_string())
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }
}

fn panel_operator_editor(operation: &PressedOperation) -> Option<ScreenEditor> {
    (operation.operator() == Some(OperatorId::SCREEN_USERPREF_SHOW)).then_some(ScreenEditor::Preferences)
}

pub fn parse_bound_operation(text: &str) -> Option<PressedOperation> {
    PressedOperation::parsed(text)
}
