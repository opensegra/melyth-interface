use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::ffi_editor_snapshots::melyth_text_editors_snapshot::open_text_file;
use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::media_file_actions::applied_media_files;
use crate::ffi_screen::session_recovery::recovered_project_file;
use crate::ffi_viewport_chrome::motion_clip_actions::motion_clip_import_action;
use crate::ffi_viewport_chrome::tool_row_actions::pattern_svg_row_action;
use crate::part_hosts::part_host::AreaCommandRun;
use melyth_action_values::assets::library::data::block_key::DataBlockKey;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::rigging::cache_file_users::CacheFileUser;
use melyth_action_values::rigging::preferences::defaults::load_ui_by_default;
use melyth_actions::actions_library::library_action::LibraryAction;
use melyth_actions::data::{DataAction, FileAction};
use melyth_actions::operator_ids::Action;
use melyth_actions::pipeline::PipelineAction;
use melyth_engine_session::active_part_request::ActivePartRequest;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::region::melyth_region_file_open::FileOpenTarget;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::view_state::file_format_settings::FileFormatSettings;
use melyth_interface::view_state::file_select_operation::{
    FileSelectFormat, FileSelectOperation, FileSelectProperties, FileSelectReply, FileSelectRequest, PROJECT_EXTENSION,
};
use melyth_interface::view_state::media_file_operation::MediaFileOperation;
use melyth_interface::view_state::screen_entry::ScreenEntry;

const PATH_SEPARATOR: char = '/';
const PROJECT_FOLDER_PREFIX: &str = "//";

fn started_request(melyth: &mut MelythEngine, operation: FileSelectOperation) -> FileSelectRequest {
    let mut request = FileSelectRequest::of_operation(operation);

    request.frame_range =
        melyth.engine.published_snapshot().scene_timing().map(|timing| (timing.frame_start, timing.frame_end));

    let Some(document) = melyth.engine.document_path() else { return request };

    request.directory = document.parent().map(|parent| parent.display().to_string());

    let stem = document.file_stem().map(|stem| stem.to_string_lossy().into_owned());

    if let (true, Some(stem), Some(extension)) =
        (request.operation.saves(), stem, request.operation.extensions().first().cloned())
    {
        request.filename = format!("{stem}.{extension}");
    }

    request
}

pub fn asked_file_select(melyth: &mut MelythEngine, operator: OperatorId, choice: &OperatorChoice) -> bool {
    if let Some(media) = MediaFileOperation::of_operator(operator, choice) {
        asked_file_select_of(melyth, FileSelectOperation::Media(media));

        return true;
    }
    if choice.free_text().is_some() {
        return false;
    }

    let Some(operation) = FileSelectOperation::of_operator(operator) else { return false };

    melyth.file_select_wanted = Some(started_request(melyth, operation));

    true
}

pub fn asked_file_select_of(melyth: &mut MelythEngine, operation: FileSelectOperation) {
    melyth.file_select_wanted = Some(started_request(melyth, operation));
}

pub fn asked_file_select_near(melyth: &mut MelythEngine, operation: FileSelectOperation, filepath: &str) {
    let mut request = started_request(melyth, operation);
    let (folder, filename) = library_place(melyth.engine.document_path(), filepath);

    request.directory = folder.or(request.directory);

    if request.operation.saves() && !filename.is_empty() {
        request.filename = filename;
    }

    melyth.file_select_wanted = Some(request);
}

pub fn located_path(document: Option<&Path>, filepath: &str) -> PathBuf {
    let project_folder = document.and_then(Path::parent);

    match (filepath.strip_prefix(PROJECT_FOLDER_PREFIX), project_folder) {
        (Some(inside), Some(folder)) => folder.join(inside),
        (Some(inside), None) => PathBuf::from(inside),
        (None, _) => PathBuf::from(filepath),
    }
}

pub fn library_place(document: Option<&Path>, filepath: &str) -> (Option<String>, String) {
    let located = located_path(document, filepath);
    let folder = located.parent().filter(|folder| folder.is_absolute()).map(|folder| folder.display().to_string());
    let name = located.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_default();

    (folder, name)
}

pub fn asked_library_relocate(melyth: &mut MelythEngine, library: String, filepath: &str) {
    let mut request = started_request(melyth, FileSelectOperation::RelocateLibrary { library });
    let (folder, filename) = library_place(melyth.engine.document_path(), filepath);

    request.directory = folder.or(request.directory);
    request.filename = filename;
    melyth.file_select_wanted = Some(request);
}

pub fn asked_linked_block_relocate(melyth: &mut MelythEngine, target: DataBlockKey, filepath: &str) {
    let mut request = started_request(melyth, FileSelectOperation::RelocateLinkedBlock { target });
    let library = located_path(melyth.engine.document_path(), filepath);

    if library.is_absolute() {
        request.directory = Some(library.display().to_string());
    }

    melyth.file_select_wanted = Some(request);
}

pub fn begun_file_select(
    entry: &mut ScreenEntry,
    request: FileSelectRequest,
    used_formats: &HashMap<&'static str, FileFormatSettings>,
) -> bool {
    let Some(workspace) = entry.screen.shown_workspace().map(str::to_owned) else { return false };
    let Some(area) =
        entry.screen.every_shown_area_mut().find(|area| area.typed_region::<FileBrowserRegion>().is_some())
    else {
        return false;
    };

    area.show_region(RegionType::Execute, true);
    area.show_region(RegionType::ToolProps, request.operation.shows_operator_properties());
    area.read_revision = None;

    let state = entry.hosts.file_browser(&(workspace, area.id));

    state.begin_file_select(request);

    let used = state.format_settings.as_ref().and_then(|settings| used_formats.get(settings.form_id()));

    if let Some(used) = used {
        state.show_format_settings(Some(used.clone()));
    }

    true
}

pub fn finished_file_select(run: &mut AreaCommandRun<'_>, paths: Vec<String>) {
    let state = run.hosts.file_browser(run.key);
    let Some(operation) = state.select_operation.clone() else { return };

    let properties = state.select_properties;

    if let FileSelectOperation::Media(media) = &operation {
        let performed = applied_media_files(run.melyth, media, &paths, properties.relative_path);
        let applied = performed.is_ok();
        let created = performed.unwrap_or_else(|error| {
            run.hosts.info_log.record(InfoReportKind::Error, &error.to_string());

            Vec::new()
        });

        run.hosts.file_select_reply = Some(FileSelectReply::Executed { operation, paths, applied, created });

        return;
    }

    let applied = match state.format_settings.clone() {
        Some(settings) => {
            run.melyth.used_file_formats.insert(settings.form_id(), settings.clone());

            format_action(settings, &paths).is_some_and(|action| applied_action(run.melyth, action))
        }
        None => applied_file_select(run.melyth, &operation, &paths, properties),
    };

    run.hosts.file_select_reply = Some(FileSelectReply::Executed { operation, paths, applied, created: Vec::new() });
}

pub fn cancelled_file_select(run: &mut AreaCommandRun<'_>) {
    if run.hosts.file_browser(run.key).select_operation.is_some() {
        run.hosts.file_select_reply = Some(FileSelectReply::Cancelled);
    }
}

pub fn library_parts(paths: &[String]) -> (Option<String>, Option<String>, Vec<String>) {
    let split: Vec<(&str, &str)> = paths.iter().filter_map(|path| path.rsplit_once(PATH_SEPARATOR)).collect();
    let directory = split.first().map(|(directory, _)| format!("{directory}{PATH_SEPARATOR}"));
    let names: Vec<String> = split.iter().map(|(_, name)| (*name).to_owned()).collect();

    (directory, names.first().cloned(), names)
}

fn library_action(
    operation: &FileSelectOperation,
    paths: &[String],
    properties: FileSelectProperties,
) -> Option<Action> {
    let (directory, filename, files) = library_parts(paths);
    let filepath = paths.first().cloned();

    match operation {
        FileSelectOperation::Link => Some(Action::Library(LibraryAction::Link {
            pack: None,
            filepath,
            directory,
            filename,
            files: Some(files),
            relative_path: Some(properties.relative_path),
            autoselect: Some(properties.select),
            active_collection: Some(properties.active_collection),
            instance_collections: Some(properties.instance_collections),
            instance_object_data: Some(properties.instance_object_data),
        })),
        FileSelectOperation::Append => Some(Action::Library(LibraryAction::Append {
            filepath,
            directory,
            filename,
            files: Some(files),
            relative_path: None,
            autoselect: Some(properties.select),
            active_collection: Some(properties.active_collection),
            instance_collections: Some(properties.instance_collections),
            instance_object_data: Some(properties.instance_object_data),
            set_fake: Some(properties.fake_user),
            use_recursive: Some(properties.localize_all),
            do_reuse_local_id: None,
            clear_asset_data: None,
        })),
        FileSelectOperation::RelocateLibrary { library } => Some(Action::Library(LibraryAction::LibRelocate {
            library: library.clone(),
            filepath,
            directory,
            filename,
            files: Some(files),
            relative_path: Some(properties.relative_path),
        })),
        FileSelectOperation::RelocateLinkedBlock { target } => Some(Action::Library(LibraryAction::IdLinkedRelocate {
            target: *target,
            filepath,
            directory,
            filename,
            files: Some(files),
            relative_path: Some(properties.relative_path),
        })),
        _ => None,
    }
}

fn format_action(settings: FileFormatSettings, paths: &[String]) -> Option<Action> {
    let path = PathBuf::from(paths.first()?);
    let paths: Vec<PathBuf> = paths.iter().map(PathBuf::from).collect();
    let file_action = match settings {
        FileFormatSettings::ImportObj(settings) => FileAction::ImportObj { paths, settings },
        FileFormatSettings::ExportObj(settings) => FileAction::ExportObj { path, settings },
        FileFormatSettings::ImportStl(settings) => FileAction::ImportStl { paths, settings },
        FileFormatSettings::ExportStl(settings) => FileAction::ExportStl { path, settings },
        FileFormatSettings::ImportPly(settings) => FileAction::ImportPly { paths, settings },
        FileFormatSettings::ExportPly(settings) => FileAction::ExportPly { path, settings },
        FileFormatSettings::ImportGltf(settings) => FileAction::ImportGltf { paths, settings },
        FileFormatSettings::ExportGltf(settings) => FileAction::ExportGltf { path, settings },
        FileFormatSettings::ImportFbx(settings) => FileAction::ImportFbx { paths, settings },
        FileFormatSettings::ImportFbxLegacy(settings) => FileAction::ImportFbxLegacy { paths, settings },
        FileFormatSettings::ExportFbx(settings) => FileAction::ExportFbx { path, settings },
        FileFormatSettings::ImportUsd(settings) => FileAction::ImportUsd { paths, settings },
        FileFormatSettings::ExportUsd(settings) => FileAction::ExportUsd { path, settings },
        FileFormatSettings::ImportAlembic(settings) => FileAction::ImportAlembic { paths, settings },
        FileFormatSettings::ExportAlembic(settings) => FileAction::ExportAlembic { path, settings },
        FileFormatSettings::ImportMotionCapture(settings) => FileAction::ImportMotionCapture { path, settings },
        FileFormatSettings::ExportMotionCapture(settings) => FileAction::ExportMotionCapture { path, settings },
    };

    Some(Action::File(file_action))
}

pub fn file_select_action(
    operation: &FileSelectOperation,
    paths: &[String],
    properties: FileSelectProperties,
) -> Option<Action> {
    let first = paths.first().map(PathBuf::from)?;

    match operation {
        FileSelectOperation::SaveProjectAs => Some(Action::File(FileAction::Save { path: first })),
        FileSelectOperation::SaveProjectCopy => Some(Action::File(FileAction::SaveCopy { path: first })),
        FileSelectOperation::ImportReferences => {
            Some(Action::Pipeline(PipelineAction::Import { paths: paths.iter().map(PathBuf::from).collect() }))
        }
        FileSelectOperation::Import(FileSelectFormat::Svg) => {
            Some(Action::File(FileAction::ImportSvg { paths: paths.iter().map(PathBuf::from).collect() }))
        }
        FileSelectOperation::Import(_) | FileSelectOperation::Export(_) => {
            format_action(FileFormatSettings::of_operation(operation)?, paths)
        }
        FileSelectOperation::Link
        | FileSelectOperation::Append
        | FileSelectOperation::RelocateLibrary { .. }
        | FileSelectOperation::RelocateLinkedBlock { .. } => library_action(operation, paths, properties),
        FileSelectOperation::OpenProject
        | FileSelectOperation::RecoverAutoSave
        | FileSelectOperation::OpenText
        | FileSelectOperation::OpenCacheFile(_)
        | FileSelectOperation::ImportMotionClip
        | FileSelectOperation::DanceMusic
        | FileSelectOperation::ExportPatternSvg
        | FileSelectOperation::SaveScreenshot
        | FileSelectOperation::Media(_) => None,
    }
}

pub fn applied_action(melyth: &mut MelythEngine, action: Action) -> bool {
    let applied = melyth.engine.apply_action(action).is_ok();

    if applied {
        melyth.note_unpublished_change();
    }

    applied
}

fn applied_cache_file_open(melyth: &mut MelythEngine, target: FileOpenTarget, path: PathBuf) -> bool {
    let action = match target {
        FileOpenTarget::OpenCacheFile { part, modifier } => Action::Data(DataAction::OpenCacheFile {
            path,
            user: CacheFileUser::Modifier { part, modifier },
            relative_path: false,
        }),
        FileOpenTarget::AddCacheFileLayer { cache_file } => {
            Action::Data(DataAction::AddCacheFileLayer { cache_file, path, relative_path: false })
        }
    };

    applied_action(melyth, action)
}

pub fn opened_project_file(melyth: &mut MelythEngine, path: PathBuf) -> bool {
    let action = match path.extension().is_some_and(|extension| extension == PROJECT_EXTENSION) {
        true => FileAction::Open { path, load_ui: load_ui_by_default() },
        false => FileAction::OpenBlendAsProject { path },
    };

    applied_action(melyth, Action::File(action))
}

fn applied_text_file_open(melyth: &mut MelythEngine, filepath: String) -> bool {
    let applied = open_text_file(melyth, filepath);

    if applied {
        melyth.note_unpublished_change();
    }

    applied
}

pub fn applied_file_select(
    melyth: &mut MelythEngine,
    operation: &FileSelectOperation,
    paths: &[String],
    properties: FileSelectProperties,
) -> bool {
    let Some(first) = paths.first() else { return false };

    match operation {
        FileSelectOperation::OpenProject => opened_project_file(melyth, PathBuf::from(first)),
        FileSelectOperation::RecoverAutoSave => recovered_project_file(melyth, PathBuf::from(first)),
        FileSelectOperation::OpenText => applied_text_file_open(melyth, first.clone()),
        FileSelectOperation::ImportMotionClip => applied_action(melyth, motion_clip_import_action(first)),
        FileSelectOperation::DanceMusic => melyth
            .engine
            .action_on_active_part(ActivePartRequest::SyncDanceToMusic { music_path: first.clone() })
            .is_some_and(|action| applied_action(melyth, action)),
        FileSelectOperation::ExportPatternSvg => applied_action(melyth, pattern_svg_row_action(PathBuf::from(first))),
        FileSelectOperation::OpenCacheFile(request) => {
            applied_cache_file_open(melyth, request.target.clone(), PathBuf::from(first))
        }
        _ => file_select_action(operation, paths, properties).is_some_and(|action| applied_action(melyth, action)),
    }
}
