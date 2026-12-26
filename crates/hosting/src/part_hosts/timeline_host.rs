use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::rigging::animation_area::animation_editor::AnimationEditor;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::AREA_SHOWS_OVERLAYS;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface::timeline::timeline_operators::TimelineOperation;
use melyth_interface::timeline::timeline_region::TimelineRegion;

use crate::ffi_editor_snapshots::melyth_animation_editors_commands::{
    apply_animation_editors_property, apply_timeline_mode_keys,
};
use crate::ffi_editor_snapshots::melyth_timeline_snapshot::apply_timeline_operation;
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, RefreshEnd, left_to_app_operator,
};
use melyth_interface::timeline::melyth_timeline_snapshot::{timeline_snapshot, timeline_snapshot_patch};

pub struct TimelinePartHost;

fn toggle_overlays(melyth: &mut MelythEngine, area_key: &str) -> bool {
    let published = melyth.engine.published_snapshot();
    let shown = published.animation_area().settings(area_key, AnimationEditor::DopeSheet).shows_overlays;
    let edited = apply_animation_editors_property(
        melyth,
        AnimationEditorKind::DopeSheet,
        area_key,
        AREA_SHOWS_OVERLAYS,
        (&ShownValue::Flag(!shown), None),
    );

    edited.applied || !edited.changed_preferences.stored.is_empty()
}

impl PartHost for TimelinePartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        if !refresh.stale {
            return RefreshEnd::ReadRevision;
        }

        let changed =
            area.read_revision.and_then(|through| refresh.melyth.shown_changes.keys_since(through)).unwrap_or_default();
        let published = refresh.melyth.engine.published_snapshot();
        let preferences = refresh.hosts.preferences_values.clone();
        let area_key = editor_area_key(&refresh.key.0, refresh.key.1);

        area.read_snapshot_on_part(SnapshotRead::new("timeline", published, move |engine, region| {
            let Some(region) = typed_part_mut::<TimelineRegion>(region) else { return };

            let patched = timeline_snapshot_patch(engine, region.snapshot(), &changed);

            region.note_changed_keys(&changed);
            region.adopt(patched.unwrap_or_else(|| timeline_snapshot(engine, &area_key, preferences.as_ref())));
        }));

        RefreshEnd::ReadRevision
    }

    fn run_operator(
        &self,
        _area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let applied = match press.operation {
            PressedOperation::Timeline(TimelineOperation::ToggleOverlays) => {
                let area_key = editor_area_key(&run.key.0, press.area_id);

                toggle_overlays(run.melyth, &area_key)
            }
            PressedOperation::Timeline(operation) => apply_timeline_operation(run.melyth, *operation),
            PressedOperation::Animation(command) => {
                let area_key = editor_area_key(&run.key.0, press.area_id);

                apply_timeline_mode_keys(run.melyth, &area_key, command.clone()).applied
            }
            PressedOperation::MediaEditor(MediaEditorOperator::EditCanvas { action }) => {
                run.melyth.engine.start_or_apply_action((**action).clone()).is_ok()
            }
            _ => return left_to_app_operator(run, press),
        };

        run.outcome.adopt_applied(applied, press.operation, press.area_id);

        Vec::new()
    }
}
