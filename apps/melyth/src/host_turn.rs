use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_render::renderer_core_viewport_new::gpu::GpuContext;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSEventType};

use crate::host_accessibility::{HostAccessibility, assistive_reader_runs, pressed_points};
use crate::host_app_requests::{answered_app_request, pressed_at};
use crate::host_child_windows::HostChildWindows;
use crate::host_chrome::chrome_of;
use crate::host_error::HostError;
use crate::host_events::{ScrollDirection, modifiers_of, scrolled};
use crate::host_facts::facts_of;
use crate::host_interaction_timings::{HostInteractionTimings, interaction_kind_of};
use crate::host_menu_choices::picked_operators;
use crate::host_panel_window::HostPanelWindow;
use crate::host_quit_requests::{ask_before_quitting, quit_was_asked};
use crate::host_region_events::{key_of, region_events_at};
use crate::host_viewport::{modifier_flags_of, viewport_reach};
use crate::host_viewport_layers::ViewportLayers;
use crate::host_window::HostWindow;
use crate::interface_session::{InterfaceSession, parse_bound_operation};
use crate::layer_transaction::HeldLayerTransaction;
use melyth_actions::operator_names::help_links::help_destination;
use melyth_interface::hit_path::region_event::CursorShape;
use melyth_interface::screen::spoken_scene::SceneSpeaker;

const PANEL_TITLE: &str = "Preferences";

pub struct HostTurn {
    pub window: HostWindow,
    pub session: InterfaceSession,
    layers: ViewportLayers,
    context: &'static GpuContext,
    pixels_per_point: f32,
    traces: bool,
    held: ModifierFlags,
    held_keys: std::collections::BTreeMap<u16, String>,
    shown_workspace: Option<String>,
    shown_cursor: (CursorShape, bool),
    painted: u64,
    timings: HostInteractionTimings,
    was_on_screen: bool,
    touched_viewports: std::collections::BTreeSet<i64>,
    dragged_viewport: Option<i64>,
    engine_revision: u64,
    opened_at: std::time::Instant,
    turned_at: std::time::Instant,
    panel: Option<HostPanelWindow>,
    child_windows: HostChildWindows,
    accessibility: HostAccessibility,
    speaker: SceneSpeaker,
}

impl HostTurn {
    pub fn started(
        window: HostWindow,
        mut session: InterfaceSession,
        layers: ViewportLayers,
        context: &'static GpuContext,
        pixels_per_point: f32,
        traces: bool,
    ) -> Self {
        let shown_workspace = session.shown_workspace();
        let operating_system =
            format!("macOS {}", objc2_foundation::NSProcessInfo::processInfo().operatingSystemVersionString());

        session.melyth().engine.note_host_system(operating_system, context.adapter.get_info().name);

        Self {
            window,
            session,
            layers,
            context,
            pixels_per_point,
            traces,
            held: ModifierFlags::NONE,
            held_keys: std::collections::BTreeMap::new(),
            shown_workspace,
            shown_cursor: (CursorShape::Arrow, false),
            painted: 0,
            timings: HostInteractionTimings::default(),
            was_on_screen: false,
            touched_viewports: std::collections::BTreeSet::new(),
            dragged_viewport: None,
            engine_revision: 0,
            opened_at: std::time::Instant::now(),
            turned_at: std::time::Instant::now(),
            panel: None,
            child_windows: HostChildWindows::default(),
            accessibility: HostAccessibility::default(),
            speaker: SceneSpeaker::default(),
        }
    }

    pub fn timings(&mut self) -> &mut HostInteractionTimings {
        &mut self.timings
    }

    pub fn painted_frames(&self) -> u64 {
        self.painted
    }

    pub fn waits_for_a_frame(&self) -> bool {
        self.session.wants_frames() || self.child_windows.wants_frames()
    }

    pub fn needs_paint(&self) -> bool {
        self.session.needs_paint() || self.session.popups_need_paint()
    }

    pub fn closed_by_hand(&self) -> bool {
        self.session.quits() || self.was_on_screen && self.window.closed_by_hand()
    }

    fn resized(&mut self) -> bool {
        let Some((width_points, height_points)) = self.window.resized_to_its_view() else {
            return false;
        };

        self.session.resize_surface(width_points, height_points, self.pixels_per_point);
        self.session.respond(&RegionEvent::Resized {
            width_points,
            height_points,
            pixels_per_point: self.pixels_per_point,
        });
        self.session.refreshed_areas();
        self.session.composed_items();

        let moved = self.layers.synced(&self.window, &mut self.session, self.context);

        self.touched_viewports.extend(moved);

        true
    }

    fn scrolled_the_view(&mut self, event: &NSEvent, main: MainThreadMarker) -> bool {
        if event.r#type() != NSEventType::ScrollWheel {
            return false;
        }

        let Some(point) = self.window.point_in_view(event.locationInWindow(), event.window(main).is_some()) else {
            return false;
        };

        let flags = event.modifierFlags().bits();

        let direction = ScrollDirection {
            precise: event.hasPreciseScrollingDeltas(),
            inverted: event.isDirectionInvertedFromDevice(),
        };

        let region = scrolled(point, event.scrollingDeltaX() as f32, event.scrollingDeltaY() as f32, flags, &direction);
        let taken = self.session.respond(&region);

        let Some(area_id) = self.session.navigated_by_scroll(
            point,
            modifiers_of(flags),
            (event.scrollingDeltaX() as f32, event.scrollingDeltaY() as f32),
            &direction,
        ) else {
            if !taken && !direction.precise {
                self.session.ran_wheel_binding(&region);
            }

            return true;
        };

        self.touched_viewports.insert(area_id);

        true
    }

    fn smart_zoomed(&mut self, event: &NSEvent, main: MainThreadMarker) -> bool {
        if event.r#type() != NSEventType::SmartMagnify {
            return false;
        }

        let Some(point) = self.window.point_in_view(event.locationInWindow(), event.window(main).is_some()) else {
            return true;
        };

        self.session.ran_smart_zoom_binding(point, modifiers_of(event.modifierFlags().bits()));

        true
    }

    fn twisted_the_objects(&mut self, event: &NSEvent, main: MainThreadMarker) -> bool {
        if event.r#type() != NSEventType::Rotate {
            return false;
        }

        let Some(point) = self.window.point_in_view(event.locationInWindow(), event.window(main).is_some()) else {
            return true;
        };

        if let Some(area_id) = self.session.turned_objects_by_twist(point, event.rotation()) {
            self.touched_viewports.insert(area_id);
        }

        true
    }

    fn noted_reach(&mut self, region: &RegionEvent) {
        let Some((tagged, dragged)) = viewport_reach(region, &self.session.viewport_areas(), self.dragged_viewport)
        else {
            return;
        };

        self.dragged_viewport = dragged;
        self.touched_viewports.extend(tagged);
    }

    pub fn took(&mut self, event: &NSEvent, main: MainThreadMarker, regions: Vec<RegionEvent>) {
        if self.released_held_key(event) {
            return;
        }
        if self.panel_took(event, main) || self.child_windows.took(&mut self.session, event, main) {
            return;
        }

        if self.scrolled_the_view(event, main)
            || self.smart_zoomed(event, main)
            || self.twisted_the_objects(event, main)
        {
            return;
        }

        self.held = modifier_flags_of(modifiers_of(event.modifierFlags().bits()));

        let mut key_consumed = false;

        for region in regions {
            if matches!(region, RegionEvent::TextTyped { .. }) && key_consumed {
                continue;
            }

            if self.traces
                && let RegionEvent::PointerPressed { point, .. } = &region
            {
                println!("press at {point:?} over {:?}", self.session.control_at(*point));
            }

            self.noted_reach(&region);

            if self.session.navigated(&region) {
                continue;
            }

            let kind = interaction_kind_of(&region, self.session.control_at_point(&region).as_deref());

            if let Some(kind) = kind {
                self.timings.began(kind, self.session.paint_tally());
            }

            let worked = std::time::Instant::now();
            let took = self.session.respond(&region);

            if matches!(region, RegionEvent::KeyPressed { .. }) && took {
                key_consumed = true;
            }

            self.timings.worked(worked.elapsed());
        }
    }

    fn released_held_key(&mut self, event: &NSEvent) -> bool {
        match event.r#type() {
            NSEventType::KeyDown => {
                if let Some(key) = key_of(event) {
                    self.held_keys.insert(event.keyCode(), key);
                }

                false
            }
            NSEventType::KeyUp => {
                if let Some(key) = self.held_keys.remove(&event.keyCode()) {
                    self.session.released_key(&key);
                }

                true
            }
            _ => false,
        }
    }

    fn panel_took(&mut self, event: &NSEvent, main: MainThreadMarker) -> bool {
        let Some(panel) = self.panel.as_ref() else { return false };
        if !panel.holds(event, main) {
            return false;
        }
        let Some(point) = panel.point_of(event, main) else { return true };

        for region in region_events_at(event, Some(point)) {
            self.session.panel_responds(&region);
        }

        true
    }

    fn opened_asked_panel(&mut self) -> Result<bool, HostError> {
        self.session.asked_wanted_file_select();

        let Some(editor) = self.session.take_panel_request() else { return Ok(false) };

        if self.panel.is_some() {
            return Ok(false);
        }

        let title = self.session.wanted_file_select_title().unwrap_or_else(|| PANEL_TITLE.to_owned());
        let (panel_width, panel_height) = self.session.preferences_window_size_points();
        let panel = HostPanelWindow::opened(
            &title,
            space_colours(SpaceKind::Preferences).header,
            panel_width,
            panel_height,
            self.pixels_per_point,
        )?;
        let (width_points, height_points) = panel.size_points();
        let surface = panel.surface()?;

        self.session.open_panel(surface, width_points, height_points, self.pixels_per_point, editor);
        self.panel = Some(panel);
        self.session.began_wanted_file_select();

        Ok(true)
    }

    fn ran_the_panel(&mut self) -> Result<bool, HostError> {
        let mut acted = self.opened_asked_panel()?;
        let Some(panel) = self.panel.as_mut() else { return Ok(acted) };

        if panel.closed_by_hand() {
            let (width_points, height_points) = panel.size_points();

            self.panel = None;
            self.session.close_panel();
            self.session.note_preferences_window_size(width_points, height_points);

            return Ok(true);
        }

        if self.session.finished_file_select() {
            panel.closed();
            self.panel = None;
            self.session.close_panel();

            return Ok(true);
        }

        if let Some((width_points, height_points)) = panel.resized() {
            self.session.panel_resized(width_points, height_points, self.pixels_per_point);
            self.session.note_preferences_window_size(width_points, height_points);
            acted = true;
        }

        self.session.panel_refreshed();

        if self.session.panel_needs_paint() {
            self.session.panel_painted()?;
            acted = true;
        }

        Ok(acted)
    }

    fn shown_workspace_changed(&mut self) -> bool {
        if self.session.shown_workspace() == self.shown_workspace {
            return false;
        }

        self.shown_workspace = self.session.shown_workspace();

        let Some(id) = self.shown_workspace.clone() else { return true };

        self.session.set_chrome(chrome_of(&WorkspaceLayoutStore::default(), &id, false));
        self.session.show_opening_mode(&id);
        self.session.refreshed_areas();

        true
    }

    fn drained_app_requests(&mut self) -> usize {
        let mut answered = 0;

        while let Some((ticket, action)) = self.session.next_app_request() {
            let answer = answered_app_request(&mut self.session, &mut self.timings, &action, self.window.number());

            if forgets_the_measurement(&action) {
                self.layers.forget_changes();
                self.timings.noted_layers(self.layers.changes());
            }

            self.session.answer_app_request(ticket, answer);

            if !only_measures(&action) {
                answered += 1;
            }
        }

        answered
    }

    pub fn keep_session_on_quit(&mut self) -> bool {
        self.session.keep_session_on_quit()
    }

    pub fn ran(&mut self) -> Result<(), HostError> {
        let _held = HeldLayerTransaction::begun();
        let resized = self.resized();

        self.shown_workspace_changed();

        if self.session.took_full_screen_toggle() {
            self.window.toggle_full_screen();
        }

        if quit_was_asked() {
            self.session.asked_to_quit();
        }

        for id in picked_operators() {
            let ran = match help_destination(&id) {
                Some((page, url)) => self.session.open_help_page(page, url),
                None => parse_bound_operation(&id).is_some_and(|operation| self.session.run_operator(&operation)),
            };

            if self.traces {
                println!("the menu bar ran {id}: {ran}");
            }
        }

        for point in pressed_points() {
            pressed_at(&mut self.session, point);
        }

        self.session.stepped_region_blends();
        self.session.blinked_caret(self.opened_at.elapsed().as_secs_f32());
        self.ran_the_panel()?;
        self.child_windows.ran(&mut self.session, self.pixels_per_point)?;
        self.session.poll_control();
        self.drained_app_requests();
        ask_before_quitting(self.session.asks_before_closing());

        let mut facts = facts_of(
            self.session.interface_style().workspaces(),
            (self.session.hovered_family(), self.session.pointer_place()),
            self.session.shown_viewport_mode(),
            self.session.active_tool().as_deref(),
            self.held,
        );

        facts.modal_hints = self.session.modal_status_hints();
        facts.area_maximized = self.session.area_maximized();
        facts.status_bar_hidden = self.session.status_bar_hidden();
        self.session.set_facts(facts);
        self.session.advance(self.turned_at.elapsed().as_secs_f32());
        self.session.evaluation_arrived();
        self.turned_at = std::time::Instant::now();

        if self.shown_workspace_changed() {
            let mut updated_facts = facts_of(
                self.session.interface_style().workspaces(),
                (self.session.hovered_family(), self.session.pointer_place()),
                self.session.shown_viewport_mode(),
                self.session.active_tool().as_deref(),
                self.held,
            );

            updated_facts.modal_hints = self.session.modal_status_hints();
            updated_facts.area_maximized = self.session.area_maximized();
            updated_facts.status_bar_hidden = self.session.status_bar_hidden();
            self.session.set_facts(updated_facts);
        }

        if self.session.is_navigating() || !self.touched_viewports.is_empty() {
            self.session.note_views_moved();
        }

        self.session.refreshed_reached_areas();

        let moved = self.layers.synced(&self.window, &mut self.session, self.context);
        let reshaped = resized || !moved.is_empty();
        let reading = self.session.viewports_reading_changes_since(self.engine_revision);

        self.touched_viewports.extend(moved);
        self.touched_viewports.extend(reading);
        self.touched_viewports.extend(self.session.take_released_viewports());
        self.engine_revision = self.session.engine_revision();

        for area_id in std::mem::take(&mut self.touched_viewports) {
            self.session.tag_view_redraw(area_id);
        }

        let wanted_cursor = (self.session.cursor(), self.session.hides_cursor());

        if wanted_cursor != self.shown_cursor {
            self.shown_cursor = wanted_cursor;
            self.window.shows_cursor(wanted_cursor.0, wanted_cursor.1);
        }

        let on_screen = self.window.on_screen();

        if on_screen && !self.was_on_screen {
            self.session.show_again();
        }

        self.was_on_screen = on_screen;
        self.window.set_presents_with_transaction(reshaped);
        self.layers.set_presents_with_transaction(reshaped);

        let engine_at = std::time::Instant::now();
        let (asked, rendered) = self.session.rendered_viewports();
        let engine = engine_at.elapsed();

        self.timings.noted_turn(asked, rendered, self.session.viewport_redraw_tags());

        if self.traces && rendered > 0 {
            println!("rendered {rendered} viewports");
        }

        let paint_at = std::time::Instant::now();
        let owed = on_screen && self.session.owes_presentation();
        let shown = (self.needs_paint() || owed) && self.session.painted()?;

        if shown {
            self.painted += 1;
            self.timings.finished(engine, paint_at.elapsed(), self.session.paint_tally());
        }

        self.timings.noted_layers(self.layers.changes());
        self.spoke(shown);

        Ok(())
    }

    fn spoke(&mut self, painted: bool) {
        if !assistive_reader_runs() {
            return;
        }

        let scene = self.session.spoken_scene();

        if painted || self.accessibility.is_empty() {
            let controls = self.session.accessible_controls(&scene.scene);

            self.accessibility.shows(&self.window, controls);
        }

        if let Some(said) = self.speaker.said(scene, self.opened_at.elapsed().as_secs_f64()) {
            self.accessibility.announces(&self.window, &said);
        }
    }
}

fn only_measures(action: &serde_json::Value) -> bool {
    action.get("action").and_then(serde_json::Value::as_str) == Some("interaction_timings")
}

fn forgets_the_measurement(action: &serde_json::Value) -> bool {
    let named = action.get("action").and_then(serde_json::Value::as_str).unwrap_or_default();
    let reset = action.get("reset").and_then(serde_json::Value::as_bool).unwrap_or(false);

    named == "interaction_timings" && reset
}
