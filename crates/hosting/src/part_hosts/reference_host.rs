use melyth_action_values::document::reference::ReferenceId;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::reference_editor::reference_editor_region::ReferenceEditorRegion;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;

use crate::ffi_editor_snapshots::melyth_reference_editor_snapshot::apply_reference_editor_typed;
use crate::ffi_editor_snapshots::melyth_reference_editor_snapshot::reference_editor_commands::ReferenceEditorOutcome;
use crate::part_hosts::part_host::{AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PictureRun, RefreshEnd};
use melyth_interface::reference_editor::melyth_reference_editor_snapshot::reference_editor_snapshot;
use melyth_interface::reference_editor::melyth_reference_editor_snapshot::reference_pictures;
use melyth_engine_session::picture_source::PictureSource;

pub struct ReferencePartHost;

impl PartHost for ReferencePartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        if !refresh.stale {
            return RefreshEnd::ReadRevision;
        }

        let published = refresh.melyth.engine.published_snapshot();

        area.read_snapshot_on_part(SnapshotRead::new("reference_editor", published, |engine, region| {
            let Some(region) = typed_part_mut::<ReferenceEditorRegion>(region) else { return };

            let snapshot = reference_editor_snapshot(engine, region.view_state());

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
        let Some(region) = area.typed_region_mut::<ReferenceEditorRegion>() else { return Vec::new() };

        let edited = match press.operation {
            PressedOperation::ReferenceEditor(command) => apply_reference_editor_typed(run.melyth, command.clone()),
            _ => ReferenceEditorOutcome::Applied(false),
        };

        match edited {
            ReferenceEditorOutcome::Applied(changed) => {
                run.outcome.adopt_applied(changed, press.operation, press.area_id)
            }
            ReferenceEditorOutcome::Area(request) => return press.forwarded(region.adopt_area_request(&request)),
        }

        Vec::new()
    }

    fn want_pictures(&self, _area: &ScreenArea, pictures: &mut PictureRun<'_>) {
        pictures.wanted.extend(
            reference_pictures(&*pictures.melyth.engine.published_snapshot())
                .into_iter()
                .map(|(picture, reference)| (picture, PictureSource::Reference(ReferenceId(reference)))),
        );
    }
}
