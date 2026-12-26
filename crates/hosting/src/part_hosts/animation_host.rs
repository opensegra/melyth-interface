use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::editor_property::EditorProperty;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;

use crate::ffi_editor_snapshots::melyth_animation_editors_commands::{
    apply_animation_editors_property, apply_animation_editors_typed,
};
use crate::ffi_editor_snapshots::melyth_timeline_snapshot::apply_timeline_operation;
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PropertySet, RefreshEnd, applied_property,
    left_to_app_operator,
};
use melyth_interface::animation_editors::melyth_animation_editors_snapshot::animation_editors_snapshot;
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;

pub struct AnimationPartHost;

impl PartHost for AnimationPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let Some(region) = area.typed_region_mut::<AnimationEditorsRegion>() else { return RefreshEnd::ReadRevision };

        if refresh.stale || region.wants_snapshot() {
            let kind = region.editor();
            let area_key = editor_area_key(&refresh.key.0, refresh.key.1);
            let preferences = refresh.hosts.preferences_values.clone();
            let published = refresh.melyth.engine.published_snapshot();

            area.read_snapshot_on_part(SnapshotRead::new("animation_editors", published, move |engine, region| {
                let Some(region) = typed_part_mut::<AnimationEditorsRegion>(region) else { return };

                let request = region.snapshot_request();

                region.adopt(animation_editors_snapshot(engine, kind, &area_key, request, preferences.as_ref()));
            }));
        }

        RefreshEnd::ReadRevision
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        let Some(region) = area.typed_region::<AnimationEditorsRegion>() else { return Vec::new() };

        if !EditorProperty::is_editor_path(property.path) {
            return applied_property(run, property);
        }

        let area_key = editor_area_key(&run.key.0, area.id);
        let edited = apply_animation_editors_property(
            run.melyth,
            region.editor(),
            &area_key,
            property.path,
            (property.value, property.gesture),
        );

        run.outcome.engine_changed |= edited.applied;

        Vec::new()
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let Some(region) = area.typed_region::<AnimationEditorsRegion>() else { return Vec::new() };

        if let PressedOperation::Timeline(operation) = press.operation {
            let applied = apply_timeline_operation(run.melyth, *operation);

            run.outcome.adopt_applied(applied, press.operation, press.area_id);

            return Vec::new();
        }

        let PressedOperation::Animation(command) = press.operation else { return left_to_app_operator(run, press) };

        let kind = region.editor();
        let area_key = editor_area_key(&run.key.0, press.area_id);
        let edited = apply_animation_editors_typed(run.melyth, kind, &area_key, command.clone());

        run.outcome.adopt_applied(edited.applied, press.operation, press.area_id);

        Vec::new()
    }
}
