use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::panels::panel_row::PanelLayout;
use crate::viewport_chrome::chrome_forms::{OBJECT_TRANSFORM_FORM, titled_form_panel, with_flag};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::object_path;

pub const TRANSFORM_PANEL_ID: &str = "VIEW3D_PT_transform";
pub const ROTATION_MODE_FIELD: &str = "rotation_mode";
pub const LOCK_ICON: &str = "DECORATE_UNLOCKED";
pub const FOUR_D_LOCK_LABEL: &str = "4L";
pub const ROTATION_MODES: [(&str, &str); 8] = [
    ("QUATERNION", "Quaternion (WXYZ)"),
    ("XYZ", "XYZ Euler"),
    ("XZY", "XZY Euler"),
    ("YXZ", "YXZ Euler"),
    ("YZX", "YZX Euler"),
    ("ZXY", "ZXY Euler"),
    ("ZYX", "ZYX Euler"),
    ("AXIS_ANGLE", "Axis Angle"),
];
pub const TRANSFORM_ELEMENT_FIELDS: [(&str, usize); 9] = [
    ("location", 3),
    ("rotation_euler", 3),
    ("rotation_quaternion", 4),
    ("rotation_axis_angle", 4),
    ("scale", 3),
    ("dimensions", 3),
    ("lock_location", 3),
    ("lock_rotation", 3),
    ("lock_scale", 3),
];
pub const TRANSFORM_SINGLE_FIELDS: [&str; 3] = [ROTATION_MODE_FIELD, "lock_rotation_w", "lock_rotations_4d"];

const TRANSFORM_PANEL_TITLE: &str = "Transform";
const OBJECT_TRANSFORM_PANEL: &str = "object_transform";
const FOUR_D_FIELD: &str = "lock_rotations_4d";

fn rotation_word(mode: Option<&str>) -> &'static str {
    match mode {
        Some("QUATERNION") => "quaternion",
        Some("AXIS_ANGLE") => "axis_angle",
        _ => "euler",
    }
}

pub fn object_transform_panel(snapshot: &ViewportChromeSnapshot) -> PanelLayout {
    let mut values = with_flag(AppWindowSnapshot::default(), "transform.active", snapshot.panels.active_object.is_some());

    if let Some(active) = &snapshot.panels.active_object {
        let mode = snapshot.panels.choice(&object_path(&active.name, ROTATION_MODE_FIELD));

        values = with_flag(values, "transform.locked", active.locked);
        values = with_flag(values, "transform.four_d", snapshot.panels.flag(&object_path(&active.name, FOUR_D_FIELD)));
        values = values
            .with_text("transform.root", object_path(&active.name, "").trim_end_matches('.'))
            .with_text("transform.rotation", rotation_word(mode));
    }

    titled_form_panel(OBJECT_TRANSFORM_FORM, OBJECT_TRANSFORM_PANEL, &values, TRANSFORM_PANEL_ID, TRANSFORM_PANEL_TITLE)
}

#[cfg(test)]
#[path = "sidebar_transform_panel_tests.rs"]
mod sidebar_transform_panel_tests;
