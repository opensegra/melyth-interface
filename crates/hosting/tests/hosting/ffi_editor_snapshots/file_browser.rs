use melyth_application::engine_connection::connect_application_engine;
use std::collections::BTreeSet;
use std::path::PathBuf;

use melyth_action_values::asset_catalog::data_block::AssetDataBlock;
use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_application::action_composition::apply_action;
use melyth_actions::actions_asset::asset_action::AssetAction;
use melyth_actions::actions_library::library_action::LibraryAction;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::file_browser_view::file_browser_settings::FileBrowserSettings;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::data_browsers::file_browser_commands::{ASSETS_ONLY_PATH, FileBrowserCommand};
use melyth_interface::data_browsers::file_browser_snapshot::FileBrowserSnapshot;
use melyth_interface::data_browsers::melyth_file_browser_snapshot::{
    apply_file_browser_command, file_browser_snapshot,
};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::RegionCommand;
use melyth_interface::view_state::file_browser_view_state::FileBrowserViewState;
use melyth_interface::view_state::melyth_file_select::FileSelectState;
use melyth_io_formats::project_core::project_package::read_project_package::remove_project_package;
use melyth_io_formats::project_core::project_package::write_staging::write_project_package;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

const OBJECT_CATEGORY_PATH: &str = "file_browser.filter_id.category_object";

fn written_library(name: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("melyth-browse-{name}-{}.melyth", std::process::id()));

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let project = Engine::startup().document.project;

    let _ = remove_project_package(&path);

    write_project_package(&path, &project, &[], 0).unwrap_or_else(|error| panic!("{error}"));

    path
}

fn library_browser(directory: &str) -> FileBrowserViewState {
    let mut state =
        FileBrowserViewState::new(directory, BTreeSet::from(["melyth".to_owned()]), FileBrowserSettings::default());

    state.begin_select(Some(FileSelectState {
        action_title: "Link".to_owned(),
        allows_multiple: true,
        browses_library: true,
        directory: Some(directory.to_owned()),
        ..FileSelectState::default()
    }));

    state
}

fn names(shown: &FileBrowserSnapshot) -> Vec<String> {
    shown.entries.iter().map(|entry| entry.name.clone()).collect()
}

fn at(shown: &FileBrowserSnapshot, name: &str) -> usize {
    shown
        .entries
        .iter()
        .position(|entry| entry.name == name)
        .unwrap_or_else(|| panic!("the listing has no \u{201c}{name}\u{201d}: {:?}", names(shown)))
}

fn opened(state: &mut FileBrowserViewState, name: &str) -> FileBrowserSnapshot {
    let shown = file_browser_snapshot(state);
    let index = at(&shown, name);

    apply_file_browser_command(
        state,
        &RegionCommand::RunOperator { operation: PressedOperation::FileBrowser(FileBrowserCommand::Open { index }) },
    );

    file_browser_snapshot(state)
}

fn flagged(state: &mut FileBrowserViewState, path: &str, flag: bool) {
    apply_file_browser_command(
        state,
        &RegionCommand::SetProperty { field: path.to_owned().into(), value: ShownValue::Flag(flag), gesture: None },
    );
}

#[test]
fn a_library_file_opens_as_its_group_folders_and_a_group_lists_the_blocks_inside_it() {
    let library = written_library("groups");
    let folder = library.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
    let mut state = library_browser(&folder);
    let name = library.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let inside = opened(&mut state, &name);

    assert!(
        inside.browses_library,
        "WM_operator_properties_filesel's FILE_LOADLIB browsing in wm_files_link.cc:485-491 lists a library file's \
         own groups, so the browser is in library-browsing mode"
    );
    assert!(
        names(&inside).contains(&"Object".to_owned()) && names(&inside).contains(&"Collection".to_owned()),
        "filelist_readjob_common.cc:548-571 reads the library's own id groups by their BKE_idtype directory name, \
         so Object and Collection are the rows, not the asset index's entries: {:?}",
        names(&inside)
    );
    assert!(
        inside.entries.iter().all(|entry| entry.is_directory),
        "a group is entered like a folder, so every row of a library file is a directory"
    );

    let blocks = opened(&mut state, "Object");

    assert_eq!(
        names(&blocks),
        vec!["Camera".to_owned(), "Cube".to_owned(), "Light".to_owned()],
        "filelist_readjob_common.cc:548-571 bypasses the asset index when one group is listed, so the rows are every \
         one of the library's own object names, marked as an asset or not"
    );

    let cube = at(&blocks, "Cube");

    assert_eq!(blocks.entries[cube].path, format!("{}/Object/Cube", library.display()));
    assert!(!blocks.entries[cube].is_directory, "a data-block is chosen, not entered");
}

#[test]
fn the_chosen_block_is_the_path_link_reads() {
    let library = written_library("chosen");
    let folder = library.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
    let mut state = library_browser(&folder);
    let name = library.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();

    opened(&mut state, &name);

    let blocks = opened(&mut state, "Collection");
    let chosen = blocks.entries[at(&blocks, "Collection")].path.clone();

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let parts_before = engine.document.project.parts().len();
    let action: Action = Action::Library(LibraryAction::Link {
        filepath: Some(chosen.to_string()),
        directory: None,
        filename: None,
        files: Some(vec!["Collection".to_owned()]),
        relative_path: Some(false),
        autoselect: None,
        active_collection: None,
        instance_collections: None,
        instance_object_data: None,
    });

    apply_action(&mut engine, ActionContext { window: None, source: Source::User }, action)
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        engine.document.project.parts().len(),
        parts_before + 1,
        "wm_files_link.cc:413-530 links a collection as one instance empty, so the path the browser chose is the \
         path Link reads"
    );
    assert_eq!(engine.document.project.libraries().libraries.len(), 1);
}

#[test]
fn hiding_a_data_block_category_drops_its_group_and_assets_only_keeps_the_marked_blocks() {
    let library = written_library("filters");
    let folder = library.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
    let mut state = library_browser(&folder);
    let name = library.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let inside = opened(&mut state, &name);

    assert!(
        inside.filters_data_blocks && !inside.shows_assets_only,
        "space_filebrowser.py:361-394 draws the Advanced Filter panel with the data-block filter on and Assets Only \
         off"
    );
    assert!(
        inside.data_block_filters.iter().any(|filter| filter.identifier == "category_object" && filter.shown),
        "rna_space.cc:4018-4053 names the categories, and each starts shown: {:?}",
        inside.data_block_filters.iter().map(|filter| filter.identifier.clone()).collect::<Vec<String>>()
    );

    flagged(&mut state, OBJECT_CATEGORY_PATH, false);

    let without_objects = file_browser_snapshot(&mut state);

    assert!(
        !names(&without_objects).contains(&"Object".to_owned()),
        "rna_space.cc:4018-4053 hides every id of an unticked category, so the Object group goes with it: {:?}",
        names(&without_objects)
    );

    flagged(&mut state, OBJECT_CATEGORY_PATH, true);
    flagged(&mut state, ASSETS_ONLY_PATH, true);

    let only_assets = file_browser_snapshot(&mut state);

    assert!(
        only_assets.entries.is_empty(),
        "space_filebrowser.py:361-394's Assets Only lists nothing while the library has marked no asset: {:?}",
        names(&only_assets)
    );
}

#[test]
fn an_assets_only_listing_keeps_a_marked_block() {
    let path = std::env::temp_dir().join(format!("melyth-browse-marked-{}.melyth", std::process::id()));

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut source = Engine::startup();
    let cube = source.document.project.parts().iter().find(|part| part.name == "Cube").map_or(0, |part| part.id.0);
    let block = AssetDataBlock { id_type: AssetIdType::Object, id: cube };
    let marked: Action = Action::Asset(AssetAction::MarkAsAsset { data_blocks: vec![block] });

    apply_action(&mut source, ActionContext { window: None, source: Source::User }, marked)
        .unwrap_or_else(|error| panic!("{error}"));

    let _ = remove_project_package(&path);

    write_project_package(&path, &source.document.project, &[], 0).unwrap_or_else(|error| panic!("{error}"));

    let folder = path.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
    let mut state = library_browser(&folder);
    let name = path.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();

    opened(&mut state, &name);
    flagged(&mut state, ASSETS_ONLY_PATH, true);

    let groups = file_browser_snapshot(&mut state);

    assert_eq!(
        names(&groups),
        vec!["Object".to_owned()],
        "an asset-only listing keeps the groups that still hold a marked block and drops the rest: {:?}",
        names(&groups)
    );

    let blocks = opened(&mut state, "Object");

    assert_eq!(names(&blocks), vec!["Cube".to_owned()], "the marked Cube is the one block Assets Only lists");
}

#[test]
fn a_library_browsing_select_lists_library_files_and_folders_only() {
    let library = written_library("filter-files");
    let folder = library.parent().map(|folder| folder.display().to_string()).unwrap_or_default();
    let text = std::env::temp_dir().join(format!("melyth-browse-notes-{}.txt", std::process::id()));

    std::fs::write(&text, "notes").unwrap_or_else(|error| panic!("{error}"));

    let mut state = library_browser(&folder);
    let shown = file_browser_snapshot(&mut state);
    let listed: Vec<String> = names(&shown);
    let library_name = library.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();
    let text_name = text.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();

    assert!(
        listed.contains(&library_name),
        "wm_files_link.cc:485-491 asks for FILE_TYPE_FOLDER | FILE_TYPE_BLENDER | FILE_TYPE_BLENDERLIB, so a library \
         file is listed"
    );
    assert!(
        !listed.contains(&text_name),
        "the same filter leaves out a file that is neither a folder nor a library: {listed:?}"
    );

    let _ = std::fs::remove_file(&text);
}
