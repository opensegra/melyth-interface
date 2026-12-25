use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::{ObjectTypeFacts, ViewportActiveObject};
use melyth_interface::window_bars::status_bar_snapshot::{StatusBarSnapshot, StatusHint};
use melyth_interface::window_bars::workspace_sidebar_snapshot::{
    SidebarWorkspace, WorkspaceSection, WorkspaceSidebarSnapshot,
};

const ACTIVE_OBJECT_NAME: &str = "Cube";
const SHOWN_WORKSPACE: &str = "layout";
const SCENE_STATISTICS: &str = "Scene Collection | Cube | Verts:8 | Faces:6 | Tris:12 | Objects:1/3";

const TOOL_SETTING_VALUES: [(&str, &str); 2] =
    [("tool.pivot_point", "median_point"), ("tool.transform_orientation", "global")];

const TOOL_SETTING_FLAGS: [(&str, bool); 5] = [
    ("tool.pivot_only_locations", false),
    ("tool.snap", false),
    ("tool.proportional_objects", false),
    ("tool.proportional_connected", false),
    ("tool.proportional_projected", false),
];

const OBJECT_TYPES: [(&str, &str, &str, Option<&str>); 16] = [
    ("Mesh", "mesh", "OUTLINER_OB_MESH", None),
    ("Curve", "curve", "OUTLINER_OB_CURVE", None),
    ("Surface", "surf", "OUTLINER_OB_SURFACE", None),
    ("Meta", "meta", "OUTLINER_OB_META", None),
    ("Text", "font", "OUTLINER_OB_FONT", None),
    ("Hair Curves", "curves", "OUTLINER_OB_CURVES", None),
    ("Point Cloud", "pointcloud", "OUTLINER_OB_POINTCLOUD", None),
    ("Volume", "volume", "OUTLINER_OB_VOLUME", None),
    ("Grease Pencil", "grease_pencil", "OUTLINER_OB_GREASEPENCIL", Some("#158")),
    ("Armature", "armature", "OUTLINER_OB_ARMATURE", None),
    ("Lattice", "lattice", "OUTLINER_OB_LATTICE", None),
    ("Empty", "empty", "OUTLINER_OB_EMPTY", None),
    ("Light", "light", "OUTLINER_OB_LIGHT", None),
    ("Light Probe", "light_probe", "OUTLINER_OB_LIGHTPROBE", None),
    ("Camera", "camera", "OUTLINER_OB_CAMERA", None),
    ("Speaker", "speaker", "OUTLINER_OB_SPEAKER", Some("#159")),
];

const LISTED_WORKSPACES: [(&str, &str, &str); 11] = [
    ("layout", "Layout", "VIEW3D"),
    ("modeling", "Modeling", "EDITMODE_HLT"),
    ("sculpting", "Sculpting", "SCULPTMODE_HLT"),
    ("uv", "UV Editing", "UV"),
    ("texture-paint", "Texture Paint", "TPAINT_HLT"),
    ("shading", "Shading", "NODE_MATERIAL"),
    ("animation", "Animation", "ACTION"),
    ("rendering", "Rendering", "RENDER_STILL"),
    ("compositing", "Compositing", "NODE_COMPOSITING"),
    ("geometry-nodes", "Geometry Nodes", "GEOMETRY_NODES"),
    ("scripting", "Scripting", "CONSOLE"),
];

const MELYTH_WORKSPACES: [(&str, &str, &str, Option<&str>); 7] = [
    ("reference", "Reference", "IMAGE_DATA", None),
    ("outline", "Cut Out", "MOD_MASK", None),
    ("align", "Align", "SNAP_ON", None),
    ("rig", "Rig & Pose", "ARMATURE_DATA", None),
    ("refine", "Refine", "BRUSH_DATA", Some("Phase 3")),
    ("shape", "Shape", "MESH_DATA", None),
    ("render", "Render", "RENDER_ANIMATION", Some("Phase 6")),
];

const STATUS_HINTS: [(&str, &str); 4] =
    [("click:left", "Select"), ("drag:left", "Box Select"), ("⇧ MOUSE_RMB", "Place Cursor"), ("wheel", "Zoom View")];

fn tool_setting_values() -> HashMap<String, ShownValue> {
    let chosen =
        TOOL_SETTING_VALUES.iter().map(|(path, choice)| ((*path).to_owned(), ShownValue::Choice((*choice).to_owned())));
    let flagged = TOOL_SETTING_FLAGS.iter().map(|(path, on)| ((*path).to_owned(), ShownValue::Flag(*on)));

    chosen.chain(flagged).collect()
}

fn object_type_rows() -> Vec<ObjectTypeFacts> {
    OBJECT_TYPES
        .iter()
        .enumerate()
        .map(|(index, (title, reference_name, type_icon, arrives))| ObjectTypeFacts {
            index,
            reference_name: (*reference_name).to_owned(),
            title: (*title).to_owned(),
            type_icon: (*type_icon).to_owned(),
            arrives: arrives.map(str::to_owned),
            shown: true,
            selectable: true,
        })
        .collect()
}

pub fn object_mode_chrome() -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Object, Some(ChromeObjectKind::Mesh));

    snapshot.panels.values = tool_setting_values();
    snapshot.panels.object_types = object_type_rows();
    snapshot.panels.object_types_icon = "VIS_SEL_11".to_owned();
    snapshot.panels.active_object = Some(ViewportActiveObject { name: ACTIVE_OBJECT_NAME.to_owned(), locked: false });

    snapshot
}

pub fn workspace_sidebar() -> WorkspaceSidebarSnapshot {
    let listed = LISTED_WORKSPACES.iter().map(|(id, title, icon)| SidebarWorkspace {
        id: (*id).to_owned(),
        title: (*title).to_owned(),
        icon: (*icon).to_owned(),
        summary: String::new(),
        arrives: None,
        section: WorkspaceSection::Listed,
    });
    let melyth = MELYTH_WORKSPACES.iter().map(|(id, title, icon, arrives)| SidebarWorkspace {
        id: (*id).to_owned(),
        title: (*title).to_owned(),
        icon: (*icon).to_owned(),
        summary: String::new(),
        arrives: arrives.map(str::to_owned),
        section: WorkspaceSection::Melyth,
    });

    WorkspaceSidebarSnapshot {
        workspaces: listed.chain(melyth).collect(),
        shown: SHOWN_WORKSPACE.to_owned(),
        ..WorkspaceSidebarSnapshot::default()
    }
}

pub fn status_bar() -> StatusBarSnapshot {
    StatusBarSnapshot {
        hints: STATUS_HINTS.iter().map(|(inputs, label)| StatusHint::from_pair(inputs, label)).collect(),
        hover_description: None,
        warning: None,
        job: None,
        statistics: Some(SCENE_STATISTICS.to_owned()),
        scene_duration: None,
        allocator_in_use_bytes: None,
        extensions_updates: None,
        version: Some(env!("CARGO_PKG_VERSION").to_owned()),
    }
}
