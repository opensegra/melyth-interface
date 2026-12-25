use crate::outliner::outliner_operator::OutlinerOperator;
use crate::outliner::outliner_own_selection::OutlinerOwnSelection;
use crate::outliner::outliner_snapshot::OutlinerDisplayShown;
use crate::outliner::outliner_snapshot::{FilterEntry, FilterEntryControl};
use crate::outliner::outliner_view_request::filter_on;
use crate::outliner::outliner_view_request::{
    CASE_SENSITIVE, EXACT_MATCH, OBJECT_STATE, OBJECT_STATES, SHOWS_OBJECTS, SYNC_SELECTION, SYNC_SELECTION_TOOLTIP,
    search_flag,
};
use crate::outliner::outliner_view_state::OutlinerViewState;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_actions::outliner_view::outliner_settings::OutlinerFilters;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;

pub fn heading(label: &str) -> FilterEntry {
    FilterEntry {
        key: format!("heading.{label}"),
        label: label.to_owned(),
        control: FilterEntryControl::Heading,
        enabled: true,
        tooltip: None,
        operator: None,
    }
}

pub fn toggle(filters: &OutlinerFilters, key: &str, label: &str, enabled: bool, tooltip: Option<&str>) -> FilterEntry {
    FilterEntry {
        key: key.to_owned(),
        label: label.to_owned(),
        control: FilterEntryControl::Toggle { on: filter_on(filters, key) },
        enabled,
        tooltip: tooltip.map(str::to_owned),
        operator: None,
    }
}

pub fn display_icon(display: OutlinerDisplay) -> &'static str {
    match display {
        OutlinerDisplay::Scenes => "SCENE_DATA",
        OutlinerDisplay::ViewLayer => "RENDER_RESULT",
        OutlinerDisplay::VideoSequencer => "SEQUENCE",
        OutlinerDisplay::BlenderFile => "FILE_BLEND",
        OutlinerDisplay::DataApi => "RNA",
        OutlinerDisplay::LibraryOverrides => "LIBRARY_DATA_OVERRIDE",
        OutlinerDisplay::UnusedData => "ORPHAN_DATA",
    }
}

pub fn display_mode_identifier(display_id: &str) -> &'static str {
    let display = OutlinerDisplay::ALL_CASES.into_iter().find(|display| display.id() == display_id);

    match display.unwrap_or_default() {
        OutlinerDisplay::Scenes => "SCENES",
        OutlinerDisplay::ViewLayer => "VIEW_LAYER",
        OutlinerDisplay::VideoSequencer => "SEQUENCE",
        OutlinerDisplay::BlenderFile => "LIBRARIES",
        OutlinerDisplay::DataApi => "DATA_API",
        OutlinerDisplay::LibraryOverrides => "LIBRARY_OVERRIDES",
        OutlinerDisplay::UnusedData => "ORPHAN_DATA",
    }
}

pub fn display_arrives(display: OutlinerDisplay) -> Option<String> {
    match display {
        OutlinerDisplay::DataApi | OutlinerDisplay::LibraryOverrides => None,
        display => display.arrives().map(str::to_owned),
    }
}

pub fn display_shown(display: OutlinerDisplay) -> OutlinerDisplayShown {
    OutlinerDisplayShown {
        id: display.id().to_owned(),
        title: display.title().to_owned(),
        icon: display_icon(display).to_owned(),
        arrives: display_arrives(display),
    }
}

pub fn displays_shown(state: &OutlinerViewState) -> (OutlinerDisplayShown, Vec<OutlinerDisplayShown>) {
    let chosen = OutlinerDisplay::ALL_CASES
        .into_iter()
        .find(|display| display.id() == state.display)
        .unwrap_or(OutlinerDisplay::ViewLayer);

    (display_shown(chosen), OutlinerDisplay::ALL_CASES.into_iter().map(display_shown).collect())
}

pub fn filter_entries(
    engine: &EngineSnapshot,
    state: &OutlinerViewState,
    filters: &OutlinerFilters,
    own_selection: &OutlinerOwnSelection,
) -> Vec<FilterEntry> {
    let objects = filter_on(filters, SHOWS_OBJECTS);
    let object_state = variant_name_or_empty(&filters.object_state);
    let search_entry = |key: &str, label: &str| FilterEntry {
        key: key.to_owned(),
        label: label.to_owned(),
        control: FilterEntryControl::Toggle { on: search_flag(state, key) },
        enabled: true,
        tooltip: None,
        operator: None,
    };
    let mut entries = vec![
        heading("Restriction Toggles"),
        toggle(filters, "showsExcludeColumn", "Exclude from View Layer", true, None),
        toggle(filters, "showsSelectableColumn", "Selectable", true, None),
        toggle(filters, "showsHideColumn", "Hide in Viewport", true, None),
        toggle(filters, "showsDisableInViewportsColumn", "Disable in Viewports", true, None),
        toggle(filters, "showsDisableInRendersColumn", "Disable in Renders", true, None),
        toggle(filters, "showsHoldoutColumn", "Holdout", true, None),
        toggle(filters, "showsIndirectOnlyColumn", "Indirect Only", true, None),
        heading("Options"),
        toggle(filters, "sortsAlphabetically", "Sort Alphabetically", true, None),
        FilterEntry {
            key: SYNC_SELECTION.to_owned(),
            label: "Sync Selection".to_owned(),
            control: FilterEntryControl::Toggle { on: own_selection.uses_sync_select },
            enabled: true,
            tooltip: Some(SYNC_SELECTION_TOOLTIP.to_owned()),
            operator: Some(OutlinerOperator::SyncSelection),
        },
        toggle(
            filters,
            "scrollsToActive",
            "Scroll to Active",
            true,
            Some("Automatically scroll to the active element when the selection changes elsewhere"),
        ),
        toggle(
            filters,
            "showsModeColumn",
            "Show Mode Column",
            true,
            Some("Show the mode column for mode toggle and activation"),
        ),
        heading("Search"),
        search_entry(EXACT_MATCH, "Exact Match"),
        search_entry(CASE_SENSITIVE, "Case Sensitive"),
        heading("Filter"),
        toggle(
            filters,
            "showsAllViewLayers",
            "All View Layers",
            true,
            Some("Show everything in all view layers, with the inactive ones closed"),
        ),
        toggle(filters, "showsCollections", "Collections", true, None),
        toggle(filters, SHOWS_OBJECTS, "Objects", true, None),
        FilterEntry {
            key: OBJECT_STATE.to_owned(),
            label: "Object State".to_owned(),
            control: FilterEntryControl::Choice {
                chosen: object_state.clone(),
                options: OBJECT_STATES
                    .iter()
                    .map(|state| ChoiceOption {
                        identifier: (*state).to_owned(),
                        label: (*state).to_owned(),
                        icon: None,
                        tooltip: None,
                        arrives: None,
                    })
                    .collect(),
            },
            enabled: objects,
            tooltip: None,
            operator: None,
        },
        toggle(filters, "invertsState", "Invert", objects && object_state != "All", None),
        toggle(filters, "showsObjectContents", "Object Contents", objects, None),
        toggle(filters, "showsObjectChildren", "Object Children", objects, None),
        toggle(filters, "showsMeshes", "Meshes", objects, None),
        toggle(filters, "showsLights", "Lights", objects, None),
        toggle(filters, "showsCameras", "Cameras", objects, None),
        toggle(filters, "showsEmpties", "Empties", objects, None),
    ];

    if !engine.data_block_rows(DataBlockKind::Curve).is_empty() {
        entries.push(toggle(filters, "showsOthers", "Others", objects, None));
    }

    entries
}
