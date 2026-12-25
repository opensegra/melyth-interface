use crate::window_bars::window_bar_operators::{
    DURATION_DISPLAY_PATH, EXTENSIONS_UPDATES_DISPLAY_PATH, MEMORY_DISPLAY_PATH, SHARED_VIDEO_MEMORY_REASON,
    STATISTICS_DISPLAY_PATH, VERSION_DISPLAY_PATH, VIDEO_MEMORY_DISPLAY_PATH,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StatusBarDisplay {
    SceneStatistics,
    SceneDuration,
    SystemMemory,
    VideoMemory,
    ExtensionsUpdates,
    MelythVersion,
}

impl StatusBarDisplay {
    pub const ALL: [StatusBarDisplay; 6] = [
        StatusBarDisplay::SceneStatistics,
        StatusBarDisplay::SceneDuration,
        StatusBarDisplay::SystemMemory,
        StatusBarDisplay::VideoMemory,
        StatusBarDisplay::ExtensionsUpdates,
        StatusBarDisplay::MelythVersion,
    ];

    pub fn path(self) -> &'static str {
        match self {
            StatusBarDisplay::SceneStatistics => STATISTICS_DISPLAY_PATH,
            StatusBarDisplay::SceneDuration => DURATION_DISPLAY_PATH,
            StatusBarDisplay::SystemMemory => MEMORY_DISPLAY_PATH,
            StatusBarDisplay::VideoMemory => VIDEO_MEMORY_DISPLAY_PATH,
            StatusBarDisplay::ExtensionsUpdates => EXTENSIONS_UPDATES_DISPLAY_PATH,
            StatusBarDisplay::MelythVersion => VERSION_DISPLAY_PATH,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            StatusBarDisplay::SceneStatistics => "Scene Statistics",
            StatusBarDisplay::SceneDuration => "Scene Duration",
            StatusBarDisplay::SystemMemory => "System Memory",
            StatusBarDisplay::VideoMemory => "Video Memory",
            StatusBarDisplay::ExtensionsUpdates => "Extensions Updates",
            StatusBarDisplay::MelythVersion => "Melyth Version",
        }
    }

    pub fn arrives(self) -> Option<&'static str> {
        match self {
            StatusBarDisplay::VideoMemory => Some(SHARED_VIDEO_MEMORY_REASON),
            _ => None,
        }
    }
}
