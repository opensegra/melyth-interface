use std::path::{Path, PathBuf};

use melyth_actions::keymap_requests::keyconfig_presets::KeyconfigPresetStore;
use melyth_json_edge::json_files::JsonFileError;
use melyth_json_edge::json_files::read_json_file;
use melyth_json_edge::json_files::write_json_file;
use serde::{Deserialize, Serialize};
use thiserror::Error;

const DEFAULT_PREFERENCES_WIDTH_POINTS: f32 = 800.0;
const DEFAULT_PREFERENCES_HEIGHT_POINTS: f32 = 600.0;
const MINIMUM_PREFERENCES_WIDTH_POINTS: f32 = 150.0;
const MINIMUM_PREFERENCES_HEIGHT_POINTS: f32 = 100.0;
const MAX_RECENT_FILES: usize = 10;

#[derive(Debug, Error)]
pub enum UserStateError {
    #[error("could not find a user configuration directory")]
    MissingDirectory,
    #[error("could not write user state: {0}")]
    WriteFailed(JsonFileError),
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UserState {
    pub preferences_window_size_points: Option<(f32, f32)>,
    pub recent_files: Vec<String>,
    pub interface_style: Option<String>,
    pub icon_set: Option<String>,
    pub saved_presets: Option<String>,
    pub keymap_presets: KeyconfigPresetStore,
}

impl UserState {
    pub fn valid_preferences_window_size(&self) -> (f32, f32) {
        match self.preferences_window_size_points {
            Some((width, height))
                if width.is_finite()
                    && height.is_finite()
                    && width > MINIMUM_PREFERENCES_WIDTH_POINTS
                    && height > MINIMUM_PREFERENCES_HEIGHT_POINTS =>
            {
                (width, height)
            }
            _ => (DEFAULT_PREFERENCES_WIDTH_POINTS, DEFAULT_PREFERENCES_HEIGHT_POINTS),
        }
    }

    pub fn record_recent_file(&mut self, path: &str) {
        let trimmed = path.trim();

        if trimmed.is_empty() {
            return;
        }

        self.recent_files.retain(|existing| existing != trimmed);
        self.recent_files.insert(0, trimmed.to_owned());
        self.recent_files.truncate(MAX_RECENT_FILES);
    }
}

pub fn user_state_path() -> Option<PathBuf> {
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME")
        && !xdg.is_empty()
    {
        return Some(PathBuf::from(xdg).join("melyth").join("user-state.json"));
    }

    let home = std::env::var_os("HOME")?;

    #[cfg(target_os = "macos")]
    let base = PathBuf::from(home).join("Library").join("Application Support").join("Melyth");

    #[cfg(not(target_os = "macos"))]
    let base = PathBuf::from(home).join(".config").join("melyth");

    Some(base.join("user-state.json"))
}

pub fn read_user_state(path: &Path) -> UserState {
    read_json_file(path).unwrap_or_default()
}

pub fn write_user_state(path: &Path, state: &UserState) -> Result<(), UserStateError> {
    write_json_file(path, state).map_err(UserStateError::WriteFailed)
}

pub fn read_default_user_state() -> UserState {
    user_state_path().map_or_else(UserState::default, |path| read_user_state(&path))
}

pub fn write_default_user_state(state: &UserState) -> Result<(), UserStateError> {
    let path = user_state_path().ok_or(UserStateError::MissingDirectory)?;

    write_user_state(&path, state)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn user_state_round_trips_bounds_and_recent_files() {
        let directory = std::env::temp_dir().join(format!("melyth-user-state-{}", std::process::id()));
        let path = directory.join("user-state.json");
        let mut state = UserState::default();

        assert_eq!(state.valid_preferences_window_size(), (800.0, 600.0));

        state.preferences_window_size_points = Some((120.0, 80.0));
        assert_eq!(state.valid_preferences_window_size(), (800.0, 600.0));

        state.preferences_window_size_points = Some((920.0, 680.0));
        assert_eq!(state.valid_preferences_window_size(), (920.0, 680.0));

        state.record_recent_file("/tmp/a.melyth");
        state.record_recent_file("/tmp/b.melyth");
        state.record_recent_file("/tmp/a.melyth");
        assert_eq!(state.recent_files, vec!["/tmp/a.melyth", "/tmp/b.melyth"]);

        state.interface_style = Some("CLASSIC".to_owned());
        state.icon_set = Some("squares".to_owned());
        state.saved_presets = Some("{}".to_owned());

        write_user_state(&path, &state).expect("writes user state");

        let loaded = read_user_state(&path);

        assert_eq!(loaded, state);

        let _ = std::fs::remove_dir_all(&directory);
    }
}
