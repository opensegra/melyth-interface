use crate::ffi_host::melyth_engine::MelythEngine;
use crate::part_hosts::part_host::{AreaRefresh, RefreshEnd, WindowBarRefresh, WindowBarShown};
use crate::part_hosts::part_host_factory::part_host_of;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::popup::asset_shelf_spec::AssetShelfSpec;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_content;
use melyth_interface::popup::melyth_brush_shelf::brush_shelf_spec;
use melyth_interface::screen::editor_part::EditorPart;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, ScreenHosts};
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::view_state::screen_view_inputs::ScreenViewInputs;
use melyth_interface::view_state::window_facts::WindowFacts;
use melyth_interface::viewport_chrome::chrome_readings::{chrome_mode_of, chrome_object_kind_of};
use melyth_interface::viewport_chrome::default_tool::DefaultToolContext;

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

    let revision = melyth.shown_changes.latest();
    let reached = match melyth.shown_changes.keys_since(entry.areas_read_through) {
        Some(changed) => entry.screen.areas_reading(&changed),
        None => entry.screen.every_shown_area_id(),
    };
    let active_tools = entry.screen.active_tools_of_shown_editors();
    let shown_workspace = entry.screen.shown_workspace().map(str::to_owned).unwrap_or_default();
    let compact_sidebar_points = entry.screen.chrome().compact_sidebar_points;
    let ScreenEntry { screen, facts, hosts, .. } = entry;

    claim_last_operation(melyth, screen, hosts, &shown_workspace);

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

    if view_stale {
        entry.screen.set_asset_shelf(docked_brush_shelf(melyth, &mut entry.hosts));
    }
    if view_stale || entry.screen.has_settling_dock() {
        entry.screen.sync_docks();
    }

    entry.hosts.view_stamp.note_read(ScreenViewInputs { snapshot: melyth.engine.snapshot_revision(), ..view_inputs });
}

fn docked_brush_shelf(melyth: &mut MelythEngine, hosts: &mut ScreenHosts) -> Option<AssetShelfSpec> {
    let snapshot = melyth.engine.published_snapshot();
    let content = brush_shelf_content(&*snapshot)?;
    let view = hosts.shelf_view(&content.id, content.default_preview_size as f32).clone();

    Some(brush_shelf_spec(&*snapshot, &content, &view))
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
