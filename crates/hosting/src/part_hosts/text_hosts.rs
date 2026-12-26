use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::screen::part_region::typed_part_mut;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_reply::AreaCommand;
use melyth_interface::screen::snapshot_read::SnapshotRead;
use melyth_interface::text_editors::console_region::ConsoleRegion;
use melyth_interface::text_editors::info_region::InfoRegion;
use melyth_interface::text_editors::text_editor_region::TextEditorRegion;
use melyth_interface::text_editors::text_operator_ids::TextOperator;
use melyth_interface::text_editors::text_reads::changes_patch_shown_text_only;
use melyth_interface::text_editors::view_flag::ViewFlag;

use crate::ffi_editor_snapshots::melyth_text_editors_snapshot::{
    apply_console_operator, apply_text_operator, console_snapshot,
};
use crate::part_hosts::part_host::{
    AreaCommandRun, AreaRefresh, OperatorPress, PartHost, PropertySet, RefreshEnd, applied_property,
};
use melyth_interface::screen::screen_command_outcome::CommandOutcome;
use melyth_interface::text_editors::melyth_text_editors_snapshot::InfoCommandOutcome;
use melyth_interface::text_editors::melyth_text_editors_snapshot::TextEditorsCommandOutcome;
use melyth_interface::text_editors::melyth_text_editors_snapshot::apply_info_operator;
use melyth_interface::text_editors::melyth_text_editors_snapshot::info_snapshot;
use melyth_interface::text_editors::melyth_text_editors_snapshot::text_editor_snapshot;
use melyth_interface::text_editors::melyth_text_editors_snapshot::{shown_text_of_editor, shown_text_reads_of};

pub struct TextPartHost;

pub struct ConsolePartHost;

pub struct InfoPartHost;

impl PartHost for TextPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        let published = refresh.melyth.engine.published_snapshot();
        let revision = refresh.revision;

        if refresh.stale {
            let region = area.typed_region::<TextEditorRegion>();
            let first = refresh.first_read || region.is_none_or(|held| held.values_read_through().is_none());
            let changed = region
                .and_then(TextEditorRegion::values_read_through)
                .and_then(|through| refresh.melyth.shown_changes.keys_since(through));
            let patches_text_only = !first && changed.as_deref().is_some_and(changes_patch_shown_text_only);

            if patches_text_only {
                area.read_snapshot_on_part(SnapshotRead::new(
                    "text_editor_text",
                    published.clone(),
                    move |engine, region| {
                        let Some(region) = typed_part_mut::<TextEditorRegion>(region) else { return };

                        region.adopt_shown_text(shown_text_of_editor(engine), shown_text_reads_of(engine));
                        region.note_values_read_through(revision);
                    },
                ));
            } else {
                area.read_snapshot_on_part(SnapshotRead::new(
                    "text_editor",
                    published.clone(),
                    move |engine, region| {
                        let Some(region) = typed_part_mut::<TextEditorRegion>(region) else { return };

                        let shown = region.snapshot();
                        let (shows_footer, shows_sidebar) = (shown.shows_footer, shown.shows_sidebar);

                        region.adopt(text_editor_snapshot(engine, shows_footer, shows_sidebar));
                        region.note_values_read_through(revision);
                    },
                ));
            }
        }

        area.read_snapshot_on_part(SnapshotRead::new("text_editor_sidebar", published, move |engine, region| {
            let Some(region) = typed_part_mut::<TextEditorRegion>(region) else { return };

            if !region.sidebar_needs_values(revision) {
                return;
            }

            let live = region
                .sidebar_property_paths()
                .iter()
                .map(|path| (path.clone(), live_property_of(engine, path)))
                .collect();

            region.adopt_sidebar_values(revision, live);
        }));

        RefreshEnd::ReadRevision
    }

    fn set_property(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        property: &PropertySet<'_>,
    ) -> Vec<AreaCommand> {
        let set_in_view = area
            .typed_region_mut::<TextEditorRegion>()
            .is_some_and(|region| region.set_view_property(property.path, property.value));

        if set_in_view {
            return Vec::new();
        }

        applied_property(run, property)
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let edited = match press.operation {
            PressedOperation::Text(operator) => apply_text_operator(run.melyth, operator.clone()),
            _ => None,
        };
        let runs_script = matches!(edited, Some(TextEditorsCommandOutcome::Applied(true)))
            && matches!(press.operation, PressedOperation::Text(operator) if reruns_a_live_script(operator))
            && area.typed_region::<TextEditorRegion>().is_some_and(|region| region.shows_view(ViewFlag::LiveEdit));

        adopt_text_outcome(edited, press, run.outcome);

        if runs_script {
            apply_text_operator(run.melyth, TextOperator::RunScript);
        }

        if !matches!(press.operation, PressedOperation::Text(TextOperator::StartFind)) {
            return Vec::new();
        }

        area.show_region(RegionType::Ui, true);

        area.typed_region_mut::<TextEditorRegion>()
            .map(|region| press.forwarded(region.start_find()))
            .unwrap_or_default()
    }
}

impl PartHost for ConsolePartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        if !refresh.stale {
            return RefreshEnd::ReadRevision;
        }

        let published = refresh.melyth.engine.published_snapshot();

        area.read_snapshot_on_part(SnapshotRead::new("console", published, |engine, region| {
            let Some(region) = typed_part_mut::<ConsoleRegion>(region) else { return };

            region.adopt(console_snapshot(engine));
        }));

        RefreshEnd::ReadRevision
    }

    fn run_operator(
        &self,
        _area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let edited = match press.operation {
            PressedOperation::Console(operator) => apply_console_operator(run.melyth, operator.clone()),
            _ => None,
        };

        adopt_text_outcome(edited, press, run.outcome);

        Vec::new()
    }
}

impl PartHost for InfoPartHost {
    fn refresh_values(&self, area: &mut ScreenArea, refresh: &mut AreaRefresh<'_>) -> RefreshEnd {
        if !refresh.stale {
            return RefreshEnd::ReadRevision;
        }

        let Some(region) = area.typed_region_mut::<InfoRegion>() else { return RefreshEnd::ReadRevision };

        region.adopt(info_snapshot(&refresh.hosts.info_log));

        RefreshEnd::ReadRevision
    }

    fn run_operator(
        &self,
        area: &mut ScreenArea,
        run: &mut AreaCommandRun<'_>,
        press: &OperatorPress<'_>,
    ) -> Vec<AreaCommand> {
        let edited = match press.operation {
            PressedOperation::Info(operator) => apply_info_operator(&run.hosts.info_log, *operator),
            _ => None,
        };

        match edited {
            Some(InfoCommandOutcome::Updated(log)) => {
                run.hosts.info_log = log;
                area.read_revision = None;
            }
            Some(InfoCommandOutcome::Copied(text)) => run.outcome.clipboard = Some(text),
            None => run.outcome.operator = Some((press.operation.clone(), press.area_id)),
        }

        Vec::new()
    }
}

fn reruns_a_live_script(operator: &TextOperator) -> bool {
    matches!(
        operator,
        TextOperator::Insert { .. }
            | TextOperator::Delete { .. }
            | TextOperator::Cut
            | TextOperator::Paste { .. }
            | TextOperator::DuplicateLine
            | TextOperator::MoveLines { .. }
    )
}

fn adopt_text_outcome(
    text_outcome: Option<TextEditorsCommandOutcome>,
    press: &OperatorPress<'_>,
    outcome: &mut CommandOutcome,
) {
    let (operation, area) = (press.operation, press.area_id);

    match text_outcome {
        Some(TextEditorsCommandOutcome::Copied(text)) => outcome.clipboard = Some(text),
        Some(TextEditorsCommandOutcome::PasteRequested) => outcome.paste_area = Some(area),
        Some(TextEditorsCommandOutcome::Applied(applied)) => outcome.adopt_applied(applied, operation, area),
        Some(TextEditorsCommandOutcome::FileRequested) => outcome.file_open = Some(area),
        None => outcome.operator = Some((operation.clone(), area)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typing_and_pasting_rerun_a_live_script_and_moving_the_cursor_does_not() {
        assert!(reruns_a_live_script(&TextOperator::Insert { text: "a".to_owned() }));
        assert!(reruns_a_live_script(&TextOperator::Paste { text: Some("a".to_owned()) }));
        assert!(reruns_a_live_script(&TextOperator::Cut));
        assert!(!reruns_a_live_script(&TextOperator::SelectAll));
        assert!(!reruns_a_live_script(&TextOperator::RunScript));
    }
}
