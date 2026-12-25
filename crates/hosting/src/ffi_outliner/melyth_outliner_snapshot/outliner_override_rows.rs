use melyth_action_values::assets::library::data::block_key::DataBlockKey;
use melyth_interface::outliner::outliner_data_block_kinds::kind_word;
use melyth_interface::outliner::outliner_filter_entries::displays_shown;
use melyth_interface::outliner::outliner_override_rows::hierarchies_rows;
use melyth_interface::outliner::outliner_override_rows::{
    BaseRowShown, appended_path_rows, base_row, unused_block_keys,
};
use melyth_interface::outliner::outliner_override_rows::{
    INVALID_PATH_WARNING, NO_OVERRIDES_DETAIL, NO_OVERRIDES_TITLE, OVERRIDE_BASE_PREFIX, OVERRIDE_GROUP_PREFIX,
    SHOWS_SYSTEM_OVERRIDES, ShownProperty, group_row, is_animated, path_tree, points_at_data_block,
    system_override_filter,
};
use melyth_interface::outliner::outliner_project_libraries::ListedOverrideBlock;
use melyth_interface::outliner::outliner_project_libraries::listed_libraries;
use melyth_interface::outliner::outliner_project_libraries::{listed_overrides, override_property_path};
use melyth_interface::outliner::outliner_property_cell::{named_path_steps, path_segments, property_cell};
use melyth_interface::outliner::outliner_row_value::{RowValue, ValueColumn};
use melyth_interface::outliner::outliner_snapshot::{
    OutlinerHeaderShown, OutlinerMessage, OutlinerSnapshot, RestrictionColumns, ShownOutlinerRow,
};
use melyth_interface::outliner::outliner_view_state::OutlinerViewState;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use std::collections::BTreeSet;

fn shown_property(
    engine: &EngineSnapshot,
    block: &ListedOverrideBlock,
    index: usize,
    shows_system: bool,
) -> Option<ShownProperty> {
    let property = block.properties.get(index)?;
    let steps = named_path_steps(block.key.kind, &property.rna_path);
    let labels: Vec<String> = steps.iter().map(|step| step.name.clone()).collect();
    let path = override_property_path(engine, block, &property.rna_path);
    let cell = path.as_deref().and_then(|path| {
        let label = labels.last().cloned().unwrap_or_default();

        property_cell(engine, path, &label)
    });

    if cell.is_none() {
        return Some(ShownProperty {
            index,
            labels,
            value: Some(RowValue::noted(INVALID_PATH_WARNING, true)),
            warning: Some(INVALID_PATH_WARNING.to_owned()),
        });
    }

    if !shows_system {
        let segments = path_segments(&property.rna_path);
        let last_owner = steps.last().map(|step| step.owner_struct.clone()).unwrap_or_default();
        let last_identifier = segments.last().cloned().unwrap_or_default();
        let pointing = points_at_data_block(&last_owner, &last_identifier);
        let system_override = pointing && property.pointers_match_reference;
        let skipped = match (pointing, system_override) {
            (true, true) => true,
            (true, false) => false,
            (false, _) => path.as_deref().is_some_and(|path| is_animated(engine, path)),
        };

        if skipped {
            return None;
        }
    }

    let row_value = match property.operation_label {
        Some(label) => Some(RowValue::noted(label, false)),
        None => cell.map(|cell| RowValue { settable: cell.settable && !property.is_locked, ..cell }),
    };

    Some(ShownProperty { index, labels, value: row_value, warning: None })
}

pub fn override_snapshot(engine: &EngineSnapshot, state: &OutlinerViewState) -> OutlinerSnapshot {
    let (display, displays) = displays_shown(state);
    let blocks = listed_overrides(engine);
    let libraries = listed_libraries(engine);
    let unused = unused_block_keys(engine);
    let hierarchies = state.shows_override_hierarchies();
    let rows = if hierarchies {
        hierarchies_rows(engine, state, &blocks, &libraries, &unused)
    } else {
        properties_rows(engine, state, &blocks, &unused)
    };
    let message = (!hierarchies && blocks.is_empty())
        .then(|| OutlinerMessage { title: NO_OVERRIDES_TITLE.to_owned(), detail: NO_OVERRIDES_DETAIL.to_owned() });
    let value_column = if hierarchies { ValueColumn::EditableToggle } else { ValueColumn::PropertyCell };

    OutlinerSnapshot {
        display,
        displays,
        header: OutlinerHeaderShown {
            shows_search: true,
            is_filtered: !state.search_text.is_empty(),
            shows_filter_popover: true,
            override_form: Some(state.override_form.clone()),
            ..OutlinerHeaderShown::default()
        },
        filter_entries: vec![system_override_filter(state)],
        rows: rows.into(),
        columns: RestrictionColumns::valued(value_column, !hierarchies),
        message,
        ..OutlinerSnapshot::default()
    }
}

fn properties_rows(
    engine: &EngineSnapshot,
    state: &OutlinerViewState,
    blocks: &[ListedOverrideBlock],
    unused: &BTreeSet<DataBlockKey>,
) -> Vec<ShownOutlinerRow> {
    let shows_system = state.filter_flags.get(SHOWS_SYSTEM_OVERRIDES).copied().unwrap_or(false);
    let mut rows = Vec::new();
    let mut shown_kind = None;
    let mut group_open = true;

    for block in blocks {
        let kind = block.key.kind;

        if shown_kind != Some(kind) {
            let id = format!("{OVERRIDE_GROUP_PREFIX}{}", kind_word(kind));

            group_open = state.open_state.get(&id).copied().unwrap_or(true);
            shown_kind = Some(kind);

            rows.push(group_row(kind, id, 0, group_open));
        }
        if !group_open {
            continue;
        }

        let group_id = format!("{OVERRIDE_GROUP_PREFIX}{}", kind_word(kind));
        let base_id = format!("{group_id}/{OVERRIDE_BASE_PREFIX}{}.{}", kind_word(kind), block.key.id);
        let open = state.open_state.get(&base_id).copied().unwrap_or(true);
        let is_unused = unused.contains(&block.key);
        let shown: Vec<ShownProperty> = (0..block.properties.len())
            .filter_map(|index| shown_property(engine, block, index, shows_system))
            .collect();
        let mut row = base_row(
            engine,
            BaseRowShown { block, id: base_id.clone(), depth: 1, open, unused: is_unused, value: None },
        );

        row.has_children = !shown.is_empty();

        rows.push(row);

        if open {
            appended_path_rows(&mut rows, &path_tree(&shown), &shown, block, &base_id, 2, state);
        }
    }

    rows
}
