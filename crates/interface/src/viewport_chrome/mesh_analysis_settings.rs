pub const MESH_ANALYSIS_PATH: &str = "scene.tool_settings.statvis";
pub const MESH_ANALYSIS_FIELDS: [&str; 11] = [
    "type",
    "overhang_min",
    "overhang_max",
    "overhang_axis",
    "thickness_min",
    "thickness_max",
    "thickness_samples",
    "distort_min",
    "distort_max",
    "sharp_min",
    "sharp_max",
];

pub fn mesh_analysis_path(field: &str) -> String {
    format!("{MESH_ANALYSIS_PATH}.{field}")
}
