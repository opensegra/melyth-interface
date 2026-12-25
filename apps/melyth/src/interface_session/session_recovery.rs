use super::*;
use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::interface_session::preferences_file::SavedPreferences;
use crate::user_state::user_state_path;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_screen::session_recovery::{
    asked_auto_save_select, kept_last_session, pruned_recovery_files, recovered_last_session, wrote_auto_save,
};

const STARTUP_FILE: &str = "startup.melyth";
const RECOVERY_FOLDER: &str = "Recovery";
const AUTO_SAVES_PATH: &str = "PreferencesFilePaths.use_auto_save_temporary_files";
const AUTO_SAVE_MINUTES_PATH: &str = "PreferencesFilePaths.auto_save_time";
const DEFAULT_AUTO_SAVE_MINUTES: f64 = 2.0;
const SECONDS_PER_MINUTE: f64 = 60.0;

pub fn recovery_folder() -> Option<PathBuf> {
    user_state_path()?.parent().map(|folder| folder.join(RECOVERY_FOLDER))
}

pub(super) struct SessionRecovery {
    folder: Option<PathBuf>,
    written_at: Instant,
    pub(super) preferences: SavedPreferences,
}

impl SessionRecovery {
    pub(super) fn off() -> Self {
        Self { folder: None, written_at: Instant::now(), preferences: SavedPreferences::default() }
    }
}

impl InterfaceSession {
    pub fn keep_recovery_files_in(&mut self, folder: &Path) {
        self.recovery = SessionRecovery {
            folder: Some(folder.to_owned()),
            written_at: Instant::now(),
            preferences: SavedPreferences::default(),
        };

        if folder.is_dir() {
            pruned_recovery_files(&mut self.melyth, folder.to_owned());
        }
    }

    pub(super) fn ran_recovery_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let operator = operation.operator()?;

        if !matches!(operator, OperatorId::WM_RECOVER_LAST_SESSION | OperatorId::WM_RECOVER_AUTO_SAVE) {
            return None;
        }

        let Some(folder) = self.recovery.folder.clone() else { return Some(false) };

        if operator == OperatorId::WM_RECOVER_AUTO_SAVE {
            asked_auto_save_select(&mut self.melyth, &folder);

            return Some(true);
        }

        let recovered = recovered_last_session(&mut self.melyth, &folder);

        if recovered {
            self.refreshed_areas();
        }

        Some(recovered)
    }

    pub(super) fn startup_file(&self) -> Option<PathBuf> {
        self.beside_recovery_folder(STARTUP_FILE)
    }

    pub(super) fn beside_recovery_folder(&self, file: &str) -> Option<PathBuf> {
        self.recovery.folder.as_ref()?.parent().map(|folder| folder.join(file))
    }

    pub(super) fn keeps_user_files(&self) -> bool {
        self.recovery.folder.is_some() && self.recovery.folder == recovery_folder()
    }

    fn auto_save_interval(&self) -> Option<Duration> {
        if self.shown_preference(AUTO_SAVES_PATH) == ShownValue::Flag(false) {
            return None;
        }

        let minutes = match self.shown_preference(AUTO_SAVE_MINUTES_PATH) {
            ShownValue::Whole(minutes) if minutes >= 1 => minutes as f64,
            ShownValue::Real(minutes) if minutes >= 1.0 => minutes,
            _ => DEFAULT_AUTO_SAVE_MINUTES,
        };

        Some(Duration::from_secs_f64(minutes * SECONDS_PER_MINUTE))
    }

    pub(super) fn is_mid_gesture(&mut self) -> bool {
        self.gesture.is_some()
            || self.region_gesture.is_some()
            || self.gizmo_drag.is_some()
            || self.sculpt_stroke.is_some()
            || self.viewport_navigation.is_some()
            || self.modal_status_hints().is_some()
    }

    pub fn auto_saved_when_due(&mut self, now: Instant) -> bool {
        let Some(folder) = self.recovery.folder.clone() else { return false };
        let Some(interval) = self.auto_save_interval() else { return false };

        if now.saturating_duration_since(self.recovery.written_at) < interval || self.is_mid_gesture() {
            return false;
        }

        self.recovery.written_at = now;

        wrote_auto_save(&mut self.melyth, &folder)
    }

    pub fn keep_session_on_quit(&mut self) -> bool {
        self.saved_preferences_on_quit();

        let Some(folder) = self.recovery.folder.take() else { return false };

        kept_last_session(&mut self.melyth, &folder)
    }
}
