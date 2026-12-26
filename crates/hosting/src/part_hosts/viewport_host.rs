use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_guides_glue::applied_finished_view_turn;
use melyth_actions::render_gpu_core::OrbitCamera;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::view_overlays::ViewOverlays;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::preferences_editor::preferences_values::preference_value;
use melyth_interface::region::gltf_variant_rows::GLTF_VARIANTS_PREFERENCE;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface_draw::draw_list::PictureId;
use melyth_screen_values::workspace::Workspace;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_viewport_chrome::chrome_snapshot_inputs::chrome_inputs_digest;
use crate::ffi_viewport_chrome::l16_tool_commands::{
    adopt_l16_view, applied_l16_tool_command, is_l16_tool_command, refreshed_l16_view,
};
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::{
    applied_pressed_in_chrome, built_viewport_chrome, chrome_view_read, refresh_viewport_chrome_overlays,
    region_chrome_pictures, viewport_chrome_snapshot,
};
use crate::part_hosts::part_host::{AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PictureRun, RefreshEnd};
use melyth_engine_session::picture_source::PictureSource;
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, ScreenHosts};

pub struct ViewportPartHost;

pub fn viewport_chrome_of(area: &ScreenArea) -> Option<&ViewportChromeRegion> {
    area.typed_region::<ViewportChromeRegion>()
}

pub fn viewport_chrome_of_mut(area: &mut ScreenArea) -> Option<&mut ViewportChromeRegion> {
    area.typed_region_mut::<ViewportChromeRegion>()
}

fn shows_gltf_variants(melyth: &mut MelythEngine, hosts: &ScreenHosts) -> bool {
    let is_wanted = hosts
        .preferences_values
        .as_ref()
        .is_some_and(|held| preference_value(GLTF_VARIANTS_PREFERENCE, &held.values) == ShownValue::Flag(true));

    is_wanted
        || melyth
            .engine
            .published_snapshot()
            .scene_facts()
            .is_some_and(|scene| !scene.gltf_variants.variants.names.is_empty())
}

impl PartHost for ViewportPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let bound_view = area.bound_view;
        let shows_operation_panel = area.shows_operation_panel();
        let Some(region) = viewport_chrome_of_mut(area) else { return RefreshEnd::ReadRevision };

        let melyth = &mut *refresh.melyth;

        region.show_gltf_variants(shows_gltf_variants(melyth, refresh.hosts));

        if let Some(view) = bound_view {
            let state = refresh.hosts.l16_tools.entry(refresh.key.clone()).or_default();

            applied_finished_view_turn(melyth, &mut state.pending_view_turn, view);
        }

        let l16_view = refreshed_l16_view(melyth, &mut *refresh.hosts, refresh.key, (bound_view, refresh.stale));
        let configured = bound_view.is_some_and(|view| apply_workspace_view_defaults(melyth, view, refresh.key));

        if let Some(view) = bound_view {
            note_drawn_camera(melyth, refresh.hosts, view);
        }

        if !refresh.stale && !configured {
            if let Some(view) = bound_view {
                refresh_viewport_chrome_overlays(melyth, view, region);
            }

            adopt_l16_view(region, &l16_view);

            return RefreshEnd::ReadRevision;
        }

        let key = refresh.key;
        let hosts = &mut *refresh.hosts;
        let owns_last_operation =
            hosts.last_operation_owner.as_ref().map(|(_, owner)| owner) == Some(key) && shows_operation_panel;
        let digest =
            bound_view.and_then(|view| chrome_inputs_digest(melyth, view, refresh.active_tool, owns_last_operation));

        if let Some(digest) = digest
            && hosts.chrome_digests.get(key) == Some(&digest)
            && !refresh.first_read
        {
            if let Some(view) = bound_view {
                refresh_viewport_chrome_overlays(melyth, view, region);
            }

            adopt_l16_view(region, &l16_view);

            return RefreshEnd::LeftUnread;
        }

        let active_tool_name = refresh.active_tool.map(str::to_owned);
        let read =
            bound_view.and_then(|view| chrome_view_read(melyth, view, active_tool_name.clone(), owns_last_operation));
        let published = melyth.engine.published_snapshot();

        area.read_snapshot_on_part(SnapshotRead::new("viewport_chrome", published, move |engine, region| {
            let Some(region) = typed_part_mut::<ViewportChromeRegion>(region) else { return };

            let mut snapshot = match &read {
                Some(read) => built_viewport_chrome(engine, read),
                None => {
                    let mut snapshot = viewport_chrome_snapshot(engine);

                    snapshot.active_tool = active_tool_name.clone();
                    if !owns_last_operation {
                        snapshot.panels.last_operation = None;
                    }

                    snapshot
                }
            };

            snapshot.panels.l16_tools = l16_view.clone();
            region.adopt(snapshot);
        }));

        match digest {
            Some(digest) => hosts.chrome_digests.insert(key.clone(), digest),
            None => hosts.chrome_digests.remove(key),
        };

        RefreshEnd::ReadRevision
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        if let PressedOperation::Chrome(command) = press.operation
            && is_l16_tool_command(command)
        {
            let state = run.hosts.l16_tools.entry(run.key.clone()).or_default();
            let applied = applied_l16_tool_command(run.melyth, state, command);

            area.read_revision = None;
            run.outcome.engine_changed |= applied;

            return Vec::new();
        }

        let applied = applied_pressed_in_chrome(run.melyth, press.bound_view, press.operation);

        area.read_revision = None;
        run.outcome.adopt_applied(applied, press.operation, press.area_id);

        Vec::new()
    }

    fn want_pictures(&self, area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        let Some(region) = viewport_chrome_of(area) else { return };

        pictures.wanted.extend(region_chrome_pictures(region).into_iter().map(|light| {
            (
                PictureId(light.picture),
                PictureSource::StudioLight { kind: light.kind, name: light.name, flipped: light.flipped },
            )
        }));
    }
}

fn note_drawn_camera(melyth: &MelythEngine, hosts: &mut ScreenHosts, view: u32) {
    let Some(shown) = melyth.views.get(&view) else { return };

    hosts.drawn_view_cameras.insert(view, shown.camera);
}

fn configure_workspace_view_state(
    overlays: &mut ViewOverlays,
    camera: &mut OrbitCamera,
    shows_statistics: &mut bool,
    key: &AreaKey,
) -> bool {
    let viewport_key = format!("{}#{}", key.0, key.1);
    let mut changed = false;

    if Workspace::VIEWPORTS_WITH_STATISTICS.contains(&viewport_key.as_str()) {
        *shows_statistics = true;
        changed = true;
    }

    if Workspace::VIEWPORTS_WITHOUT_GRID_OR_EXTRAS.contains(&viewport_key.as_str()) {
        overlays.floor = false;
        overlays.axis_x = false;
        overlays.axis_y = false;
        overlays.extras = false;
        overlays.origins = false;
        changed = true;
    }

    if let Some(starting) = Workspace::starting_camera(&viewport_key) {
        *camera = starting;
        changed = true;
    }

    changed
}

fn apply_workspace_view_defaults(melyth: &mut MelythEngine, view: u32, key: &AreaKey) -> bool {
    if melyth.configured_views.contains(&view) {
        return false;
    }
    let Some(shown) = melyth.views.get_mut(&view) else {
        return false;
    };

    melyth.configured_views.insert(view);

    let mut overlays = shown.scene_options.overlays;
    let mut camera = shown.camera;
    let mut shows_statistics = shown.shows_statistics;
    let changed = configure_workspace_view_state(&mut overlays, &mut camera, &mut shows_statistics, key);

    if changed {
        shown.set_overlays(overlays);
        shown.camera = camera;
        shown.shows_statistics = shows_statistics;
        shown.note_settings_changed();
        shown.tag_redraw();
    }

    changed
}

#[cfg(test)]
mod viewport_host_tests {
    use super::*;

    #[test]
    fn sculpting_workspace_configures_clean_view_closeup_camera_and_statistics() {
        let mut overlays = ViewOverlays::default();
        let mut camera = OrbitCamera::startup();
        let mut shows_statistics = false;

        let changed =
            configure_workspace_view_state(&mut overlays, &mut camera, &mut shows_statistics, &("sculpting".into(), 1));

        assert!(changed);
        assert!(shows_statistics);
        assert!(!overlays.floor);
        assert!(!overlays.axis_x);
        assert!(!overlays.axis_y);
        assert!(!overlays.extras);
        assert!(!overlays.origins);
        assert!(overlays.text);
        assert!((camera.distance - 7.2398).abs() < 1e-4);
    }

    #[test]
    fn layout_workspace_keeps_default_view_and_statistics() {
        let mut overlays = ViewOverlays::default();
        let mut camera = OrbitCamera::startup();
        let mut shows_statistics = false;

        let changed =
            configure_workspace_view_state(&mut overlays, &mut camera, &mut shows_statistics, &("layout".into(), 1));

        assert!(!changed);
        assert!(!shows_statistics);
        assert!(overlays.floor);
        assert!(overlays.extras);
        assert_eq!(camera, OrbitCamera::startup());
    }
}
