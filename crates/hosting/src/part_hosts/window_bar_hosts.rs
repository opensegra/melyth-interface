use std::collections::HashMap;

use melyth_action_values::document::running_work_ids::JobId;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface::top_bar::top_bar_operators::WORKSPACE_TAB_TOOLTIP;
use melyth_interface::top_bar::top_bar_region::TopBarRegion;
use melyth_interface::top_bar::top_bar_snapshot::TopBarWorkspace;
use melyth_interface::window_bars::status_bar_menu::is_status_bar_display_path;
use melyth_interface::window_bars::status_bar_region::StatusBarRegion;
use melyth_interface::window_bars::workspace_sidebar_region::WorkspaceSidebarRegion;
use melyth_interface::window_bars::workspace_sidebar_snapshot::SidebarWorkspace;
use melyth_screen_values::workspace::workspace_shelf::WorkspaceShelf;

use crate::ffi_editor_snapshots::melyth_top_bar_snapshot::apply_top_bar_operation;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::part_hosts::part_host::{
    AreaCommandRun, OperatorPress, PartHost, PropertySet, WindowBarRefresh, applied_property,
};
use melyth_interface::screen::screen_command_outcome::PreferenceSet;
use melyth_interface::top_bar::melyth_top_bar_snapshot::top_bar_snapshot;
use melyth_interface::window_bars::melyth_window_bars_snapshot::{
    running_job_of, status_bar_snapshot, workspace_sidebar_snapshot,
};

pub fn status_bar_of(area: &ScreenArea) -> Option<&StatusBarRegion> {
    area.typed_region::<StatusBarRegion>()
}

pub struct TopBarPartHost;

pub struct WorkspaceSidebarPartHost;

pub struct StatusBarPartHost;

pub struct NoticePartHost;

impl PartHost for TopBarPartHost {
    fn refresh_window_bar(&self, area: &mut ScreenArea, bar: &mut WindowBarRefresh<'_>) {
        let published = bar.melyth.engine.published_snapshot();
        let facts = bar.facts.clone();
        let shown_workspace = bar.shown.workspace.to_owned();

        area.read_snapshot_on_part(SnapshotRead::new("top_bar", published, move |engine, region| {
            let Some(region) = typed_part_mut::<TopBarRegion>(region) else { return };

            let mut snapshot = top_bar_snapshot(engine);

            snapshot.leading_inset_points = facts.leading_inset_points;
            snapshot.area_maximized = facts.area_maximized;
            if facts.status_bar_hidden {
                snapshot.report_banner = facts.warning.clone();
                snapshot.running_job = running_job_of(engine);
            }

            snapshot.process_footprint_megabytes = facts.process_footprint_megabytes;
            snapshot.ai_clients = facts.ai_clients;
            snapshot.check_views = facts.check_views;
            snapshot.shown_workspace = shown_workspace.clone();

            let listed: HashMap<&str, &SidebarWorkspace> =
                facts.workspaces.iter().map(|workspace| (workspace.id.as_str(), workspace)).collect();
            let ids = facts.workspaces.iter().map(|workspace| workspace.id.clone());

            snapshot.workspaces = WorkspaceShelf::arranged_ids(engine.workspace_pins(), ids)
                .into_iter()
                .filter_map(|id| shelved_tab(&listed, id))
                .collect();
            region.adopt(snapshot);
        }));
    }

    fn run_operator(
        &self,
        _area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        applied_window_bar_operator(run, press)
    }
}

impl PartHost for WorkspaceSidebarPartHost {
    fn refresh_window_bar(&self, area: &mut ScreenArea, bar: &mut WindowBarRefresh<'_>) {
        let Some(region) = area.typed_region_mut::<WorkspaceSidebarRegion>() else { return };

        region.adopt(workspace_sidebar_snapshot(
            &bar.facts.workspaces,
            bar.shown.workspace,
            bar.shown.compact_sidebar_points,
        ));
    }
}

impl PartHost for StatusBarPartHost {
    fn refresh_window_bar(&self, area: &mut ScreenArea, bar: &mut WindowBarRefresh<'_>) {
        let published = bar.melyth.engine.published_snapshot();
        let facts = bar.facts.clone();

        area.read_snapshot_on_part(SnapshotRead::new("status_bar", published, move |engine, region| {
            let Some(region) = typed_part_mut::<StatusBarRegion>(region) else { return };

            let hints = facts.modal_hints.clone().unwrap_or_else(|| facts.hints.clone());
            let mut snapshot = status_bar_snapshot(engine, hints);

            snapshot.warning = facts.warning.clone().filter(|_| facts.modal_hints.is_none());
            snapshot.hover_description = facts.hover_description.clone().filter(|_| facts.modal_hints.is_none());
            if !facts.shows_memory {
                snapshot.allocator_in_use_bytes = None;
            }
            if !facts.shows_statistics {
                snapshot.statistics = None;
            }
            if !facts.shows_duration {
                snapshot.scene_duration = None;
            }
            if !facts.shows_version {
                snapshot.version = None;
            }
            if facts.hides_extensions_updates {
                snapshot.extensions_updates = None;
            }

            region.adopt(snapshot);
        }));
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        if !is_status_bar_display_path(property.path) {
            return applied_property(run, property);
        }

        run.outcome.preference_sets.push(PreferenceSet {
            area: area.id,
            path: property.path.to_owned(),
            value: property.value.clone(),
        });

        Vec::new()
    }

    fn run_operator(
        &self,
        _area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        applied_window_bar_operator(run, press)
    }
}

impl PartHost for NoticePartHost {}

fn applied_window_bar_operator(run: &mut AreaCommandRun<'_>, press: &OperatorPress<'_>) -> Vec<AreaCommand> {
    let applied = match press.operation {
        PressedOperation::TopBar(top_bar) => apply_top_bar_operation(run.melyth, top_bar),
        PressedOperation::CancelJob { job } => cancelled_job(run.melyth, *job),
        _ => false,
    };

    run.outcome.adopt_applied(applied, press.operation, press.area_id);

    Vec::new()
}

fn cancelled_job(melyth: &mut MelythEngine, job: JobId) -> bool {
    let action = Action::Interface(InterfaceAction::CancelJob { id: job });

    melyth.engine.start_or_apply_action(action).is_ok()
}

fn shelved_tab(listed: &HashMap<&str, &SidebarWorkspace>, id: String) -> Option<TopBarWorkspace> {
    let tooltip = WORKSPACE_TAB_TOOLTIP.to_owned();

    if let Some(found) = listed.get(id.as_str()) {
        return Some(TopBarWorkspace { id, title: found.title.clone(), tooltip, arrives: found.arrives.clone() });
    }

    let copied = WorkspaceShelf::shelved_workspace(&id)?;

    Some(TopBarWorkspace { id, title: copied.title, tooltip, arrives: copied.arrives })
}
