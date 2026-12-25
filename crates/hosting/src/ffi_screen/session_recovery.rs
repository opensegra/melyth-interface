use std::path::{Path, PathBuf};

use melyth_action_values::rigging::preferences::defaults::recovery_keep_days;
use melyth_actions::data::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::view_state::file_select_operation::{FileSelectOperation, PROJECT_EXTENSION};

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::asked_file_select_of;

const LAST_SESSION_FILE: &str = "quit";
const AUTO_SAVE_MARK: &str = "autosave";

pub fn last_session_path(folder: &Path) -> PathBuf {
    folder.join(LAST_SESSION_FILE).with_extension(PROJECT_EXTENSION)
}

pub fn auto_save_path(folder: &Path, document: Option<&Path>, process: u32) -> PathBuf {
    let marked = match document.and_then(Path::file_stem) {
        Some(stem) => format!("{}_{process}_{AUTO_SAVE_MARK}", stem.to_string_lossy()),
        None => format!("{process}_{AUTO_SAVE_MARK}"),
    };

    folder.join(format!("{marked}.{PROJECT_EXTENSION}"))
}

pub fn recovered_project_file(melyth: &mut MelythEngine, path: PathBuf) -> bool {
    let recovered = melyth.engine.apply_action(Action::File(FileAction::Recover { path })).is_ok();

    if recovered {
        melyth.note_unpublished_change();
    }

    recovered
}

pub fn recovered_last_session(melyth: &mut MelythEngine, folder: &Path) -> bool {
    recovered_project_file(melyth, last_session_path(folder))
}

pub fn asked_auto_save_select(melyth: &mut MelythEngine, folder: &Path) {
    asked_file_select_of(melyth, FileSelectOperation::RecoverAutoSave);

    if let Some(request) = melyth.file_select_wanted.as_mut() {
        request.directory = Some(folder.display().to_string());
    }
}

pub fn wrote_auto_save(melyth: &mut MelythEngine, folder: &Path) -> bool {
    if !melyth.engine.history_facts().holds_unsaved_work {
        return false;
    }

    let document = melyth.engine.document_path().map(Path::to_path_buf);
    let path = auto_save_path(folder, document.as_deref(), std::process::id());

    melyth.engine.apply_action(Action::File(FileAction::AutoSave { path, document })).is_ok()
}

pub fn kept_last_session(melyth: &mut MelythEngine, folder: &Path) -> bool {
    let document = melyth.engine.document_path().map(Path::to_path_buf);
    let path = last_session_path(folder);

    melyth.engine.apply_action(Action::File(FileAction::KeepLastSession { path, document })).is_ok()
}

pub fn pruned_recovery_files(melyth: &mut MelythEngine, folder: PathBuf) -> bool {
    let pruned = FileAction::PruneRecoveryFiles { folder, keep_days: recovery_keep_days() };

    melyth.engine.apply_action(Action::File(pruned)).is_ok()
}
