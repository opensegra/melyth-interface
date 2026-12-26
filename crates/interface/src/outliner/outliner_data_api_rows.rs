use crate::outliner::outliner_data_block_kinds::every_kind_words;
use crate::outliner::outliner_file_rows::listed_groups;
use crate::outliner::outliner_filter_entries::displays_shown;
use crate::outliner::outliner_property_cell::property_cell;
use crate::outliner::outliner_row_targets::RNA_ROW_PREFIX;
use crate::outliner::outliner_row_value::ValueColumn;
use crate::outliner::outliner_snapshot::{
    OutlinerHeaderShown, OutlinerRowKind, OutlinerSnapshot, RestrictionColumns, ShownOutlinerRow,
};
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_action_values::io::export::property::PropertyDefinition;
use melyth_action_values::io::export::property::PropertyKind;
use melyth_action_values::rigging::anim_data_scene_timing::SceneTiming;
use melyth_action_values::rigging::driver::keying_set::ActiveKeyingSet;
use melyth_action_values::rigging::property_catalogue::property_definition;
use melyth_action_values::rigging::property_catalogue::property_identifiers;
use melyth_action_values::rigging::property_catalogue::struct_definition;
use melyth_actions::outliner_view::outliner_settings::OutlinerSearch;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_draw::layout_tree::ChoiceOption;
use std::collections::BTreeSet;

pub const ELEMENT_LETTERS: [&str; 4] = ["X", "Y", "Z", "W"];

pub struct RnaPass<'pass> {
    pub state: &'pass OutlinerViewState,
    pub matches: Option<&'pass str>,
}

pub struct RnaPlace {
    pub owner: String,
    pub path: String,
    pub depth: u32,
    pub seen: BTreeSet<String>,
}

pub fn row_id_of(path: &str) -> String {
    format!("{RNA_ROW_PREFIX}{path}")
}

pub fn is_expandable(definition: &PropertyDefinition) -> bool {
    if definition.array_length > 1 {
        return true;
    }

    matches!(definition.kind, PropertyKind::Pointer | PropertyKind::Collection)
        && struct_definition(definition.fixed_type).is_some()
}

pub fn element_name(definition: &PropertyDefinition, index: u32) -> String {
    match (definition.array_length <= 4, ELEMENT_LETTERS.get(index as usize)) {
        (true, Some(letter)) => (*letter).to_owned(),
        _ => index.to_string(),
    }
}

pub fn matches_search(pass: &RnaPass, name: &str) -> bool {
    match pass.matches {
        Some(wanted) => name.to_lowercase().contains(&wanted.to_lowercase()),
        None => true,
    }
}

pub fn appended_element_rows(
    engine: &dyn SnapshotReads,
    rows: &mut Vec<ShownOutlinerRow>,
    definition: &PropertyDefinition,
    path: &str,
    depth: u32,
) {
    for index in 0..definition.array_length {
        let element_path = format!("{path}[{index}]");
        let name = element_name(definition, index);

        rows.push(ShownOutlinerRow {
            id: row_id_of(&element_path),
            name: name.clone(),
            icon: String::new(),
            depth,
            kind: OutlinerRowKind::RnaArrayElement,
            value: property_cell(engine, &element_path, &name),
            ..ShownOutlinerRow::default()
        });
    }
}

pub fn appended_property_rows(
    engine: &dyn SnapshotReads,
    rows: &mut Vec<ShownOutlinerRow>,
    pass: &RnaPass,
    place: &RnaPlace,
) {
    for identifier in property_identifiers(&place.owner) {
        let Some(definition) = property_definition(&place.owner, identifier) else { continue };

        if !matches_search(pass, definition.name) {
            continue;
        }

        let path = format!("{}.{identifier}", place.path);
        let id = row_id_of(&path);
        let expandable = is_expandable(definition);
        let open = expandable && pass.state.open_state.get(&id).copied().unwrap_or(false);

        rows.push(ShownOutlinerRow {
            id,
            name: definition.name.to_owned(),
            icon: String::new(),
            depth: place.depth,
            has_children: expandable,
            expanded: open,
            kind: OutlinerRowKind::RnaProperty,
            value: property_cell(engine, &path, definition.name),
            tooltip: (!definition.description.is_empty()).then(|| definition.description.to_owned()),
            ..ShownOutlinerRow::default()
        });

        if !open {
            continue;
        }

        if definition.array_length > 1 {
            appended_element_rows(engine, rows, definition, &path, place.depth + 1);

            continue;
        }

        if place.seen.contains(definition.fixed_type) {
            continue;
        }

        let mut seen = place.seen.clone();

        seen.insert(definition.fixed_type.to_owned());

        let deeper = RnaPlace { owner: definition.fixed_type.to_owned(), path, depth: place.depth + 1, seen };

        appended_property_rows(engine, rows, pass, &deeper);
    }
}

pub fn data_block_names(engine: &dyn SnapshotReads, collection: &str) -> Vec<String> {
    listed_groups(engine, OutlinerSearch::default(), Some(collection), false)
        .iter()
        .flat_map(|group| group.blocks.iter())
        .map(|block| block.name.clone())
        .collect()
}

fn keying_set_choice(timing: &SceneTiming) -> (Option<String>, Vec<ChoiceOption>) {
    let offered: Vec<ChoiceOption> = timing
        .keying_sets
        .iter()
        .map(|set| ChoiceOption {
            identifier: set.name.clone(),
            label: set.name.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();
    let active = match timing.active_keying_set {
        ActiveKeyingSet::Scene(index) => offered.get(index).map(|option| option.identifier.clone()),
        _ => None,
    };

    (active, offered)
}

pub fn data_api_snapshot(engine: &dyn SnapshotReads, state: &OutlinerViewState) -> OutlinerSnapshot {
    let (display, displays) = displays_shown(state);
    let searched = state.search_text.clone();
    let pass = RnaPass { state, matches: (!searched.is_empty()).then_some(searched.as_str()) };
    let (active_keying_set, keying_sets) = engine.scene_timing().map(keying_set_choice).unwrap_or_default();
    let mut rows = Vec::new();

    appended_collection_rows(engine, &mut rows, &pass);

    OutlinerSnapshot {
        display,
        displays,
        header: OutlinerHeaderShown {
            shows_search: true,
            is_filtered: !state.search_text.is_empty(),
            shows_edit_menu: true,
            active_keying_set,
            keying_sets,
            ..OutlinerHeaderShown::default()
        },
        rows: rows.into(),
        columns: RestrictionColumns::valued(ValueColumn::PropertyCell, false),
        ..OutlinerSnapshot::default()
    }
}

pub fn appended_collection_rows(engine: &dyn SnapshotReads, rows: &mut Vec<ShownOutlinerRow>, pass: &RnaPass) {
    for words in every_kind_words() {
        let id = row_id_of(words.collection);
        let open = pass.state.open_state.get(&id).copied().unwrap_or(false);
        let names = data_block_names(engine, words.collection);

        rows.push(ShownOutlinerRow {
            id,
            name: words.plural_title.to_owned(),
            icon: words.icon.to_owned(),
            has_children: !names.is_empty(),
            expanded: open,
            kind: OutlinerRowKind::RnaStruct,
            ..ShownOutlinerRow::default()
        });

        if !open {
            continue;
        }

        for name in names {
            let path = format!("{}[\"{name}\"]", words.collection);
            let block_id = row_id_of(&path);
            let block_open = pass.state.open_state.get(&block_id).copied().unwrap_or(false);

            rows.push(ShownOutlinerRow {
                id: block_id,
                name: name.clone(),
                icon: words.icon.to_owned(),
                depth: 1,
                has_children: true,
                expanded: block_open,
                kind: OutlinerRowKind::RnaStruct,
                ..ShownOutlinerRow::default()
            });

            if !block_open {
                continue;
            }

            let mut seen = BTreeSet::new();

            seen.insert(words.owner_struct.to_owned());

            let place = RnaPlace { owner: words.owner_struct.to_owned(), path, depth: 2, seen };

            appended_property_rows(engine, rows, pass, &place);
        }
    }
}
