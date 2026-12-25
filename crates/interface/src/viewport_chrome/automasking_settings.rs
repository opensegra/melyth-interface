pub const AUTOMASKING_PATH: &str = "scene.tool_settings.sculpt.mesh_automasking_settings";
pub const AUTOMASKING_FIELDS: [&str; 17] = [
    "use_automasking_topology",
    "use_automasking_face_sets",
    "use_automasking_boundary_edges",
    "use_automasking_boundary_face_sets",
    "boundary_edges_propagation_steps",
    "use_automasking_cavity",
    "use_automasking_cavity_inverted",
    "cavity_factor",
    "cavity_blur_steps",
    "use_automasking_custom_cavity_curve",
    "use_automasking_view_normal",
    "use_automasking_view_occlusion",
    "view_normal_limit",
    "view_normal_falloff",
    "use_automasking_start_normal",
    "start_normal_limit",
    "start_normal_falloff",
];

pub fn automasking_path(field: &str) -> String {
    format!("{AUTOMASKING_PATH}.{field}")
}
