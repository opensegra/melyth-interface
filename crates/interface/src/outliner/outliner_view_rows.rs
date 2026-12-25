use crate::outliner::outliner_operator::{COLUMN_COUNT, OutlinerColumn};
use crate::outliner::outliner_own_selection::OutlinerOwnSelection;
use crate::outliner::outliner_row_targets::RowTarget;
use crate::outliner::outliner_snapshot::ShownOutlinerRow;
use crate::outliner::outliner_snapshot::{OpenChange, OutlinerHeaderShown, RestrictionColumns};
use crate::outliner::outliner_view_request::filter_on;
use crate::outliner::outliner_view_state::OutlinerViewOpening;
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::document::part::id::PartId;
use melyth_actions::outliner_view::OutlinerView;
use melyth_actions::outliner_view::outliner_open_changes::{OutlinerOpenChange, OutlinerOpening as OpenedRows};
use melyth_actions::outliner_view::outliner_settings::{OutlinerFilters, OutlinerViewRequest};
use melyth_operators::editing_scene_core::outliner_view_facts::OutlinerViewFactsEngine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;
use std::collections::BTreeSet;

pub fn opened_changes(
    engine: &EngineSnapshot,
    state: &OutlinerViewState,
    view: &OutlinerViewRequest,
) -> (Vec<OpenChange>, Option<String>) {
    let opening = match &state.opening {
        Some(OutlinerViewOpening::Recursive { path }) => OpenedRows::Recursive { path: path.clone() },
        Some(OutlinerViewOpening::ExpandedToggle) => OpenedRows::ExpandedToggle,
        Some(OutlinerViewOpening::OneLevel { opens }) => OpenedRows::OneLevel { opens: *opens },
        Some(OutlinerViewOpening::ShowHierarchy) => OpenedRows::ShowHierarchy,
        Some(OutlinerViewOpening::ShowActive) => {
            let facts = engine.outliner_facts();
            let (scroll_to, changes) = OutlinerView::of(&facts, view).reveal_active().unzip();

            return (open_changes_of(&changes.unwrap_or_default()), scroll_to);
        }
        None => return (Vec::new(), None),
    };
    let facts = engine.outliner_facts();

    (open_changes_of(&OutlinerView::of(&facts, view).open_changes(&opening)), None)
}

pub fn open_changes_of(changes: &[OutlinerOpenChange]) -> Vec<OpenChange> {
    changes.iter().map(|change| OpenChange { path: change.path.clone(), open: change.stored }).collect()
}

pub fn is_mesh(engine: &EngineSnapshot, part: PartId) -> bool {
    engine.project().part(part).is_some_and(|found| found.kind.is_mesh())
}

pub const OBJECT_ROW_FIELDS: [DataField; 8] = [
    DataField::Name,
    DataField::Selection,
    DataField::Active,
    DataField::Hidden,
    DataField::Unselectable,
    DataField::DisabledInViewports,
    DataField::DisabledInRenders,
    DataField::Locked,
];

pub const COLLECTION_ROW_FIELDS: [DataField; 7] = [
    DataField::Name,
    DataField::Active,
    DataField::Hidden,
    DataField::Unselectable,
    DataField::Excluded,
    DataField::DisabledInViewports,
    DataField::DisabledInRenders,
];

pub fn header_of(display: OutlinerDisplay, is_filtered: bool) -> OutlinerHeaderShown {
    let listing = matches!(display, OutlinerDisplay::ViewLayer | OutlinerDisplay::Scenes);

    OutlinerHeaderShown {
        shows_search: listing,
        shows_filter_popover: listing,
        is_filtered,
        shows_new_collection: display == OutlinerDisplay::ViewLayer,
        ..OutlinerHeaderShown::default()
    }
}

pub fn columns_of(filters: &OutlinerFilters) -> RestrictionColumns {
    let mut shown = [false; COLUMN_COUNT];

    for (column, key) in [
        (OutlinerColumn::Exclude, "showsExcludeColumn"),
        (OutlinerColumn::Selectable, "showsSelectableColumn"),
        (OutlinerColumn::Hide, "showsHideColumn"),
        (OutlinerColumn::DisableInViewports, "showsDisableInViewportsColumn"),
        (OutlinerColumn::DisableInRenders, "showsDisableInRendersColumn"),
        (OutlinerColumn::Holdout, "showsHoldoutColumn"),
        (OutlinerColumn::IndirectOnly, "showsIndirectOnlyColumn"),
    ] {
        shown[column.index()] = filter_on(filters, key);
    }

    RestrictionColumns { shown, shows_mode: filter_on(filters, "showsModeColumn"), ..RestrictionColumns::none() }
}

pub struct RowContext<'facts> {
    pub not_shown: &'facts BTreeSet<u64>,
    pub shows_melyth_tools: bool,
    pub shows_mode: bool,
    pub own_selection: &'facts OutlinerOwnSelection,
}

pub fn mark_armature_row(engine: &EngineSnapshot, target: &RowTarget, row: &mut ShownOutlinerRow) {
    let project = engine.project();

    match target {
        RowTarget::Bone { object, bone, posed } => {
            let armature = project.armature_of(PartId(*object));
            let name = armature.and_then(|found| found.bones.get(*bone)).map(|found| found.name.clone());
            let selected = if *posed {
                project
                    .part(PartId(*object))
                    .and_then(|part| part.pose.as_ref())
                    .and_then(|pose| pose.channels.iter().find(|channel| Some(&channel.name) == name.as_ref()))
                    .is_some_and(|channel| channel.select)
            } else {
                armature.and_then(|found| found.bones.get(*bone)).is_some_and(|found| found.select)
            };

            row.selected = selected;
            row.active = armature.and_then(|found| found.active_bone) == u32::try_from(*bone).ok();
            row.tooltip = Some(
                if *posed {
                    "Pose bone · click to select it, ⌘-click to toggle it"
                } else {
                    "Bone · click to select it, ⌘-click to toggle it"
                }
                .to_owned(),
            );
        }
        RowTarget::BoneCollection { object, index } => {
            let active = project
                .armature_of(PartId(*object))
                .and_then(|found| found.active_collection)
                .is_some_and(|active| usize::try_from(active).ok() == Some(*index));

            row.selected = active;
            row.active = active;
            row.tooltip = Some("Bone collection · click to make it active".to_owned());
        }
        _ => {}
    }
}
