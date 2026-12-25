use melyth_action_values::document::running_work_ids::JobId;

pub const STATUS_BAR_CONTEXT_MENU: &str = "menu.status_bar_context";
pub const SHARED_VIDEO_MEMORY_REASON: &str = "this Mac's graphics share the system's memory";
pub const STATISTICS_DISPLAY_PATH: &str = "interface.scene_statistics";
pub const DURATION_DISPLAY_PATH: &str = "interface.scene_duration";
pub const MEMORY_DISPLAY_PATH: &str = "interface.system_memory";
pub const VERSION_DISPLAY_PATH: &str = "interface.melyth_version";
pub const EXTENSIONS_UPDATES_DISPLAY_PATH: &str = "interface.extensions_updates";
pub const VIDEO_MEMORY_DISPLAY_PATH: &str = "interface.video_memory";
pub const CANCEL_JOB_PREFIX: &str = "job.cancel:";
pub const WORKSPACE_ACTIVATE_PREFIX: &str = "workspace.activate:";
pub const WORKSPACE_RENAME_PREFIX: &str = "workspace.rename:";
pub const WORKSPACE_CONTEXT_MENU_PREFIX: &str = "menu.workspace_context:";
pub const ADD_WORKSPACE_MENU: &str = "menu.workspace_add";
pub const ADD_WORKSPACE_CONTROL: &str = ADD_WORKSPACE_MENU;

pub fn cancel_job_operator(job_id: JobId) -> String {
    format!("{CANCEL_JOB_PREFIX}{job_id}")
}

pub fn compose_workspace_activation(workspace_id: &str) -> String {
    format!("{WORKSPACE_ACTIVATE_PREFIX}{workspace_id}")
}

pub fn compose_workspace_rename(workspace_id: &str) -> String {
    format!("{WORKSPACE_RENAME_PREFIX}{workspace_id}")
}

pub fn compose_workspace_context_menu(workspace_id: &str) -> String {
    format!("{WORKSPACE_CONTEXT_MENU_PREFIX}{workspace_id}")
}
