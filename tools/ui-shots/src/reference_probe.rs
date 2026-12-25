use std::collections::BTreeMap;
use std::path::Path;
use std::process::Command;

use crate::ui_shot_error::UiShotError;

pub const REFERENCE_APP: &str = "/Applications/Blender.app/Contents/MacOS/Blender";
pub const REFERENCE_BUNDLE: &str = "/Applications/Blender.app";
pub const PROBE_SCRIPT_NAME: &str = "reference-probe.py";
pub const PROBE_READINGS_NAME: &str = "reference-probe.txt";

const SAID_PREFIX: &str = "REF ";
const PROBE_SOURCE: &str = r#"import bpy

PANELS = ("VIEW3D_PT_transform_orientations", "VIEW3D_PT_pivot_point", "VIEW3D_PT_object_type_visibility")


def said(key, reading):
    print("REF", key, reading)


def panel_numbers():
    for name in PANELS:
        panel = getattr(bpy.types, name, None)
        if panel is None:
            said("panel.{}.present".format(name), 0)
            continue
        said("panel.{}.present".format(name), 1)
        said("panel.{}.ui_units_x".format(name), getattr(panel, "bl_ui_units_x", 0))
        said("panel.{}.label".format(name), getattr(panel, "bl_label", ""))


def region_numbers():
    screen = bpy.context.window_manager.windows[0].screen
    for area in screen.areas:
        if area.type != "VIEW_3D":
            continue
        for region in area.regions:
            said("region.view3d.{}.height".format(region.type.lower()), region.height)


def style_numbers():
    styles = bpy.context.preferences.ui_styles
    if len(styles) == 0:
        return
    said("style.widget.points", styles[0].widget.points)
    said("style.tooltip.points", styles[0].tooltip.points)


def enum_numbers():
    slots = bpy.types.Scene.bl_rna.properties["transform_orientation_slots"]
    orientations = slots.fixed_type.bl_rna.properties["type"].enum_items
    pivots = bpy.types.ToolSettings.bl_rna.properties["transform_pivot_point"].enum_items
    names = bpy.types.SpaceView3D.bl_rna.properties.keys()
    viewport = [name for name in names if name.startswith("show_object_viewport_")]
    selectable = [name for name in names if name.startswith("show_object_select_")]

    said("enum.transform_orientation.count", len(orientations))
    said("enum.transform_pivot_point.count", len(pivots))
    said("property.object_type_viewport.count", len(viewport))
    said("property.object_type_selectable.count", len(selectable))


def capture_attempt():
    try:
        bpy.ops.screen.screenshot(filepath="/dev/null")
        said("capture.screenshot", "captured")
    except Exception as refused:
        said("capture.screenshot", type(refused).__name__)
    try:
        bpy.ops.screen.screenshot_area(filepath="/dev/null")
        said("capture.screenshot_area", "captured")
    except Exception as refused:
        said("capture.screenshot_area", type(refused).__name__)


said("version", ".".join(str(part) for part in bpy.app.version))
said("ui_scale", bpy.context.preferences.view.ui_scale)
said("background", bpy.app.background)
panel_numbers()
region_numbers()
style_numbers()
enum_numbers()
capture_attempt()
"#;

pub struct ReferenceReadings {
    pub said: BTreeMap<String, String>,
    pub raw: String,
}

impl ReferenceReadings {
    pub fn number(&self, key: &str) -> Option<f32> {
        self.said.get(key).and_then(|said| said.parse().ok())
    }

    pub fn words(&self, key: &str) -> Option<&str> {
        self.said.get(key).map(String::as_str)
    }
}

pub fn readings_of_text(printed: &str) -> BTreeMap<String, String> {
    printed
        .lines()
        .filter_map(|line| line.strip_prefix(SAID_PREFIX))
        .filter_map(|said| said.split_once(' '))
        .map(|(key, reading)| (key.to_owned(), reading.trim().to_owned()))
        .collect()
}

pub fn probed_reference(directory: &Path) -> Result<ReferenceReadings, UiShotError> {
    let app = Path::new(REFERENCE_APP);

    if !app.is_file() {
        return Err(UiShotError::MissingReferenceApp { path: app.to_owned() });
    }

    let script_path = directory.join(PROBE_SCRIPT_NAME);

    std::fs::write(&script_path, PROBE_SOURCE)
        .map_err(|source| UiShotError::UnwritableProbe { path: script_path.clone(), source })?;

    let probed = Command::new(app)
        .args(["-b", "--factory-startup", "--python-exit-code", "1", "--python"])
        .arg(&script_path)
        .output()
        .map_err(|source| UiShotError::UnrunnableReference { path: app.to_owned(), source })?;
    let printed = String::from_utf8_lossy(&probed.stdout).into_owned();
    let said = readings_of_text(&printed);

    if said.is_empty() {
        return Err(UiShotError::SilentReference { status: probed.status.to_string() });
    }

    let raw = printed.lines().filter(|line| line.starts_with(SAID_PREFIX)).collect::<Vec<_>>().join("\n");

    Ok(ReferenceReadings { said, raw })
}
