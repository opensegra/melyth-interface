use crate::hosted_engine::engine_of;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::operator_connection::OperatorId;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_interface::outliner::outliner_context_menu::OutlinerPopup;
use std::collections::BTreeMap;

use melyth_action_values::rigging::property_catalogue::struct_definition;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_outliner::melyth_outliner_snapshot::{
    apply_outliner_operator_for_view, outliner_popup_content, outliner_snapshot_in_view,
};
use melyth_interface::outliner::outliner_data_block_kinds::every_kind_words;
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::outliner::outliner_property_cell::{named_path_steps, path_segments};
use melyth_interface::outliner::outliner_row_targets::RowTarget;
use melyth_interface::outliner::outliner_row_targets::parse_row_target;
use melyth_interface::outliner::outliner_row_value::{RowValueShown, ValueColumn};
use melyth_interface::outliner::outliner_snapshot::{OVERRIDE_FORM_HIERARCHIES, OutlinerRowKind, OutlinerSnapshot};
use melyth_interface::outliner::outliner_view_state::{DATA_API_DISPLAY, LIBRARY_OVERRIDES_DISPLAY, OutlinerViewState};
use melyth_operators::select_core::engine::engine_core::Engine;

const OUTLINER_AREA: &str = "outliner";

fn shown(engine: &mut Engine, state: &OutlinerViewState) -> OutlinerSnapshot {
    outliner_snapshot_in_view(&engine.published_snapshot(), state, OUTLINER_AREA)
}

fn opened(display: &str, open: &[&str]) -> OutlinerViewState {
    let mut state = OutlinerViewState::showing(display);
    let mut open_state = BTreeMap::new();

    for row in open {
        open_state.insert((*row).to_owned(), true);
    }

    state.open_state = open_state;

    state
}

#[test]
fn the_library_overrides_display_draws_both_forms_and_names_no_arrival() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let mut state = OutlinerViewState::showing(LIBRARY_OVERRIDES_DISPLAY);
    let properties = shown(&mut engine, &state);

    assert_eq!(properties.display.arrives, None, "the mode is drawn, so it no longer says it arrives");
    assert_eq!(properties.columns.value_column, ValueColumn::PropertyCell);
    assert!(properties.columns.shows_warning, "the Properties form keeps the warning column");
    assert_eq!(properties.header.override_form.as_deref(), Some("PROPERTIES"));
    assert!(
        properties.filter_entries.iter().any(|entry| entry.key == "showsSystemOverrides"),
        "the Properties form filters the system overrides out, as the reference does"
    );

    state.override_form = OVERRIDE_FORM_HIERARCHIES.to_owned();

    let hierarchies = shown(&mut engine, &state);

    assert_eq!(hierarchies.columns.value_column, ValueColumn::EditableToggle);
    assert!(!hierarchies.columns.shows_warning);
    assert!(
        hierarchies.rows.iter().any(|row| row.kind == OutlinerRowKind::FileRoot),
        "the Hierarchies form starts at Current File, as the reference does"
    );
}

#[test]
fn the_data_api_display_walks_from_a_data_block_to_a_property_that_carries_its_value() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let roots = shown(&mut engine, &OutlinerViewState::showing(DATA_API_DISPLAY));

    assert_eq!(roots.display.arrives, None);
    assert!(roots.rows.iter().any(|row| row.id == "rna:objects"), "the walk starts at the data-block collections");

    let listing = shown(&mut engine, &opened(DATA_API_DISPLAY, &["rna:objects"]));
    let block = listing
        .rows
        .iter()
        .find(|row| row.depth == 1 && row.kind == OutlinerRowKind::RnaStruct)
        .unwrap_or_else(|| panic!("the factory scene has an object"));
    let block_id = block.id.clone();
    let walked = shown(&mut engine, &opened(DATA_API_DISPLAY, &["rna:objects", &block_id]));
    let location = walked
        .rows
        .iter()
        .find(|row| row.id == format!("{block_id}.location"))
        .unwrap_or_else(|| panic!("the object's Location property"));
    let value_cell = location.value.as_ref().unwrap_or_else(|| panic!("the property's value cell"));

    assert_eq!(location.kind, OutlinerRowKind::RnaProperty);
    assert!(location.has_children, "a three-number property opens into its elements");
    assert!(matches!(&value_cell.shown, RowValueShown::Typed { .. }), "the cell reads the live property");
    assert!(value_cell.settable, "the factory object's location is editable from the Data API view");
}

#[test]
fn the_data_api_display_opens_an_array_property_into_its_elements() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let listing = shown(&mut engine, &opened(DATA_API_DISPLAY, &["rna:objects"]));
    let block = listing
        .rows
        .iter()
        .find(|row| row.depth == 1 && row.kind == OutlinerRowKind::RnaStruct)
        .unwrap_or_else(|| panic!("the factory scene has an object"));
    let block_id = block.id.clone();
    let location = format!("{block_id}.location");
    let walked = shown(&mut engine, &opened(DATA_API_DISPLAY, &["rna:objects", &block_id, &location]));
    let elements: Vec<&str> = walked
        .rows
        .iter()
        .filter(|row| row.kind == OutlinerRowKind::RnaArrayElement)
        .map(|row| row.name.as_str())
        .collect();

    assert_eq!(elements, vec!["X", "Y", "Z"], "the reference names a three-number property's elements X, Y and Z");
}

#[test]
fn a_row_id_names_the_library_the_override_and_the_overridden_property_it_stands_for() {
    assert_eq!(parse_row_target("library.7"), RowTarget::Library(7));
    assert_eq!(
        parse_row_target("overridegroup.object/override.object.3"),
        RowTarget::OverrideBase(DataBlockKey { kind: DataBlockKind::Object, id: 3 })
    );
    assert_eq!(
        parse_row_target("override.object.3/overrideprop.object.3.2"),
        RowTarget::OverrideProperty { block: DataBlockKey { kind: DataBlockKind::Object, id: 3 }, index: 2 }
    );
    assert_eq!(parse_row_target("override.object.3/overridepath.object.3.2"), RowTarget::PathLabel);

    let rna_row = parse_row_target("rna:objects[\"Cube\"].location");

    assert_eq!(rna_row, RowTarget::Rna("objects[\"Cube\"].location".to_owned()));
}

#[test]
fn every_data_block_kind_word_names_a_struct_the_property_catalogue_knows() {
    for words in every_kind_words() {
        assert!(
            struct_definition(words.owner_struct).is_some(),
            "{} names the struct {}, which the catalogue must define",
            words.kind,
            words.owner_struct
        );
        assert!(!words.plural_title.is_empty());
        assert!(!words.icon.is_empty());
    }
}

#[test]
fn an_overridden_property_path_splits_into_the_steps_the_reference_names() {
    assert_eq!(path_segments("location"), vec!["location".to_owned()]);
    assert_eq!(
        path_segments("modifiers[\"Subdivision\"].levels"),
        vec!["modifiers".to_owned(), "[\"Subdivision\"]".to_owned(), "levels".to_owned()]
    );

    let steps = named_path_steps(DataBlockKind::Object, "modifiers[\"Subdivision\"].levels");
    let names: Vec<&str> = steps.iter().map(|step| step.name.as_str()).collect();

    assert_eq!(steps.first().map(|step| step.owner_struct.as_str()), Some("Object"));
    assert_eq!(names.get(1), Some(&"Subdivision"), "a collection item is named by its own key");
    assert_eq!(names.len(), 3);
}

#[test]
fn the_data_api_rows_add_and_remove_a_driver_as_the_menu_does() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let state = opened(DATA_API_DISPLAY, &["rna:objects"]);
    let listing = shown(engine_of(&mut melyth), &state);
    let block = listing
        .rows
        .iter()
        .find(|row| row.depth == 1 && row.kind == OutlinerRowKind::RnaStruct)
        .unwrap_or_else(|| panic!("the factory scene has an object"));
    let row = format!("{}.location", block.id);
    let added = OutlinerOperator::MenuPick {
        operation: OperatorId::OUTLINER_DRIVERS_ADD_SELECTED.idname().to_owned(),
        row: Some(row.clone()),
    };
    let removed = OutlinerOperator::MenuPick {
        operation: OperatorId::OUTLINER_DRIVERS_DELETE_SELECTED.idname().to_owned(),
        row: Some(row),
    };

    assert!(
        apply_outliner_operator_for_view(&mut melyth, added.clone(), &state, OUTLINER_AREA).needs_refresh(),
        "Add Drivers for Selected drives the property the Data API row stands for"
    );
    assert!(
        apply_outliner_operator_for_view(&mut melyth, removed.clone(), &state, OUTLINER_AREA).needs_refresh(),
        "Delete Drivers for Selected takes the driver away again"
    );
}

fn menu_labels(engine: &mut Engine, popup: &OutlinerPopup) -> Vec<String> {
    let menu = outliner_popup_content(&engine.published_snapshot(), popup).unwrap_or_else(|| panic!("{popup:?}"));

    menu.rows.iter().map(|row| row.label.clone()).collect()
}

#[test]
fn a_library_root_offers_delete_and_reload_and_says_where_relocate_arrives() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let menu = outliner_popup_content(
        &engine.published_snapshot(),
        &OutlinerPopup::of_menu("OUTLINER_MT_lib", Some("library.1")),
    )
    .unwrap_or_else(|| panic!("the library menu"));
    let relocate = menu.rows.iter().find(|row| row.label == "Relocate").unwrap_or_else(|| panic!("the Relocate row"));

    assert_eq!(
        menu_labels(&mut engine, &OutlinerPopup::of_menu("OUTLINER_MT_lib", Some("library.1"))),
        vec!["Delete".to_owned(), "Relocate".to_owned(), "Reload".to_owned()]
    );
    assert_eq!(
        relocate.arrives.as_deref(),
        Some("#1954"),
        "picking a new path needs the file browser, so the row says so"
    );
    assert!(!relocate.enabled);
}

#[test]
fn an_override_row_offers_make_reset_clear_and_troubleshoot_as_the_reference_does() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let menu = outliner_popup_content(
        &engine.published_snapshot(),
        &OutlinerPopup::of_menu("OUTLINER_MT_liboverride", Some("override.object.1")),
    )
    .unwrap_or_else(|| panic!("the library override menu"));
    let labels: Vec<&str> = menu.rows.iter().map(|row| row.label.as_str()).collect();
    let make = menu.rows.iter().find(|row| row.label == "Make").unwrap_or_else(|| panic!("the Make submenu"));
    let inside: Vec<&str> = make.submenu.iter().map(|row| row.label.as_str()).collect();

    assert_eq!(labels, vec!["Make", "Reset", "Clear", "Troubleshoot"]);
    assert_eq!(inside, vec!["Selected", "Content", "Selected & Content"]);
    assert!(
        inside.iter().all(|_| make.submenu.first().is_none_or(|row| row.arrives.is_none())),
        "the override operations are wired, so no row names an arrival"
    );
}

#[test]
fn an_overridden_property_row_offers_remove() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let labels = menu_labels(
        &mut engine,
        &OutlinerPopup::of_menu("OUTLINER_MT_liboverride_property", Some("overrideprop.object.1.0")),
    );

    assert_eq!(labels.first().map(String::as_str), Some("Remove"));
}
