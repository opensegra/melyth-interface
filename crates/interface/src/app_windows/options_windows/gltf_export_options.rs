use melyth_action_values::io::export::gltf::GltfAnimationMerge;
use melyth_action_values::io::export::gltf::GltfAnimationMode;
use melyth_action_values::io::export::gltf::GltfExportFormat;
use melyth_action_values::io::export::gltf::GltfImageFormat;
use melyth_action_values::io::export::gltf::GltfLightingMode;
use melyth_action_values::io::export::gltf::GltfMaterialExport;
use melyth_action_values::io::export::gltf::GltfMeshoptExtension;
use melyth_action_values::io::export::gltf::GltfNegativeFrames;
use melyth_action_values::io::export::gltf::GltfSamplingFallback;
use melyth_action_values::io::export::gltf::GltfVertexColorSource;
use melyth_action_values::io::export::gltf::GltfpackPositionType;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_prefixed_typed_table;
use crate::app_windows::options_windows::option_rows::typed_options;
use crate::panels::panel_row::{PanelLayout, RegionLayout};

const GLTF_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_gltf_export.tsv");

fn gltf_choice_options(field: &str) -> Vec<ChoiceOption> {
    match field {
        "export_format" => typed_options(&GltfExportFormat::LISTED, GltfExportFormat::title),
        "export_vertex_color" => typed_options(&GltfVertexColorSource::ALL, GltfVertexColorSource::title),
        "export_import_convert_lighting_mode" => typed_options(&GltfLightingMode::ALL, GltfLightingMode::title),
        "export_materials" => typed_options(&GltfMaterialExport::ALL, GltfMaterialExport::title),
        "export_image_format" => typed_options(&GltfImageFormat::ALL, GltfImageFormat::title),
        "export_meshopt_extension" => typed_options(&GltfMeshoptExtension::ALL, GltfMeshoptExtension::title),
        "export_gltfpack_vpi" => typed_options(&GltfpackPositionType::ALL, GltfpackPositionType::title),
        "export_animation_mode" => typed_options(&GltfAnimationMode::ALL, GltfAnimationMode::title),
        "export_merge_animation" => typed_options(&GltfAnimationMerge::ALL, GltfAnimationMerge::title),
        "export_negative_frame" => typed_options(&GltfNegativeFrames::ALL, GltfNegativeFrames::title),
        "export_sampling_interpolation_fallback" => {
            typed_options(&GltfSamplingFallback::ALL, GltfSamplingFallback::title)
        }
        _ => Vec::new(),
    }
}

pub fn gltf_export_panels(snapshot: &AppWindowSnapshot, prefix: &str) -> Vec<PanelLayout> {
    form_of_prefixed_typed_table(GLTF_EXPORT_FORM, snapshot, prefix, gltf_choice_options).panels.into_vec()
}

pub fn gltf_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_prefixed_typed_table(GLTF_EXPORT_FORM, snapshot, "", gltf_choice_options)
}
