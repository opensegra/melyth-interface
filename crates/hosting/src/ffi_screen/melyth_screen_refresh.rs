use crate::ffi_host::melyth_engine::MelythEngine;
use crate::part_hosts::part_host::{AreaRefresh, RefreshEnd, WindowBarRefresh, WindowBarShown};
use crate::part_hosts::part_host_factory::part_host_of;
use melyth_action_values::preference_values::playback_editors::PlayInEditor;
use melyth_action_values::rigging::anim_data_scene_timing::SceneTiming;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::popup::asset_shelf_spec::AssetShelfSpec;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_content;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_spec;
use melyth_interface::popup::shelf_tool_filter::ShelfToolFilter;
use melyth_interface::region::playback_screen_rows::{follows_current_frame, plays_in};
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::editor_part::EditorPart;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::playback_areas::plays_along;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::timeline::playback_clock::PlaybackOrigin;
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, ScreenHosts};
use melyth_interface::view_state::playback_hold::PlaybackHold;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::view_state::screen_view_inputs::ScreenViewInputs;
use melyth_interface::view_state::window_facts::WindowFacts;
use melyth_interface::viewport_chrome::chrome_readings::{chrome_mode_of, chrome_object_kind_of};
use melyth_interface::viewport_chrome::default_tool::DefaultToolContext;
use melyth_interface::viewport_chrome::melyth_tool_tables::tool_groups_of;
use std::collections::BTreeSet;

fn claim_last_operation(melyth: &mut MelythEngine, screen: &InterfaceScreen, hosts: &mut ScreenHosts, workspace: &str) {
    let snapshot = melyth.engine.published_snapshot();
    let Some(marker) = snapshot.shown_operation().map(|shown| shown.marker) else {
        hosts.last_operation_owner = None;
        return;
    };
    if hosts.last_operation_owner.as_ref().is_some_and(|(owned, _)| *owned == marker) {
        return;
    }

    let is_viewport = |area: &&ScreenArea| area.part() == EditorPart::Viewport;
    let viewports: Vec<&ScreenArea> = screen.shown_areas().iter().filter(is_viewport).collect();
    let owner = screen
        .hovered_area()
        .filter(|hovered| screen.shown_area(*hovered).is_some_and(|area| is_viewport(&area)))
        .or_else(|| viewports.first().map(|area| area.id));

    hosts.last_operation_owner = owner.map(|area| (marker, (workspace.to_owned(), area)));
}

fn still_areas(melyth: &MelythEngine, screen: &InterfaceScreen, workspace: &str) -> BTreeSet<i64> {
    let snapshot = melyth.engine.published_snapshot();
    let defaults = &snapshot.animation_area().defaults;
    let origin = melyth.playback.origin();
    let began_in = origin.map(|origin| origin.part);
    let began_here = |area_id: i64| {
        origin.is_some_and(|origin| origin.area.0 == workspace && origin.area.1 == area_id)
            && plays_in(defaults, PlayInEditor::ActiveEditor)
    };

    screen
        .every_shown_area()
        .filter(|area| area.has_read && !screen.is_area_asked(area.id) && !began_here(area.id))
        .filter(|area| !plays_along(area.part(), began_in, &|editor| plays_in(defaults, editor)))
        .map(|area| area.id)
        .collect()
}

fn hold_areas_that_do_not_play(melyth: &mut MelythEngine, entry: &mut ScreenEntry, workspace: &str) -> BTreeSet<i64> {
    let hovered = entry.screen.hovered_area().and_then(|area_id| entry.screen.shown_area(area_id));

    if let Some(area) = hovered.filter(|area| !area.region().family().belongs_to_window()) {
        let origin = PlaybackOrigin { part: area.part(), area: (workspace.to_owned(), area.id) };

        melyth.playback.note_origin(origin);
    }

    let playing = melyth.playback.is_running();
    let evaluating = melyth.engine.evaluation_pending();
    let holds = entry.hosts.playback_hold.holds_areas(playing, melyth.edits_noted, evaluating);
    let still = if holds { still_areas(melyth, &entry.screen, workspace) } else { BTreeSet::new() };

    entry.hosts.playback_hold.keep_still(still)
}

fn follow_current_frame(melyth: &MelythEngine, screen: &mut InterfaceScreen, hold: &mut PlaybackHold) {
    let snapshot = melyth.engine.published_snapshot();
    let Some(frame) = snapshot.scene_timing().map(SceneTiming::frame) else { return };
    let Some(moved) = hold.moved_frame(frame) else { return };

    if !follows_current_frame(&snapshot.animation_area().defaults) {
        return;
    }

    let centres = !melyth.playback.is_running() && moved.abs() > 1.0;

    screen.follow_frame(frame, centres, &|area_id| !hold.is_still(area_id));
}

pub fn refresh_reached_areas(melyth: &mut MelythEngine, entry: &mut ScreenEntry) {
    melyth.delivered_published_keys();

    let project_epoch = melyth.engine.project_epoch();

    entry.screen.forget_tools_of_an_earlier_project(project_epoch);

    let view_inputs = ScreenViewInputs {
        snapshot: melyth.engine.snapshot_revision(),
        project_epoch,
        shelf_view: entry.hosts.shelf_view_revision,
    };
    let view_stale = entry.hosts.view_stamp.is_stale(&view_inputs);

    if view_stale {
        let snapshot = melyth.engine.published_snapshot();
        let context =
            DefaultToolContext { mode: chrome_mode_of(&*snapshot), object_kind: chrome_object_kind_of(&*snapshot) };

        entry.screen.set_tool_context(context);
    }

    let filters_brushes = melyth.engine.session().viewport_preferences().use_filter_brushes_by_tool;
    let shelf_tool = entry.screen.active_tool_of(AreaFamily::Viewport).filter(|_| filters_brushes).map(str::to_owned);
    let shelf_stale = entry.hosts.adopt_shelf_tool(shelf_tool) || view_stale;

    let revision = melyth.shown_changes.latest();
    let shown_workspace = entry.screen.shown_workspace().map(str::to_owned).unwrap_or_default();
    let freed = hold_areas_that_do_not_play(melyth, entry, &shown_workspace);
    let mut reached = match melyth.shown_changes.keys_since(entry.areas_read_through) {
        Some(changed) => entry.screen.areas_reading(&changed),
        None => entry.screen.every_shown_area_id(),
    };
    let active_tools = entry.screen.active_tools_of_shown_editors();
    let compact_sidebar_points = entry.screen.chrome().compact_sidebar_points;
    let ScreenEntry { screen, facts, hosts, .. } = entry;

    reached.extend(freed);
    reached.retain(|area_id| !hosts.playback_hold.is_still(*area_id));
    claim_last_operation(melyth, screen, hosts, &shown_workspace);
    follow_current_frame(melyth, screen, &mut hosts.playback_hold);

    for area_id in reached {
        let Some(area) = screen.shown_area_mut(area_id) else { continue };

        if area.region().family().belongs_to_window() {
            let shown = WindowBarShown { workspace: &shown_workspace, compact_sidebar_points };

            refresh_window_bar_values(melyth, area, revision, facts, &shown);
        } else {
            let key = (shown_workspace.clone(), area.id);
            let active_tool = active_tools.get(&area.region().family()).map(String::as_str);

            refresh_area_values(melyth, area, revision, active_tool, hosts, &key);
        }

        screen.note_area_read(area_id);
    }

    entry.areas_read_through = revision;
    entry.hosts.unpinned_image = None;

    if shelf_stale {
        entry.screen.set_asset_shelf(docked_brush_shelf(melyth, &mut entry.hosts));
    }
    if shelf_stale || entry.screen.has_settling_dock() {
        entry.screen.sync_docks();
    }

    entry.hosts.view_stamp.note_read(ScreenViewInputs { snapshot: melyth.engine.snapshot_revision(), ..view_inputs });
}

fn docked_brush_shelf(melyth: &mut MelythEngine, hosts: &mut ScreenHosts) -> Option<AssetShelfSpec> {
    let snapshot = melyth.engine.published_snapshot();
    let content = brush_shelf_content(&*snapshot)?;
    let view = hosts.shelf_view(&content.id, content.default_preview_size as f32).clone();

    let mut spec = brush_shelf_spec(&*snapshot, &content, &view);

    if let Some(tool) = hosts.shelf_tool.clone() {
        let mode = chrome_mode_of(&*snapshot);
        let groups = tool_groups_of(mode, chrome_object_kind_of(&*snapshot), snapshot.tool_mode_facts());
        let filter = ShelfToolFilter { tool, groups };

        spec.entries.retain(|entry| filter.offers(&content.id, &entry.name));
    }

    Some(spec)
}

fn refresh_window_bar_values(
    melyth: &mut MelythEngine,
    area: &mut ScreenArea,
    revision: u64,
    facts: &WindowFacts,
    shown: &WindowBarShown<'_>,
) {
    if !area.is_reached_by(&melyth.shown_changes, area.read_revision) {
        return;
    }

    let mut bar = WindowBarRefresh { melyth, facts, shown };

    part_host_of(area.part()).refresh_window_bar(area, &mut bar);

    area.read_revision = Some(revision);
}

pub fn refresh_area_values(
    melyth: &mut MelythEngine,
    area: &mut ScreenArea,
    revision: u64,
    active_tool: Option<&str>,
    hosts: &mut ScreenHosts,
    key: &AreaKey,
) {
    let stale = area.is_reached_by(&melyth.shown_changes, area.read_revision);
    let first_read = !area.has_read;

    area.has_read = true;

    let mut refresh = AreaRefresh { melyth, hosts, key, revision, active_tool, stale, first_read };

    if let RefreshEnd::ReadRevision = part_host_of(area.part()).refresh_values(area, &mut refresh) {
        area.read_revision = Some(revision);
    }
}
