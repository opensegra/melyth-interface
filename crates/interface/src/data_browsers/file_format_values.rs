use melyth_action_values::io::export::{
    ALL_FBX_OBJECT_TYPES, EvaluationMode, ExportEvaluation, ExportPathMode, FbxArmatureNodeType, FbxBatchMode,
    FbxObjectType, FbxScaleOptions, FbxSmoothing, IoAxis, VertexColorSpace,
};
use melyth_action_values::io::import::motion_capture::{MotionCaptureRotation, MotionCaptureTarget};
use melyth_action_values::io::import::{GltfBoneHeuristic, GltfShading, MaterialNameCollision};
use melyth_action_values::modifiers::triangulate_choices::{TriangulateNgonMethod, TriangulateQuadMethod};
use melyth_action_values::rigging::usd_settings::{
    UsdMaterialPurpose, UsdPropertyImportMode, UsdSceneUnits, UsdSubdivisionExport, UsdTextureExportMode,
    UsdTextureImportMode, UsdTextureNameCollision, UsdXformOpMode, UsdzDownscaleSize,
};
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::options_windows::option_rows::OPTIONS_LIST_PREFIX;
use crate::view_state::file_format_settings::{FileFormatSettings, OBJECT_TYPE_PREFIX, object_type_field};

const EVALUATION_MODE: &str = "evaluation_mode";
const OBJECT_TYPES: &str = "object_types";
const COMPRESSOR_TEXT: &str = "gltf.gltfpack_missing";
const COMPRESSOR_MISSING: &str = "gltfpack is not installed";
const AXIS_FIELDS: [&str; 6] = [
    "forward_axis",
    "up_axis",
    "axis_forward",
    "axis_up",
    "export_global_forward_selection",
    "export_global_up_selection",
];
const BONE_AXIS_FIELDS: [&str; 2] = ["primary_bone_axis", "secondary_bone_axis"];
const LISTED_FIELDS: [&str; 26] = [
    "apply_scale_options",
    "armature_nodetype",
    "batch_mode",
    "bone_heuristic",
    "colors_type",
    "convert_scene_units",
    EVALUATION_MODE,
    "export_colors",
    "export_eval_mode",
    "export_subdivision",
    "export_textures_mode",
    "import_colors",
    "import_shading",
    "import_textures_mode",
    "mesh_smooth_type",
    "mtl_name_collision_mode",
    "mtl_purpose",
    "ngon_method",
    "path_mode",
    "property_import_mode",
    "quad_method",
    "rotate_mode",
    "target",
    "tex_name_collision_mode",
    "usdz_downscale_size",
    "xform_op_mode",
];

fn titled_entries<Variant: FieldReflect + Copy>(title_of: fn(Variant) -> &'static str) -> Vec<ListedEntry> {
    Variant::variant_names()
        .iter()
        .filter_map(|name| {
            let variant = Variant::from_shown(&ShownValue::Choice((*name).to_owned()))?;

            Some(listed_entry(name, title_of(variant)))
        })
        .collect()
}

fn listed_entry(id: &str, label: &str) -> ListedEntry {
    ListedEntry { id: id.to_owned(), label: label.to_owned(), enabled: true, ..ListedEntry::default() }
}

fn quad_method_title(method: TriangulateQuadMethod) -> &'static str {
    match method {
        TriangulateQuadMethod::Beauty => "Beauty",
        TriangulateQuadMethod::Fixed => "Fixed",
        TriangulateQuadMethod::FixedAlternate => "Fixed Alternate",
        TriangulateQuadMethod::ShortestDiagonal => "Shortest Diagonal",
        TriangulateQuadMethod::LongestDiagonal => "Longest Diagonal",
    }
}

fn ngon_method_title(method: TriangulateNgonMethod) -> &'static str {
    match method {
        TriangulateNgonMethod::Beauty => "Beauty",
        TriangulateNgonMethod::Clip => "Clip",
    }
}

fn entries_of(settings: &FileFormatSettings, field: &str) -> Vec<ListedEntry> {
    match field {
        EVALUATION_MODE if matches!(settings, FileFormatSettings::ExportStl(_)) => {
            titled_entries(ExportEvaluation::title)
        }
        EVALUATION_MODE => titled_entries(EvaluationMode::title),
        "quad_method" => titled_entries(quad_method_title),
        "ngon_method" => titled_entries(ngon_method_title),
        "apply_scale_options" => titled_entries(FbxScaleOptions::title),
        "armature_nodetype" => titled_entries(FbxArmatureNodeType::title),
        "batch_mode" => titled_entries(FbxBatchMode::title),
        "bone_heuristic" => titled_entries(GltfBoneHeuristic::title),
        "colors_type" | "export_colors" | "import_colors" => titled_entries(VertexColorSpace::title),
        "convert_scene_units" => titled_entries(UsdSceneUnits::title),
        "export_eval_mode" => titled_entries(ExportEvaluation::title),
        "export_subdivision" => titled_entries(UsdSubdivisionExport::title),
        "export_textures_mode" => titled_entries(UsdTextureExportMode::title),
        "import_shading" => titled_entries(GltfShading::title),
        "import_textures_mode" => titled_entries(UsdTextureImportMode::title),
        "mesh_smooth_type" => titled_entries(FbxSmoothing::title),
        "mtl_name_collision_mode" => titled_entries(MaterialNameCollision::title),
        "mtl_purpose" => titled_entries(UsdMaterialPurpose::title),
        "path_mode" => titled_entries(ExportPathMode::title),
        "property_import_mode" => titled_entries(UsdPropertyImportMode::title),
        "rotate_mode" => titled_entries(MotionCaptureRotation::title),
        "target" => titled_entries(MotionCaptureTarget::title),
        "tex_name_collision_mode" => titled_entries(UsdTextureNameCollision::title),
        "usdz_downscale_size" => titled_entries(UsdzDownscaleSize::title),
        "xform_op_mode" => titled_entries(UsdXformOpMode::title),
        field if AXIS_FIELDS.contains(&field) => titled_entries(IoAxis::title),
        field if BONE_AXIS_FIELDS.contains(&field) => titled_entries(IoAxis::bone_axis_title),
        _ => Vec::new(),
    }
}

fn object_type_entries() -> Vec<ListedEntry> {
    ALL_FBX_OBJECT_TYPES
        .into_iter()
        .map(|kind| {
            let field = object_type_field(kind);

            listed_entry(field.trim_start_matches(OBJECT_TYPE_PREFIX), FbxObjectType::title(kind))
        })
        .collect()
}

pub fn file_format_values(settings: &FileFormatSettings) -> AppWindowSnapshot {
    let mut snapshot = AppWindowSnapshot::default();

    settings.fields().visit_fields("", &mut |field, shown| {
        snapshot.values.insert(field.to_owned(), shown);
    });

    for field in LISTED_FIELDS.into_iter().chain(AXIS_FIELDS).chain(BONE_AXIS_FIELDS) {
        if snapshot.values.contains_key(field) {
            snapshot = snapshot.with_list(&format!("{OPTIONS_LIST_PREFIX}{field}"), entries_of(settings, field));
        }
    }

    for kind in ALL_FBX_OBJECT_TYPES {
        if let Some(written) = settings.writes_object_type(kind) {
            snapshot.values.insert(object_type_field(kind), ShownValue::Flag(written));
        }
    }

    match settings {
        FileFormatSettings::ExportFbx(_) => {
            snapshot.with_list(&format!("{OPTIONS_LIST_PREFIX}{OBJECT_TYPES}"), object_type_entries())
        }
        FileFormatSettings::ExportGltf(_) => snapshot.with_text(COMPRESSOR_TEXT, COMPRESSOR_MISSING),
        _ => snapshot,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view_state::file_select_operation::{FileSelectFormat, FileSelectOperation};

    #[test]
    fn every_choice_field_of_a_format_lists_the_value_it_holds() {
        for format in FileSelectFormat::ALL {
            for operation in [FileSelectOperation::Import(format), FileSelectOperation::Export(format)] {
                let Some(settings) = FileFormatSettings::of_operation(&operation) else { continue };
                let values = file_format_values(&settings);

                for field in LISTED_FIELDS.into_iter().chain(AXIS_FIELDS).chain(BONE_AXIS_FIELDS) {
                    if !values.values.contains_key(field) {
                        continue;
                    }

                    let listed = values.list(&format!("{OPTIONS_LIST_PREFIX}{field}"));

                    assert!(listed.iter().any(|entry| entry.id == values.choice(field)), "{operation:?} {field}");
                }
            }
        }
    }
}
