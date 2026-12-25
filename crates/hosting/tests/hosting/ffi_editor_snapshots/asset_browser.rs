use melyth_action_values::asset_catalog::data_block::AssetDataBlock;
use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::asset_catalog::data_block::SetDataBlockAssetPayload;
use melyth_action_values::asset_catalog::id::CatalogId;
use melyth_action_values::asset_catalog::library_reference::AssetLibraryReference;
use melyth_action_values::document::command::kinds::Command;
use melyth_actions::actions_asset::asset_action::AssetAction;
use melyth_actions::operator_ids::Action;
use melyth_actions_core::action_performed::performed::Performed;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_assets::asset_catalog_core::catalog_path::CatalogPath;
use melyth_assets::asset_catalog_core::catalog_service::NEW_CATALOG_NAME;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_editor_snapshots::melyth_asset_browser_snapshot::{
    apply_asset_browser_command, shown_asset_browser,
};
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::data_browsers::file_browser_commands::{ASSET_LIBRARY_PATH, FileBrowserCommand};
use melyth_interface::data_browsers::file_browser_snapshot::{BrowserDisplayMode, BrowserKind, FileBrowserSnapshot};
use melyth_interface::data_browsers::melyth_asset_browser_snapshot::AssetBrowserOutcome;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::RegionCommand;
use melyth_interface::view_state::asset_browser_view_state::AssetBrowserViewState;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

use crate::hosted_engine::engine_of;

const LOCAL_LIBRARY: &str = "LOCAL";

fn act(engine: &mut Engine, action: Action) -> Performed {
    apply_action(engine, ActionContext { window: None, source: Source::User }, action.clone())
        .unwrap_or_else(|error| panic!("{action:?}: {error}"))
}

fn cube(engine: &Engine) -> AssetDataBlock {
    let id = engine.document.project.parts().iter().find(|part| part.name == "Cube").map_or(0, |part| part.id.0);

    AssetDataBlock { id_type: AssetIdType::Object, id }
}

fn marked_cube() -> (MelythEngine, AssetDataBlock) {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let block = cube(engine_of(&mut melyth));

    act(engine_of(&mut melyth), Action::Asset(AssetAction::MarkAsAsset { data_blocks: vec![block] }));

    (melyth, block)
}

fn local_browser() -> AssetBrowserViewState {
    AssetBrowserViewState { library: LOCAL_LIBRARY.to_owned(), ..AssetBrowserViewState::new() }
}

fn new_catalogue(engine: &mut Engine, parent_path: Option<&str>, name: &str) -> CatalogId {
    let reply = act(
        engine,
        Action::Asset(AssetAction::NewAssetCatalog {
            library: AssetLibraryReference::Local,
            parent_path: parent_path.map(str::to_owned),
        }),
    );
    let new_path = CatalogPath::from_user_input(
        &parent_path.map_or_else(|| NEW_CATALOG_NAME.to_owned(), |parent| format!("{parent}/{}", NEW_CATALOG_NAME)),
    );
    let catalog_id = engine
        .services
        .asset_system
        .catalog_service(&AssetLibraryReference::Local)
        .find_catalog_by_path(&new_path)
        .map(|found| found.catalog_id)
        .unwrap_or_else(|| panic!("new_asset_catalog adds a catalogue: {reply:?}"));

    act(
        engine,
        Action::Asset(AssetAction::RenameAssetCatalog {
            library: AssetLibraryReference::Local,
            catalog_id: catalog_id.to_string(),
            name: name.to_string(),
        }),
    );

    catalog_id
}

fn props_and_metal(engine: &mut Engine) -> CatalogId {
    new_catalogue(engine, None, "Props");

    new_catalogue(engine, Some("Props"), "Metal")
}

fn put_in_catalogue(engine: &mut Engine, block: AssetDataBlock, catalog_id: CatalogId) {
    let mut metadata =
        engine.document.project.data_block_asset(block).cloned().unwrap_or_else(|| panic!("the cube is an asset"));

    metadata.catalog_id = catalog_id;

    let catalogued = Command::SetDataBlockAsset(SetDataBlockAssetPayload {
        block,
        asset: Some(Box::new(metadata)),
        fake_user: None,
    });

    engine.execute(catalogued, Source::User, None).unwrap_or_else(|error| panic!("the asset is catalogued: {error}"));
}

fn browsed(melyth: &mut MelythEngine, state: &mut AssetBrowserViewState) -> FileBrowserSnapshot {
    shown_asset_browser(&mut melyth.engine, state)
}

fn chosen_catalogue(shown: &FileBrowserSnapshot) -> Option<String> {
    shown.places.first()?.places.iter().find(|place| place.current).map(|place| place.title.clone())
}

#[test]
fn a_librarys_assets_are_tiles_with_their_name_and_type_icon() {
    let (mut melyth, _) = marked_cube();
    let mut state = local_browser();
    let shown = browsed(&mut melyth, &mut state);

    assert_eq!(shown.kind, BrowserKind::Assets);
    assert_eq!(
        shown.display_mode,
        BrowserDisplayMode::Thumbnails,
        "filesel.cc:129 sets display = FILE_IMGDISPLAY for an asset library"
    );
    assert_eq!(
        shown.thumbnail_points, 96.0,
        "filesel.cc:137 gives the asset browser thumbnail_size 96, the 'SMALL' size"
    );
    assert_eq!(shown.entries.len(), 1, "the one asset of the current file is one tile");
    assert_eq!(shown.entries[0].name, "Cube");
    assert_eq!(
        shown.entries[0].icon, "OBJECT_DATA",
        "interface_icons.cc:2112 answers ICON_OBJECT_DATA for ID_OB, so the tile carries the type's icon"
    );
    assert!(shown.unavailable_note.is_none(), "the listing replaces the arrival note");
}

#[test]
fn the_library_chooser_lists_every_usable_library_and_switches_to_the_one_chosen() {
    let (mut melyth, _) = marked_cube();
    let mut state = local_browser();
    let shown = browsed(&mut melyth, &mut state);
    let titles: Vec<&str> = shown.libraries.iter().map(|library| library.title.as_str()).collect();

    assert_eq!(
        titles,
        vec!["All", "Current File", "Essentials"],
        "asset_library_reference_enum.cc:1-185 offers All, Current File, Essentials and one row per Preferences \
         library"
    );
    assert_eq!(shown.library, LOCAL_LIBRARY);
    assert!(shown.library_is_editable, "the current file's library is the one the person can write to");

    let changed = apply_asset_browser_command(
        &mut melyth.engine,
        &mut state,
        &RegionCommand::SetProperty {
            field: ASSET_LIBRARY_PATH.to_owned().into(),
            value: ShownValue::Choice("ESSENTIALS".to_owned()),
            gesture: None,
        },
    );

    assert_eq!(changed, AssetBrowserOutcome::Changed);
    assert_eq!(state.library, "ESSENTIALS");

    let essentials = browsed(&mut melyth, &mut state);

    assert!(
        essentials.entries.iter().all(|entry| entry.name != "Cube"),
        "the chooser switched library, so the current file's asset is gone"
    );
}

#[test]
fn the_catalogue_tree_draws_all_and_unassigned_around_the_librarys_own_catalogues() {
    let (mut melyth, _) = marked_cube();

    props_and_metal(engine_of(&mut melyth));

    let mut state = local_browser();
    let shown = browsed(&mut melyth, &mut state);
    let rows: Vec<(String, usize)> =
        shown.places[0].places.iter().map(|place| (place.title.clone(), place.depth)).collect();

    assert_eq!(
        rows,
        vec![("All".to_owned(), 0), ("* Props".to_owned(), 1), ("* Metal".to_owned(), 2), ("Unassigned".to_owned(), 0)],
        "asset_catalog_tree_view.cc:202-262 puts the catalogue roots under the All item and adds Unassigned last, \
         and build_row marks an unsaved catalogue with a leading asterisk"
    );
    assert_eq!(chosen_catalogue(&shown).as_deref(), Some("All"), "All is the catalogue shown at first");
}

#[test]
fn choosing_a_catalogue_filters_the_tiles_and_takes_its_children_with_it() {
    let (mut melyth, block) = marked_cube();
    let nested = props_and_metal(engine_of(&mut melyth));

    put_in_catalogue(engine_of(&mut melyth), block, nested);

    let mut state = local_browser();
    let shown = browsed(&mut melyth, &mut state);
    let parent = shown.places[0]
        .places
        .iter()
        .find(|place| place.title == "* Props")
        .map(|place| place.path.clone())
        .unwrap_or_else(|| panic!("the tree lists the parent catalogue"));

    assert_eq!(
        apply_asset_browser_command(
            &mut melyth.engine,
            &mut state,
            &RegionCommand::RunOperator {
                operation: PressedOperation::FileBrowser(FileBrowserCommand::GoTo { path: parent.clone() })
            }
        ),
        AssetBrowserOutcome::Changed
    );

    let in_parent = browsed(&mut melyth, &mut state);

    assert_eq!(
        in_parent.entries.len(),
        1,
        "AS_asset_catalog.hh:356-368 counts an asset of a child catalogue as inside its parent"
    );

    assert_eq!(
        apply_asset_browser_command(
            &mut melyth.engine,
            &mut state,
            &RegionCommand::RunOperator {
                operation: PressedOperation::FileBrowser(FileBrowserCommand::GoTo { path: "UNASSIGNED".to_owned() })
            }
        ),
        AssetBrowserOutcome::Changed
    );

    let unassigned = browsed(&mut melyth, &mut state);

    assert!(unassigned.entries.is_empty(), "the asset has a catalogue, so the Unassigned row does not list it");
}

#[test]
fn drawing_the_asset_browser_hands_the_engine_its_active_library_and_asset() {
    let (mut melyth, _) = marked_cube();
    let mut state = local_browser();

    let _ = shown_asset_browser(&mut melyth.engine, &mut state);

    let browser = engine_of(&mut melyth)
        .services
        .asset_system
        .active_asset_browser
        .clone()
        .unwrap_or_else(|| panic!("drawing the Asset Browser records what it has active"));

    assert_eq!(
        browser.library,
        AssetLibraryReference::Local,
        "file_context.cc:75-82 gives asset_library_reference from the browser's own params"
    );
    assert_eq!(browser.asset, None, "no row is active yet, so the reference's context gives no asset pointer");
    assert!(browser.selected_assets.is_empty());

    assert_eq!(
        apply_asset_browser_command(
            &mut melyth.engine,
            &mut state,
            &RegionCommand::RunOperator {
                operation: PressedOperation::FileBrowser(FileBrowserCommand::Select {
                    index: 0,
                    extend: false,
                    fill: false
                })
            }
        ),
        AssetBrowserOutcome::Changed
    );

    let _ = shown_asset_browser(&mut melyth.engine, &mut state);

    let chosen = engine_of(&mut melyth)
        .services
        .asset_system
        .active_asset_browser
        .clone()
        .unwrap_or_else(|| panic!("drawing the Asset Browser records what it has active"));

    assert_eq!(
        chosen.asset.as_ref().map(|asset| asset.name.clone()),
        Some("Cube".to_owned()),
        "file_context.cc:85-92 gives asset from the active row of the file list"
    );
    assert_eq!(
        chosen.active_data_block(),
        Some(cube(engine_of(&mut melyth))),
        "file_context.cc:109-123 gives id from the active row's data-block"
    );
    assert_eq!(chosen.assets_to_act_on().len(), 1);
}
