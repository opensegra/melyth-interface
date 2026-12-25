use std::path::{Path, PathBuf};

use melyth_action_values::rigging::startup_templates::BundledStartupTemplate;
use melyth_actions::data::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::view_state::file_select_operation::{FileSelectOperation, PROJECT_EXTENSION};

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::{applied_action, asked_file_select_of};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProjectSave {
    Saved(PathBuf),
    AskedWhere,
    Failed,
}

fn project_path(melyth: &MelythEngine) -> Option<PathBuf> {
    melyth
        .engine
        .document_path()
        .filter(|path| path.extension().is_some_and(|extension| extension == PROJECT_EXTENSION))
        .map(Path::to_path_buf)
}

fn asked_where(melyth: &mut MelythEngine) -> ProjectSave {
    asked_file_select_of(melyth, FileSelectOperation::SaveProjectAs);

    ProjectSave::AskedWhere
}

pub fn saved_project(melyth: &mut MelythEngine) -> ProjectSave {
    let Some(path) = project_path(melyth) else { return asked_where(melyth) };

    match applied_action(melyth, Action::File(FileAction::Save { path: path.clone() })) {
        true => ProjectSave::Saved(path),
        false => ProjectSave::Failed,
    }
}

pub fn saved_incremental(melyth: &mut MelythEngine) -> ProjectSave {
    let Some(path) = project_path(melyth) else { return asked_where(melyth) };

    if !applied_action(melyth, Action::File(FileAction::SaveIncremental { path })) {
        return ProjectSave::Failed;
    }

    project_path(melyth).map_or(ProjectSave::Failed, ProjectSave::Saved)
}

pub fn started_project_from(
    melyth: &mut MelythEngine,
    startup: Option<PathBuf>,
    template: Option<BundledStartupTemplate>,
) -> bool {
    applied_action(melyth, Action::File(FileAction::NewProject { startup, template, installed_template: None }))
}

pub fn started_installed_template(melyth: &mut MelythEngine, folder_name: String) -> bool {
    let action = FileAction::NewProject { startup: None, template: None, installed_template: Some(folder_name) };

    applied_action(melyth, Action::File(action))
}

pub fn saved_startup_file(melyth: &mut MelythEngine, path: PathBuf) -> bool {
    applied_action(melyth, Action::File(FileAction::SaveStartupFile { path }))
}
