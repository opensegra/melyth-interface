use melyth_foundation::names::name_words::leads_with;

pub const MOUSE_LEFT_ICON: &str = "MOUSE_LMB";
pub const MOUSE_MIDDLE_ICON: &str = "MOUSE_MMB";
pub const MOUSE_RIGHT_ICON: &str = "MOUSE_RMB";
pub const MOUSE_LEFT_DRAG_ICON: &str = "MOUSE_LMB_DRAG";
pub const MOUSE_MIDDLE_DRAG_ICON: &str = "MOUSE_MMB_DRAG";
pub const MOUSE_RIGHT_DRAG_ICON: &str = "MOUSE_RMB_DRAG";
pub const MOUSE_WHEEL_ICON: &str = "MOUSE_MMB_SCROLL";
pub const MOUSE_MOVE_ICON: &str = "MOUSE_MOVE";
pub const SHIFT_KEY_ICON: &str = "EVENT_SHIFT";
pub const CONTROL_KEY_ICON: &str = "EVENT_CTRL";
pub const OPTION_KEY_ICON: &str = "EVENT_ALT";
pub const COMMAND_KEY_ICON: &str = "EVENT_OS";
pub const WARNING_ICON: &str = "ERROR";
pub const CANCEL_JOB_ICON: &str = "PANEL_CLOSE";
pub const RENDER_JOB_ICON: &str = "SCENE";
pub const COMPOSITING_JOB_ICON: &str = "RENDERLAYERS";
pub const IMAGE_BAKE_JOB_ICON: &str = "IMAGE";
pub const PHYSICS_BAKE_JOB_ICON: &str = "PHYSICS";
pub const ADD_WORKSPACE_ICON: &str = "ADD";
pub const ONLINE_ICON: &str = "INTERNET";
pub const OFFLINE_ICON: &str = "INTERNET_OFFLINE";

pub const STATUS_BAR_ICONS: [&str; 20] = [
    MOUSE_LEFT_ICON,
    MOUSE_MIDDLE_ICON,
    MOUSE_RIGHT_ICON,
    MOUSE_LEFT_DRAG_ICON,
    MOUSE_MIDDLE_DRAG_ICON,
    MOUSE_RIGHT_DRAG_ICON,
    MOUSE_WHEEL_ICON,
    MOUSE_MOVE_ICON,
    SHIFT_KEY_ICON,
    CONTROL_KEY_ICON,
    OPTION_KEY_ICON,
    COMMAND_KEY_ICON,
    WARNING_ICON,
    CANCEL_JOB_ICON,
    RENDER_JOB_ICON,
    COMPOSITING_JOB_ICON,
    IMAGE_BAKE_JOB_ICON,
    PHYSICS_BAKE_JOB_ICON,
    ONLINE_ICON,
    OFFLINE_ICON,
];

pub const WORKSPACE_SIDEBAR_ICONS: [&str; 1] = [ADD_WORKSPACE_ICON];

pub fn is_blender_icon_name(token: &str) -> bool {
    leads_with(token, &["MOUSE"], '_') || leads_with(token, &["EVENT"], '_')
}

pub fn modifier_icon_of(token: &str) -> Option<&'static str> {
    match token {
        "⇧" | "shift" | "Shift" => Some(SHIFT_KEY_ICON),
        "⌃" | "control" | "ctrl" | "Ctrl" => Some(CONTROL_KEY_ICON),
        "⌥" | "option" | "alt" | "Alt" => Some(OPTION_KEY_ICON),
        "⌘" | "command" | "cmd" | "Cmd" => Some(COMMAND_KEY_ICON),
        _ => None,
    }
}

pub fn mouse_icon_of(token: &str) -> Option<&'static str> {
    match token {
        "click:left" | "left" => Some(MOUSE_LEFT_ICON),
        "click:middle" | "middle" => Some(MOUSE_MIDDLE_ICON),
        "click:right" | "right" => Some(MOUSE_RIGHT_ICON),
        "drag:left" => Some(MOUSE_LEFT_DRAG_ICON),
        "drag:middle" => Some(MOUSE_MIDDLE_DRAG_ICON),
        "drag:right" => Some(MOUSE_RIGHT_DRAG_ICON),
        "wheel" => Some(MOUSE_WHEEL_ICON),
        "move" => Some(MOUSE_MOVE_ICON),
        _ => None,
    }
}
