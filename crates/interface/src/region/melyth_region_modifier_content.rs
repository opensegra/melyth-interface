use crate::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_LAYERS_KEY, FALLOFF_CURVE_KEY, PROFILE_KEY, PROJECTORS_KEY, modifier_widget_key,
};
use crate::panels::properties_content::{CurveContent, CurveWidgetOwner, ListContent, PropertiesContent};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preferences::mapping_edits::CurveMappingOwner;
use melyth_action_values::document::preferences::profile_edits::ProfileOwner;
use melyth_interface_draw::layout_tree::CurvePoints;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::editing_mesh_core::mesh_attribute_edits::mesh_attribute_reads::MeshAttributeReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_element_core::widget_listings::curve_profile_listings;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::region::live_property_reading::live_property_of;
use crate::region::path_key_quoting::quoted;
use melyth_nodes::modifiers::gpu_subdivision::has_split_normals;

pub const MODIFIER_CURVE_OWNER: &str = "modifier";
pub const CURVE_MAPPING_PREFIX: &str = "curve_mapping.";
pub const CURVE_PROFILE_PREFIX: &str = "curve_profile.";

const EDIT_MODE_FACT: &str = "properties_editor.object_in_edit_mode";
const MESH_FACT: &str = "properties_editor.object_is_mesh";
const HAIR_CURVES_FACT: &str = "properties_editor.object_is_hair_curves";
const SKIN_DATA_FACT: &str = "properties_editor.object_has_skin_data";
const RESHAPE_SOURCE_FACT: &str = "properties_editor.has_reshape_source";
const PROJECTOR_CAMERA_FIELD: &str = "projector_has_camera";
const CAMERA_DATA_TAB: &str = "data.camera";
const GPU_SUBDIVISION_REFUSED_KEY: &str = "gpu_subdivision_refused";
const GPU_SUBDIVISION_REFUSED_TEXT: &str = "Sharp edges or custom normals detected, disabling GPU subdivision";
const FACE_COUNT_KEY: &str = "face_count";

struct ShownModifier {
    index: usize,
    struct_name: &'static str,
    path: String,
    falloff: Option<CurveContent>,
}

pub fn modifier_control_id(prefix: &str, part: PartId, index: usize) -> String {
    format!("{prefix}{MODIFIER_CURVE_OWNER}.{}.{index}", part.0)
}

fn grouped_thousands(count: i64) -> String {
    let digits = count.unsigned_abs().to_string();
    let mut grouped = String::with_capacity(digits.len() + digits.len() / 3);

    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            grouped.push(',');
        }

        grouped.push(digit);
    }

    if count < 0 { format!("-{grouped}") } else { grouped }
}

fn shown_text(engine: &EngineSnapshot, path: &str) -> Option<String> {
    match live_property_of(engine, path).value {
        ShownValue::Text(text) | ShownValue::Choice(text) => Some(text),
        _ => None,
    }
}

fn shown_whole(engine: &EngineSnapshot, path: &str) -> Option<i64> {
    match live_property_of(engine, path).value {
        ShownValue::Whole(whole) => Some(whole),
        ShownValue::Real(real) => Some(real as i64),
        _ => None,
    }
}

fn profile_curve_of(engine: &EngineSnapshot, part: PartId, index: usize) -> Option<CurveContent> {
    let owner = ProfileOwner::Modifier { part: part.0, index: index as u32 };
    let listings = curve_profile_listings(engine.project());
    let listing = listings.iter().find(|listing| listing.owner == owner)?;
    let profile = &listing.profile;
    let [x_min, x_max, y_min, y_max] = profile.view;

    Some(CurveContent {
        control_id: modifier_control_id(CURVE_PROFILE_PREFIX, part, index),
        owner: CurveWidgetOwner::Profile(owner),
        curves: vec![CurvePoints {
            points: profile.points.iter().map(|point| [point.position.x, point.position.y]).collect(),
            selected: profile.points.iter().map(|point| point.select).collect(),
        }],
        active_curve: 0,
        view: [x_min, y_min, x_max, y_max],
    })
}

fn gpu_subdivision_refused(engine: &EngineSnapshot, part: PartId) -> bool {
    engine.solved_facts().draws_subdivision_on_gpu()
        && engine.solved_facts().stack_source(part).is_some_and(|source| has_split_normals(&source))
}

fn add_projectors(engine: &EngineSnapshot, shown: &ShownModifier, content: &mut PropertiesContent) {
    let count = shown_whole(engine, &format!("{}.projector_count", shown.path)).unwrap_or_default().max(0);
    let names: Vec<String> = (0..count)
        .map(|place| shown_text(engine, &format!("{}.projectors[{place}].object", shown.path)).unwrap_or_default())
        .collect();
    let has_camera = engine
        .project()
        .parts()
        .iter()
        .any(|candidate| names.contains(&candidate.name) && candidate.kind.data_tab() == CAMERA_DATA_TAB);

    content.local_values.push((format!("{}.{PROJECTOR_CAMERA_FIELD}", shown.path), ShownValue::Flag(has_camera)));
    content.add_list((
        modifier_widget_key(shown.index, PROJECTORS_KEY),
        ListContent { rows: names, active: None, arrival: None },
    ));
}

fn add_cache_file(engine: &EngineSnapshot, shown: &ShownModifier, content: &mut PropertiesContent) {
    let Some(name) = shown_text(engine, &format!("{}.{CACHE_FILE_KEY}", shown.path)) else { return };
    let Some(cache_file) = engine.project().cache_files().iter().find(|found| found.name == name) else { return };

    content.panel_roots.push((
        modifier_widget_key(shown.index, CACHE_FILE_KEY),
        format!("cache_files[\"{}\"]", quoted(&cache_file.name)),
    ));
    content.add_list((
        modifier_widget_key(shown.index, CACHE_LAYERS_KEY),
        ListContent {
            rows: cache_file.layers.iter().map(|layer| layer.filepath.clone()).collect(),
            active: cache_file.active_layer.filter(|active| *active < cache_file.layers.len()),
            arrival: None,
        },
    ));
}

fn shown_modifiers_of(engine: &EngineSnapshot, part: PartId) -> Vec<ShownModifier> {
    let Some(found) = engine.project().parts().by_id(part) else {
        return Vec::new();
    };

    let object = format!("objects[\"{}\"]", quoted(&found.name));

    found
        .modifiers
        .iter()
        .enumerate()
        .map(|(index, modifier)| ShownModifier {
            index,
            struct_name: modifier.settings.struct_name(),
            path: format!("{object}.modifiers[\"{}\"]", quoted(&modifier.name)),
            falloff: modifier.falloff_curve.as_ref().map(|mapping| CurveContent {
                control_id: modifier_control_id(CURVE_MAPPING_PREFIX, part, index),
                owner: CurveWidgetOwner::Mapping(CurveMappingOwner::Modifier { part: part.0, index: index as u32 }),
                curves: mapping
                    .curves
                    .iter()
                    .map(|map| CurvePoints {
                        points: map.points.iter().map(|point| [point.x, point.y]).collect(),
                        selected: map.points.iter().map(|point| point.selected).collect(),
                    })
                    .collect(),
                active_curve: mapping.active_curve,
                view: [mapping.view.x_min, mapping.view.y_min, mapping.view.x_max, mapping.view.y_max],
            }),
        })
        .collect()
}

fn add_object_facts(
    engine: &EngineSnapshot,
    part: PartId,
    mode: ViewportMode,
    has_skin: bool,
    content: &mut PropertiesContent,
) {
    let project = engine.project();
    let kind = project.parts().by_id(part).map(|found| &found.kind);
    let has_reshape_source = project.selection().selected.iter().any(|selected| *selected != part);
    let facts = [
        (EDIT_MODE_FACT, mode == ViewportMode::Edit),
        (MESH_FACT, kind.is_some_and(|found| found.is_mesh())),
        (HAIR_CURVES_FACT, kind.is_some_and(|found| found.is_hair_curves())),
        (RESHAPE_SOURCE_FACT, has_reshape_source),
    ];

    content.local_values.extend(facts.map(|(path, holds)| (path.to_owned(), ShownValue::Flag(holds))));

    if has_skin {
        let has_skin_data = engine.mesh_attribute_layers(Some(part.0)).is_some_and(|layers| layers.has_skin_data);

        content.local_values.push((SKIN_DATA_FACT.to_owned(), ShownValue::Flag(has_skin_data)));
    }
}

pub fn add_modifier_content(
    engine: &EngineSnapshot,
    part: Option<PartId>,
    mode: ViewportMode,
    content: &mut PropertiesContent,
) {
    let Some(part) = part else { return };

    let shown_modifiers = shown_modifiers_of(engine, part);
    let has_skin = shown_modifiers.iter().any(|shown| shown.struct_name == "SkinModifier");

    add_object_facts(engine, part, mode, has_skin, content);

    for shown in shown_modifiers {
        if let Some(falloff) = shown.falloff.clone() {
            content.curves.push((modifier_widget_key(shown.index, FALLOFF_CURVE_KEY), falloff));
        }

        match shown.struct_name {
            "BevelModifier" => {
                if let Some(profile) = profile_curve_of(engine, part, shown.index) {
                    content.curves.push((modifier_widget_key(shown.index, PROFILE_KEY), profile));
                }
            }
            "DecimateModifier" => {
                if let Some(count) = shown_whole(engine, &format!("{}.{FACE_COUNT_KEY}", shown.path)) {
                    content.computed_texts.push((
                        modifier_widget_key(shown.index, FACE_COUNT_KEY),
                        format!("Face Count: {}", grouped_thousands(count)),
                    ));
                }
            }
            "SubsurfModifier" => {
                if gpu_subdivision_refused(engine, part) {
                    content.computed_texts.push((
                        modifier_widget_key(shown.index, GPU_SUBDIVISION_REFUSED_KEY),
                        GPU_SUBDIVISION_REFUSED_TEXT.to_owned(),
                    ));
                }
            }
            "UVProjectModifier" => add_projectors(engine, &shown, content),
            "MeshSequenceCacheModifier" => add_cache_file(engine, &shown, content),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn face_counts_group_their_thousands() {
        assert_eq!(grouped_thousands(0), "0");
        assert_eq!(grouped_thousands(999), "999");
        assert_eq!(grouped_thousands(1024), "1,024");
        assert_eq!(grouped_thousands(-1_234_567), "-1,234,567");
    }
}
