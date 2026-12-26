use std::path::{Path, PathBuf};

use melyth_actions::actions_library::library_action::LibraryAction;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::data::FileAction;
use melyth_actions::data::file_actions::image_open_settings::ImageOpenSettings;
use melyth_actions::operator_ids::Action;
use melyth_hosting::ffi_screen::file_select_actions::{file_select_action, library_place};
use melyth_hosting::ffi_screen::media_file_actions::media_file_action;
use melyth_interface::view_state::file_select_operation::{
    FileSelectFormat, FileSelectOperation, FileSelectProperties,
};
use melyth_interface::view_state::media_file_operation::MediaFileOperation;

fn paths(listed: &[&str]) -> Vec<String> {
    listed.iter().map(|path| (*path).to_owned()).collect()
}

#[test]
fn save_as_import_and_export_run_the_typed_file_actions_with_the_chosen_paths() {
    let properties = FileSelectProperties::default();

    assert_eq!(
        file_select_action(&FileSelectOperation::SaveProjectAs, &paths(&["/work/scene.melyth"]), properties),
        Some(Action::File(FileAction::Save { path: PathBuf::from("/work/scene.melyth") }))
    );
    assert_eq!(
        file_select_action(
            &FileSelectOperation::Import(FileSelectFormat::Obj),
            &paths(&["/work/a.obj", "/work/b.obj"]),
            properties
        ),
        Some(Action::File(FileAction::ImportObj {
            paths: vec![PathBuf::from("/work/a.obj"), PathBuf::from("/work/b.obj")],
            settings: Default::default(),
        }))
    );
    assert_eq!(
        file_select_action(
            &FileSelectOperation::Export(FileSelectFormat::Stl),
            &paths(&["/work/part.stl"]),
            properties
        ),
        Some(Action::File(FileAction::ExportStl {
            path: PathBuf::from("/work/part.stl"),
            settings: Default::default()
        }))
    );
}

#[test]
fn link_and_append_carry_the_library_folder_the_chosen_blocks_and_the_operator_panel_flags() {
    let chosen = paths(&["/work/props.melyth/Object/Cube", "/work/props.melyth/Object/Sphere"]);
    let linking = FileSelectProperties::of_operation(&FileSelectOperation::Link);
    let appending =
        FileSelectProperties { fake_user: true, ..FileSelectProperties::of_operation(&FileSelectOperation::Append) };

    assert_eq!(
        file_select_action(&FileSelectOperation::Link, &chosen, linking),
        Some(Action::Library(LibraryAction::Link {
            pack: None,
            filepath: Some("/work/props.melyth/Object/Cube".to_owned()),
            directory: Some("/work/props.melyth/Object/".to_owned()),
            filename: Some("Cube".to_owned()),
            files: Some(vec!["Cube".to_owned(), "Sphere".to_owned()]),
            relative_path: Some(true),
            autoselect: Some(true),
            active_collection: Some(true),
            instance_collections: Some(true),
            instance_object_data: Some(true),
        }))
    );
    assert_eq!(
        file_select_action(&FileSelectOperation::Append, &chosen, appending),
        Some(Action::Library(LibraryAction::Append {
            filepath: Some("/work/props.melyth/Object/Cube".to_owned()),
            directory: Some("/work/props.melyth/Object/".to_owned()),
            filename: Some("Cube".to_owned()),
            files: Some(vec!["Cube".to_owned(), "Sphere".to_owned()]),
            relative_path: None,
            autoselect: Some(true),
            active_collection: Some(true),
            instance_collections: Some(false),
            instance_object_data: Some(true),
            set_fake: Some(true),
            use_recursive: Some(true),
            do_reuse_local_id: None,
            clear_asset_data: None,
        }))
    );
}

#[test]
fn an_empty_choice_or_an_open_runs_no_built_action() {
    let properties = FileSelectProperties::default();

    assert_eq!(file_select_action(&FileSelectOperation::SaveProjectAs, &[], properties), None);
    assert_eq!(file_select_action(&FileSelectOperation::OpenProject, &paths(&["/work/a.blend"]), properties), None);
    assert_eq!(file_select_action(&FileSelectOperation::OpenText, &paths(&["/work/a.py"]), properties), None);
}

#[test]
fn relocating_a_library_starts_in_its_folder_and_names_the_library() {
    let project = Path::new("/work/shots/shot.melyth");
    let relocating = FileSelectOperation::RelocateLibrary { library: "props.melyth".to_owned() };

    assert_eq!(
        library_place(Some(project), "//props.melyth"),
        (Some("/work/shots".to_owned()), "props.melyth".to_owned())
    );
    assert_eq!(
        library_place(Some(project), "/library/props.melyth"),
        (Some("/library".to_owned()), "props.melyth".to_owned())
    );
    assert_eq!(library_place(None, "//props.melyth"), (None, "props.melyth".to_owned()));
    assert_eq!(
        file_select_action(&relocating, &paths(&["/library/new.melyth"]), FileSelectProperties::default()),
        Some(Action::Library(LibraryAction::LibRelocate {
            library: "props.melyth".to_owned(),
            filepath: Some("/library/new.melyth".to_owned()),
            directory: Some("/library/".to_owned()),
            filename: Some("new.melyth".to_owned()),
            files: Some(vec!["new.melyth".to_owned()]),
            relative_path: Some(true),
        }))
    );
}

#[test]
fn every_chosen_image_opens_in_one_action() {
    for chosen in [&["/work/a.png"][..], &["/work/a.png", "/work/b.png"][..]] {
        assert_eq!(
            media_file_action(&MediaFileOperation::OpenImages, &paths(chosen), true),
            Some(Action::File(FileAction::OpenImage {
                paths: chosen.iter().map(PathBuf::from).collect(),
                settings: ImageOpenSettings::default(),
            }))
        );
    }

    assert_eq!(media_file_action(&MediaFileOperation::OpenImages, &[], true), None);
}

#[test]
fn changing_a_strip_path_names_the_folder_and_every_file() {
    assert_eq!(
        media_file_action(&MediaFileOperation::ChangeStripPath, &paths(&["/work/1.png", "/work/2.png"]), true),
        Some(Action::Sequencer(SequencerAction::ChangePath {
            filepath: Some("/work/1.png".to_owned()),
            directory: Some("/work/".to_owned()),
            files: Some(vec!["1.png".to_owned(), "2.png".to_owned()]),
            use_placeholders: None,
            relative_path: Some(true),
        }))
    );
}

#[test]
fn several_movies_are_added_by_one_action() {
    let chosen = paths(&["/work/1.mov", "/work/2.mov"]);

    let Some(Action::Sequencer(SequencerAction::MovieStripAdd { directory, files, relative_path, .. })) =
        media_file_action(&MediaFileOperation::AddMovieStrip, &chosen, false)
    else {
        panic!("two movies give one movie strip action");
    };

    assert_eq!(directory.as_deref(), Some("/work/"));
    assert_eq!(files, Some(vec!["1.mov".to_owned(), "2.mov".to_owned()]));
    assert_eq!(relative_path, Some(false));
}

#[test]
fn saving_an_image_copy_keeps_the_image_and_the_copy_choice() {
    let saving = MediaFileOperation::SaveImageAs { image: 7, copy: true };

    assert_eq!(
        media_file_action(&saving, &paths(&["/work/copy.png"]), true),
        Some(Action::File(FileAction::SaveImageAs { image: 7, path: "/work/copy.png".to_owned(), copy: true }))
    );
}
