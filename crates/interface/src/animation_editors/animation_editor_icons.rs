pub const EXPANDED_ICON: &str = "DISCLOSURE_TRI_DOWN";
pub const COLLAPSED_ICON: &str = "DISCLOSURE_TRI_RIGHT";
pub const UNMUTED_ICON: &str = "CHECKBOX_HLT";
pub const MUTED_ICON: &str = "CHECKBOX_DEHLT";
pub const LOCKED_ICON: &str = "LOCKED";
pub const UNLOCKED_ICON: &str = "UNLOCKED";
pub const SOLO_ICON: &str = "SOLO_OFF";
pub const HIDDEN_ICON: &str = "HIDE_ON";
pub const VISIBLE_ICON: &str = "HIDE_OFF";
pub const OWNER_TYPE_ICON: &str = "OBJECT_DATA";
pub const ACTION_TYPE_ICON: &str = "ACTION";
pub const SHAPE_KEY_TYPE_ICON: &str = "SHAPEKEY_DATA";
pub const STROKE_DATA_TYPE_ICON: &str = "OUTLINER_DATA_GREASEPENCIL";
pub const LAYER_GROUP_TYPE_ICON: &str = "GREASEPENCIL_LAYER_GROUP";
pub const PUSH_DOWN_ICON: &str = "NLA_PUSHDOWN";
pub const ONLY_SELECTED_ICON: &str = "RESTRICT_SELECT_OFF";
pub const SHOW_HIDDEN_ICON: &str = "GHOST_ENABLED";
pub const HIDE_HIDDEN_ICON: &str = "GHOST_DISABLED";
pub const ONLY_ERRORS_ICON: &str = "ERROR";
pub const MISSING_NLA_ICON: &str = "NLA";
pub const ACTION_SLOT_ICON: &str = "ACTION_SLOT";
pub const FILTER_ICON: &str = "FILTER";
pub const SNAP_ON_ICON: &str = "SNAP_ON";
pub const SNAP_OFF_ICON: &str = "SNAP_OFF";
pub const PROPORTIONAL_ON_ICON: &str = "PROP_ON";
pub const PROPORTIONAL_OFF_ICON: &str = "PROP_OFF";
pub const OVERLAY_ICON: &str = "OVERLAY";
pub const NORMALIZE_ICON: &str = "NORMALIZE_FCURVES";
pub const AUTO_NORMALIZE_ICON: &str = "FILE_REFRESH";
pub const GHOST_CREATE_ICON: &str = "FCURVE_SNAPSHOT";
pub const GHOST_CLEAR_ICON: &str = "X";
pub const PIVOT_BOUNDING_BOX_ICON: &str = "PIVOT_BOUNDBOX";
pub const PIVOT_CURSOR_ICON: &str = "PIVOT_CURSOR";
pub const PIVOT_INDIVIDUAL_ICON: &str = "PIVOT_INDIVIDUAL";
pub const NUMBER_LEFT_ARROW_ICON: &str = "LEFTARROW_THIN";
pub const NUMBER_RIGHT_ARROW_ICON: &str = "RIGHTARROW_THIN";
pub const ADD_ICON: &str = "ADD";
pub const REMOVE_ICON: &str = "X";

pub fn pivot_icon_of(pivot: &str) -> &'static str {
    match pivot {
        "CURSOR" => PIVOT_CURSOR_ICON,
        "INDIVIDUAL_ORIGINS" => PIVOT_INDIVIDUAL_ICON,
        _ => PIVOT_BOUNDING_BOX_ICON,
    }
}
