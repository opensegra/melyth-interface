use melyth_action_values::rigging::element::selection::MeshSelectMode;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_operators::properties_data_core::itasc_panel_state::ItascPanelState;

#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[schemars(
    description = "The active object's type, as the panel context reads it. An empty one says whether it displays an image."
)]
pub enum PanelObjectKind {
    Mesh,
    Empty { displays_image: bool },
    Camera,
    Light,
    Surface,
    PointCloud,
    Lattice,
    Metaball,
    Text,
    HairCurves,
    Volume,
    LightProbe,
    Armature,
    Curve,
    GreasePencil,
    Speaker,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(
    description = "What the Properties panel context reads from the active object: its type, parent, rotation mode, and its light, camera, curve, light probe and iTaSC settings."
)]
pub struct ActivePartPanelFacts {
    pub kind: PanelObjectKind,
    pub has_parent: bool,
    pub rotation_mode: String,
    pub light_type: Option<String>,
    pub camera_type: Option<String>,
    pub curve_bevel_mode: Option<String>,
    pub curve_dimensions: Option<String>,
    pub probe_type: Option<String>,
    pub itasc: Option<ItascPanelState>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[schemars(description = "The panel context's base state and its deviations, as recorded panel state ids.")]
pub struct ActivePartPanelStates {
    pub base: &'static str,
    pub deviations: Vec<&'static str>,
}

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(
    description = "What the panel context reads from the active scene: its render engine, whether it writes a movie, and whether Freestyle and multiview are on."
)]
pub struct ScenePanelFacts {
    pub render_engine: String,
    pub writes_movie: bool,
    pub uses_freestyle: bool,
    pub uses_multiview: bool,
}

const UNRECORDED_OBJECT_STATE: &str = "object=none";

fn based(base: &'static str) -> ActivePartPanelStates {
    ActivePartPanelStates { base, deviations: Vec::new() }
}

fn parented(has_parent: bool, with_parent: &'static str, without_parent: &'static str) -> ActivePartPanelStates {
    based(if has_parent { with_parent } else { without_parent })
}

fn edited(editing: bool, has_parent: bool, states: [&'static str; 4]) -> ActivePartPanelStates {
    let [edit_parent, edit, parent, plain] = states;

    match (editing, has_parent) {
        (true, true) => based(edit_parent),
        (true, false) => based(edit),
        (false, true) => based(parent),
        (false, false) => based(plain),
    }
}

pub fn selected_element_states(mesh_select_mode: MeshSelectMode) -> Vec<&'static str> {
    match (mesh_select_mode.vertex, mesh_select_mode.edge, mesh_select_mode.face) {
        (false, true, false) => vec!["object=mesh,select=edge"],
        (false, false, true) => vec!["object=mesh,select=face"],
        _ => Vec::new(),
    }
}

pub fn active_part_panel_states(
    part: Option<&ActivePartPanelFacts>,
    mode: ViewportMode,
    mesh_select_mode: MeshSelectMode,
) -> ActivePartPanelStates {
    let Some(part) = part else {
        return based("object=none");
    };

    let has_parent = part.has_parent;
    let editing = mode == ViewportMode::Edit;

    match part.kind {
        PanelObjectKind::Mesh => {
            let mut deviations: Vec<&'static str> = match mode {
                ViewportMode::Object | ViewportMode::Pose | ViewportMode::SculptCurves => Vec::new(),
                ViewportMode::Edit => {
                    let mut moded = vec!["object=mesh,mode=edit"];

                    moded.extend(selected_element_states(mesh_select_mode));

                    moded
                }
                ViewportMode::Sculpt => vec!["object=mesh,mode=sculpt"],
                ViewportMode::VertexPaint => vec!["object=mesh,mode=vertex_paint"],
                ViewportMode::WeightPaint => vec!["object=mesh,mode=weight_paint"],
                ViewportMode::TexturePaint => vec!["object=mesh,mode=texture_paint"],
            };

            if has_parent {
                deviations.push("object=mesh,parent");
            }

            match part.rotation_mode.as_str() {
                "QUATERNION" => deviations.push("object=mesh,rotation=quaternion"),
                "AXIS_ANGLE" => deviations.push("object=mesh,rotation=axis_angle"),
                _ => {}
            }

            ActivePartPanelStates { base: "object=mesh", deviations }
        }
        PanelObjectKind::Empty { displays_image } => match (displays_image, has_parent) {
            (true, true) => based("object=empty,display=image,parent"),
            (true, false) => based("object=empty,display=image"),
            (false, true) => based("object=empty,parent"),
            (false, false) => based("object=empty"),
        },
        PanelObjectKind::Camera => {
            let ortho = part.camera_type.as_deref() == Some("ORTHO");

            match (has_parent, ortho) {
                (true, true) => based("object=camera,camera=ortho,parent"),
                (true, false) => based("object=camera,parent"),
                (false, true) => based("object=camera,camera=ortho"),
                (false, false) => based("object=camera"),
            }
        }
        PanelObjectKind::Light => match part.light_type.as_deref().unwrap_or("point") {
            "sun" => parented(has_parent, "object=light,light=sun,parent", "object=light,light=sun"),
            "spot" => parented(has_parent, "object=light,light=spot,parent", "object=light,light=spot"),
            "area" => parented(has_parent, "object=light,light=area,parent", "object=light,light=area"),
            _ => parented(has_parent, "object=light,light=point,parent", "object=light,light=point"),
        },
        PanelObjectKind::Surface => parented(has_parent, "object=surface,parent", "object=surface"),
        PanelObjectKind::PointCloud => edited(
            editing,
            has_parent,
            [
                "object=pointcloud,mode=edit,parent",
                "object=pointcloud,mode=edit",
                "object=pointcloud,parent",
                "object=pointcloud",
            ],
        ),
        PanelObjectKind::Lattice => edited(
            editing,
            has_parent,
            ["object=lattice,mode=edit,parent", "object=lattice,mode=edit", "object=lattice,parent", "object=lattice"],
        ),
        PanelObjectKind::Metaball => edited(
            editing,
            has_parent,
            ["object=meta,mode=edit,parent", "object=meta,mode=edit", "object=meta,parent", "object=meta"],
        ),
        PanelObjectKind::Text => edited(
            editing,
            has_parent,
            ["object=font,mode=edit,parent", "object=font,mode=edit", "object=font,parent", "object=font"],
        ),
        PanelObjectKind::HairCurves => edited(
            editing,
            has_parent,
            ["object=curves,mode=edit,parent", "object=curves,mode=edit", "object=curves,parent", "object=curves"],
        ),
        PanelObjectKind::Volume => parented(has_parent, "object=volume,parent", "object=volume"),
        PanelObjectKind::LightProbe => match part.probe_type.as_deref() {
            Some("PLANE") => {
                parented(has_parent, "object=lightprobe,lightprobe=plane,parent", "object=lightprobe,lightprobe=plane")
            }
            Some("VOLUME") => parented(
                has_parent,
                "object=lightprobe,lightprobe=volume,parent",
                "object=lightprobe,lightprobe=volume",
            ),
            _ => parented(
                has_parent,
                "object=lightprobe,lightprobe=sphere,parent",
                "object=lightprobe,lightprobe=sphere",
            ),
        },
        PanelObjectKind::GreasePencil => based(UNRECORDED_OBJECT_STATE),
        PanelObjectKind::Speaker => based(UNRECORDED_OBJECT_STATE),
        PanelObjectKind::Armature => {
            if let Some(itasc) = part.itasc.filter(|_| !editing) {
                return based(itasc.state(mode == ViewportMode::Pose));
            }

            match (mode, has_parent) {
                (ViewportMode::Edit, true) => based("object=armature,mode=edit,parent"),
                (ViewportMode::Edit, false) => based("object=armature,mode=edit"),
                (ViewportMode::Pose, true) => based("object=armature,mode=pose,parent"),
                (ViewportMode::Pose, false) => based("object=armature,mode=pose"),
                (_, true) => based("object=armature,parent"),
                (_, false) => based("object=armature"),
            }
        }
        PanelObjectKind::Curve => match (part.curve_bevel_mode.as_deref(), part.curve_dimensions.as_deref()) {
            (Some("OBJECT"), _) => {
                parented(has_parent, "object=curve,bevel=object,parent", "object=curve,bevel=object")
            }
            (Some("PROFILE"), _) => {
                parented(has_parent, "object=curve,bevel=profile,parent", "object=curve,bevel=profile")
            }
            (_, Some("2D")) => parented(has_parent, "object=curve,dimensions=2d,parent", "object=curve,dimensions=2d"),
            _ => parented(has_parent, "object=curve,parent", "object=curve"),
        },
    }
}

pub fn scene_panel_states(scene: Option<&ScenePanelFacts>) -> Vec<&'static str> {
    let Some(scene) = scene else {
        return Vec::new();
    };

    let mut states = match scene.render_engine.as_str() {
        "BLENDER_WORKBENCH" => vec!["engine=workbench"],
        "CYCLES" => vec!["engine=cycles"],
        _ => Vec::new(),
    };

    if scene.writes_movie {
        states.push("output=movie");
    }

    if scene.uses_freestyle {
        states.push("freestyle=on");
    }

    if scene.uses_multiview {
        states.push("views=stereo");
    }

    states
}
