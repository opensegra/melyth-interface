use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;

use crate::ffi_outliner::melyth_outliner_snapshot::{
    apply_outliner_operator_for_view, outliner_snapshot_in_view, outliner_snapshot_patch,
    outliner_view_state_from_saved,
};
use crate::part_hosts::part_host::{AreaCommandRun, AreaRefresh, OperatorPress, PartHost, RefreshEnd};
use melyth_interface::outliner::outliner_outcome::OutlinerReplyOutcome;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;

pub struct OutlinerPartHost;

impl PartHost for OutlinerPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        if !refresh.stale {
            return RefreshEnd::ReadRevision;
        }

        let hosts = &*refresh.hosts;
        let restored = match (area.editor.outliner_display(), refresh.first_read, hosts.outliner_saved.get(&refresh.key.0)) {
            (Some(display), true, Some(saved)) => {
                Some(outliner_view_state_from_saved(display, saved, hosts.shows_melyth_tools))
            }
            _ => None,
        };
        let shows_melyth_tools = hosts.shows_melyth_tools;
        let Some(region) = area.typed_region_mut::<OutlinerRegion>() else { return RefreshEnd::ReadRevision };

        if let Some(state) = restored {
            *region = OutlinerRegion::with_view_state(state);
        }

        region.set_shows_melyth_tools(shows_melyth_tools);

        let area_key = editor_area_key(&refresh.key.0, refresh.key.1);

        let changed =
            area.read_revision.and_then(|through| refresh.melyth.shown_changes.keys_since(through)).unwrap_or_default();
        let published = refresh.melyth.engine.published_snapshot();

        area.read_snapshot_on_part(SnapshotRead::new("outliner", published, move |engine, region| {
            let Some(region) = typed_part_mut::<OutlinerRegion>(region) else { return };

            let patched = outliner_snapshot_patch(engine, region.view_state(), &area_key, region.snapshot(), &changed);
            let snapshot = patched.unwrap_or_else(|| outliner_snapshot_in_view(engine, region.view_state(), &area_key));

            region.note_changed_keys(&changed);
            region.adopt(snapshot);
        }));

        RefreshEnd::ReadRevision
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let Some(region) = area.typed_region_mut::<OutlinerRegion>() else { return Vec::new() };

        let state = region.view_state().clone();
        let area_key = editor_area_key(&run.key.0, press.area_id);
        let outliner_outcome = match press.operation {
            PressedOperation::Outliner(operator) => {
                apply_outliner_operator_for_view(run.melyth, operator.clone(), &state, &area_key)
            }
            _ => OutlinerReplyOutcome::Applied(false),
        };

        match outliner_outcome {
            OutlinerReplyOutcome::Applied(changed) => {
                run.outcome.adopt_applied(changed, press.operation, press.area_id)
            }
            OutlinerReplyOutcome::Area(request) => {
                run.outcome.engine_changed = true;

                return press.forwarded(region.adopt_area_request(&request));
            }
            OutlinerReplyOutcome::SaveView(_) => run.outcome.engine_changed = true,
        }

        Vec::new()
    }
}
