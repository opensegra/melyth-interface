use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const REDRAW_ITERATIONS: u32 = 10;
pub const DEBUG_MENU_TITLE: &str = "Debug Menu";
pub const DEBUG_VALUE_LABEL: &str = "Debug Value";
pub const DEBUG_VALUE_LOWEST: f64 = -32_768.0;
pub const DEBUG_VALUE_HIGHEST: f64 = 32_767.0;
const UNMEASURED: &str = "—";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct SystemReportWords {
    pub redraw_iterations: u32,
    pub debug_menu_title: String,
    pub debug_value_label: String,
    pub debug_value_lowest: f64,
    pub debug_value_highest: f64,
}

pub fn system_report_words() -> SystemReportWords {
    SystemReportWords {
        redraw_iterations: REDRAW_ITERATIONS,
        debug_menu_title: DEBUG_MENU_TITLE.to_owned(),
        debug_value_label: DEBUG_VALUE_LABEL.to_owned(),
        debug_value_lowest: DEBUG_VALUE_LOWEST,
        debug_value_highest: DEBUG_VALUE_HIGHEST,
    }
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct MemoryReportParts {
    pub footprint_megabytes: Option<f64>,
    pub peak_footprint_megabytes: Option<f64>,
    pub heap_megabytes: f64,
    pub gpu_megabytes: Option<f64>,
    pub meshes: u64,
    pub mesh_bytes: u64,
    pub vertices: u64,
    pub triangles: u64,
    pub reference_images: u64,
    pub reference_image_bytes: u64,
    pub undo_steps: u64,
    pub undo_bytes: u64,
}

pub fn memory_statistics_report(parts: MemoryReportParts) -> String {
    [
        "Memory Statistics:".to_owned(),
        format!(
            "footprint {} MiB (peak {} MiB),",
            measured(parts.footprint_megabytes),
            measured(parts.peak_footprint_megabytes)
        ),
        format!("heap in use {:.1} MiB,", parts.heap_megabytes),
        format!("GPU {} MiB,", measured(parts.gpu_megabytes)),
        format!("{} meshes {} MiB", parts.meshes, megabytes(parts.mesh_bytes)),
        format!("({} vertices, {} triangles),", parts.vertices, parts.triangles),
        format!("{} reference images {} MiB,", parts.reference_images, megabytes(parts.reference_image_bytes)),
        format!("{} undo steps {} MiB", parts.undo_steps, megabytes(parts.undo_bytes)),
    ]
    .join(" ")
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeapReportParts {
    pub footprint_megabytes: Option<f64>,
    pub in_use_bytes: u64,
    pub peak_bytes: u64,
    pub vertices: u64,
    pub triangles: u64,
}

pub fn heap_statistics_report(parts: HeapReportParts) -> String {
    format!(
        "Memory Statistics: heap in use {} MiB (peak {} MiB), footprint {} MiB, {} vertices, {} triangles",
        megabytes(parts.in_use_bytes),
        megabytes(parts.peak_bytes),
        measured(parts.footprint_megabytes),
        parts.vertices,
        parts.triangles
    )
}

pub fn redraw_timer_report(title: &str, iterations: u32, average_milliseconds: f64, each: Vec<f64>) -> String {
    let listed = if each.is_empty() {
        String::new()
    } else {
        format!(" ({})", each.iter().map(|time| format!("{time:.2}")).collect::<Vec<String>>().join(", "))
    };

    format!("{title}: {iterations} × {average_milliseconds:.3} ms{listed}")
}

pub fn unused_editor_settings_report(removed: u64) -> String {
    format!("Removed {removed} unused settings of editors no workspace shows")
}

fn measured(megabytes: Option<f64>) -> String {
    megabytes.map_or_else(|| UNMEASURED.to_owned(), |amount| format!("{amount:.1}"))
}

fn megabytes(bytes: u64) -> String {
    format!("{:.1}", bytes as f64 / 1_048_576.0)
}

fn named_or_unknown(name: &str) -> String {
    if name.is_empty() { "unknown".to_owned() } else { name.to_owned() }
}

pub fn host_report_lines(
    system: &str,
    hardware: &str,
    graphics: &str,
    memory_bytes: u64,
    project: &str,
) -> Vec<String> {
    let gibibyte = 1024.0 * 1024.0 * 1024.0;
    let memory_gibibytes = memory_bytes as f64 / gibibyte;

    vec![
        format!("macOS {system}"),
        format!("Mac: {}", named_or_unknown(hardware)),
        format!("GPU: {}", named_or_unknown(graphics)),
        format!("Memory: {memory_gibibytes:.0} GB"),
        format!("Project: {project}"),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_memory_report_says_what_was_measured_and_what_was_not() {
        let parts = MemoryReportParts {
            footprint_megabytes: Some(412.25),
            peak_footprint_megabytes: None,
            heap_megabytes: 120.0,
            gpu_megabytes: Some(64.0),
            meshes: 3,
            mesh_bytes: 1_048_576,
            vertices: 120,
            triangles: 60,
            reference_images: 2,
            reference_image_bytes: 2_097_152,
            undo_steps: 7,
            undo_bytes: 0,
        };

        assert_eq!(
            memory_statistics_report(parts),
            "Memory Statistics: footprint 412.2 MiB (peak — MiB), heap in use 120.0 MiB, GPU 64.0 MiB, \
3 meshes 1.0 MiB (120 vertices, 60 triangles), 2 reference images 2.0 MiB, 7 undo steps 0.0 MiB"
        );
    }

    #[test]
    fn the_heap_report_says_what_the_app_measures_itself() {
        let parts = HeapReportParts {
            footprint_megabytes: None,
            in_use_bytes: 2_097_152,
            peak_bytes: 3_145_728,
            vertices: 8,
            triangles: 12,
        };

        assert_eq!(
            heap_statistics_report(parts),
            "Memory Statistics: heap in use 2.0 MiB (peak 3.0 MiB), footprint — MiB, 8 vertices, 12 triangles"
        );
    }

    #[test]
    fn the_host_report_names_every_part_and_says_unknown_where_the_host_cannot_tell() {
        assert_eq!(
            host_report_lines("Version 15.0", "", "Apple M1", 17_179_869_184, "Untitled"),
            vec![
                "macOS Version 15.0".to_owned(),
                "Mac: unknown".to_owned(),
                "GPU: Apple M1".to_owned(),
                "Memory: 16 GB".to_owned(),
                "Project: Untitled".to_owned(),
            ]
        );
    }

    #[test]
    fn the_redraw_report_lists_each_run_only_when_it_is_asked_for() {
        assert_eq!(redraw_timer_report("Draw", 10, 1.2345, Vec::new()), "Draw: 10 × 1.234 ms");
        assert_eq!(redraw_timer_report("Draw", 2, 1.0, vec![1.005, 0.995]), "Draw: 2 × 1.000 ms (1.00, 0.99)");
    }
}
