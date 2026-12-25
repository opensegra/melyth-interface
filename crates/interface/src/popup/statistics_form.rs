use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::popup::form_rows::FormRow;
use crate::popup::form_rows::FormSpec;

pub const STATISTICS_WIDTH_POINTS: f32 = 300.0;
pub const UNKNOWN_READING: &str = "\u{2014}";
pub const PROCESS_HEADING: &str = "Process, as the system measures it";
pub const ALLOCATOR_HEADING: &str = "Counted by the engine's own allocator";
pub const REGIONS_HEADING: &str = "Measured in the process's memory regions";
pub const UNCOUNTED_HEADING: &str = "Outside the footprint";
const BYTES_PER_MEBIBYTE: f64 = 1_048_576.0;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(description = "The process's memory by region kind in bytes, from the latest walk of its memory regions.")]
pub struct StatisticsRegionBytes {
    pub malloc_dirty_bytes: u64,
    pub surface_bytes: u64,
    pub driver_bytes: u64,
    pub framework_bytes: u64,
    pub unlabelled_bytes: u64,
    pub stack_bytes: u64,
    pub code_resident_bytes: u64,
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[schemars(
    description = "The plain figures the System Statistics popup shows: process memory and load, the engine's memory, memory by region kind, frame timing and scene counts."
)]
pub struct SystemStatisticsFigures {
    pub footprint_megabytes: Option<f64>,
    pub peak_megabytes: Option<f64>,
    pub processor_percent: Option<f64>,
    pub heap_megabytes: Option<f64>,
    pub gpu_megabytes: Option<f64>,
    pub graphics_megabytes: Option<f64>,
    pub engine_heap_bytes: Option<u64>,
    pub engine_heap_peak_bytes: Option<u64>,
    pub image_count: Option<u64>,
    pub image_bytes: Option<u64>,
    pub regions: Option<StatisticsRegionBytes>,
    pub frame_milliseconds: Option<f64>,
    pub frames_per_second: Option<i64>,
    pub selected_objects: u64,
    pub objects: u64,
    pub vertices: u64,
    pub triangles: u64,
    pub references: u64,
}

fn mebibytes_of(bytes: u64) -> f64 {
    bytes as f64 / BYTES_PER_MEBIBYTE
}

fn shown_mebibytes(mebibytes: Option<f64>) -> String {
    mebibytes.map_or_else(|| UNKNOWN_READING.to_owned(), |mebibytes| format!("{mebibytes:.1} MiB"))
}

pub fn grouped_count(count: u64) -> String {
    let digits = count.to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);

    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            grouped.push(',');
        }

        grouped.push(digit);
    }

    grouped
}

impl SystemStatisticsFigures {
    fn engine_mebibytes(&self) -> Option<f64> {
        self.engine_heap_bytes.map(mebibytes_of)
    }

    fn region_mebibytes(&self, bytes_of: fn(&StatisticsRegionBytes) -> u64) -> Option<f64> {
        self.regions.as_ref().map(|regions| mebibytes_of(bytes_of(regions)))
    }

    fn heap_outside_the_engine_mebibytes(&self) -> Option<f64> {
        self.heap_megabytes.map(|heap| heap - self.engine_mebibytes().unwrap_or(0.0))
    }

    fn heap_free_mebibytes(&self) -> Option<f64> {
        let malloc_dirty = self.region_mebibytes(|regions| regions.malloc_dirty_bytes)?;

        Some((malloc_dirty - self.heap_megabytes?).max(0.0))
    }

    fn gpu_and_drivers_mebibytes(&self) -> Option<f64> {
        let drivers = self.region_mebibytes(|regions| regions.driver_bytes)?;

        Some(self.graphics_megabytes? + drivers)
    }

    fn other_mebibytes(&self) -> Option<f64> {
        let footprint = self.footprint_megabytes?;
        let regions = self.regions.as_ref()?;
        let counted = regions.malloc_dirty_bytes
            + regions.surface_bytes
            + regions.driver_bytes
            + regions.framework_bytes
            + regions.unlabelled_bytes
            + regions.stack_bytes;

        Some((footprint - mebibytes_of(counted) - self.graphics_megabytes.unwrap_or(0.0)).max(0.0))
    }

    fn images_reading(&self) -> String {
        match (self.image_count, self.image_bytes) {
            (Some(count), Some(bytes)) => format!("{count} \u{b7} {:.1} MiB", mebibytes_of(bytes)),
            _ => UNKNOWN_READING.to_owned(),
        }
    }

    pub fn statistics_form(&self) -> FormSpec {
        let heading = |text: &str| FormRow::Heading { text: text.to_owned() };
        let reading = |key: &str, label: &str, shown: String, indented: bool| FormRow::Reading {
            key: key.to_owned(),
            label: label.to_owned(),
            reading: shown,
            indented,
        };
        let mebibytes = |key: &str, label: &str, figure: Option<f64>, indented: bool| {
            reading(key, label, shown_mebibytes(figure), indented)
        };

        let rows = vec![
            heading(PROCESS_HEADING),
            mebibytes("memory", "Footprint", self.footprint_megabytes, false),
            mebibytes("peak_memory", "Peak footprint", self.peak_megabytes, false),
            reading(
                "cpu",
                "CPU",
                self.processor_percent
                    .map_or_else(|| UNKNOWN_READING.to_owned(), |percent| format!("{}%", percent.round() as i64)),
                false,
            ),
            heading(ALLOCATOR_HEADING),
            mebibytes("engine_data", "Memory in use", self.engine_mebibytes(), false),
            reading("reference_images", "Reference images", self.images_reading(), true),
            mebibytes("engine_peak", "Peak memory in use", self.engine_heap_peak_bytes.map(mebibytes_of), true),
            heading(REGIONS_HEADING),
            mebibytes("interface_heap", "Heap, outside the engine", self.heap_outside_the_engine_mebibytes(), false),
            mebibytes("heap_free", "Free space in the heap", self.heap_free_mebibytes(), false),
            mebibytes("gpu_and_drivers", "GPU and drivers", self.gpu_and_drivers_mebibytes(), false),
            mebibytes("metal_reserved", "Reserved by Metal", self.gpu_megabytes, true),
            mebibytes(
                "drawing_surfaces",
                "Drawing surfaces",
                self.region_mebibytes(|regions| regions.surface_bytes),
                false,
            ),
            mebibytes(
                "frameworks",
                "Frameworks and libraries",
                self.region_mebibytes(|regions| regions.framework_bytes),
                false,
            ),
            mebibytes(
                "unlabelled",
                "Unlabelled allocations",
                self.region_mebibytes(|regions| regions.unlabelled_bytes),
                false,
            ),
            mebibytes("thread_stacks", "Thread stacks", self.region_mebibytes(|regions| regions.stack_bytes), false),
            mebibytes("other", "Other", self.other_mebibytes(), false),
            heading(UNCOUNTED_HEADING),
            mebibytes(
                "code_resident",
                "Code, resident",
                self.region_mebibytes(|regions| regions.code_resident_bytes),
                false,
            ),
            heading("Rendering"),
            reading(
                "mean_frame",
                "Mean frame",
                self.frame_milliseconds
                    .map_or_else(|| UNKNOWN_READING.to_owned(), |milliseconds| format!("{milliseconds:.2} ms")),
                false,
            ),
            reading(
                "frames_per_second",
                "Frames in the last second",
                self.frames_per_second.map_or_else(|| UNKNOWN_READING.to_owned(), |frames| frames.to_string()),
                false,
            ),
            heading("Scene"),
            reading(
                "objects",
                "Objects",
                format!("{} selected of {}", grouped_count(self.selected_objects), grouped_count(self.objects)),
                false,
            ),
            reading("vertices", "Vertices", grouped_count(self.vertices), false),
            reading("triangles", "Triangles", grouped_count(self.triangles), false),
            reading("references", "References", grouped_count(self.references), false),
        ];

        FormSpec { title: None, rows, width_points: Some(STATISTICS_WIDTH_POINTS) }
    }
}
