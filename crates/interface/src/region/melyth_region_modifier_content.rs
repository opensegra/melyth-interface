use crate::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_LAYERS_KEY, FALLOFF_CURVE_KEY, PROFILE_KEY, PROJECTORS_KEY, modifier_ramp_key,
    modifier_widget_key,
};
use crate::panels::properties_content::{CurveContent, CurveWidgetOwner, ListContent, PropertiesContent};
use melyth_action_values::curve_mapping::tables::CurveMapping;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preferences::mapping_edits::CurveMappingOwner;
use melyth_action_values::document::preferences::profile_edits::ProfileOwner;
use melyth_engine_session::part_modifier_facts::{ModifierFacts, PartModifierFacts};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::CurvePoints;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::region::color_ramp_content::add_modifier_ramp;
use crate::region::live_property_reading::live_property_of;
use crate::region::path_key_quoting::quoted;

pub const MODIFIER_CURVE_OWNER: &str = "modifier";
pub const CURVE_MAPPING_PREFIX: &str = "curve_mapping.";
pub const CURVE_PROFILE_PREFIX: &str = "curve_profile.";

const EDIT_MODE_FACT: &str = "properties_editor.object_in_edit_mode";
const MESH_FACT: &str = "properties_editor.object_is_mesh";
const HAIR_CURVES_FACT: &str = "properties_editor.object_is_hair_curves";
const SKIN_DATA_FACT: &str = "properties_editor.object_has_skin_data";
const RESHAPE_SOURCE_FACT: &str = "properties_editor.has_reshape_source";
const PROJECTOR_CAMERA_FIELD: &str = "projector_has_camera";
const GPU_SUBDIVISION_REFUSED_KEY: &str = "gpu_subdivision_refused";
const GPU_SUBDIVISION_REFUSED_TEXT: &str = "Sharp edges or custom normals detected, disabling GPU subdivision";
const FACE_COUNT_KEY: &str = "face_count";

struct ShownModifier<'facts> {
    index: usize,
    path: String,
    facts: &'facts ModifierFacts,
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

fn shown_text(engine: &dyn SnapshotReads, path: &str) -> Option<String> {
    match live_property_of(engine, path).value {
        ShownValue::Text(text) | ShownValue::Choice(text) => Some(text),
        _ => None,
    }
}

fn shown_whole(engine: &dyn SnapshotReads, path: &str) -> Option<i64> {
    match live_property_of(engine, path).value {
        ShownValue::Whole(whole) => Some(whole),
        ShownValue::Real(real) => Some(real as i64),
        _ => None,
    }
}

fn profile_curve_of(part: PartId, shown: &ShownModifier<'_>) -> Option<CurveContent> {
    let index = shown.index;
    let owner = ProfileOwner::Modifier { part: part.0, index: index as u32 };
    let profile = shown.facts.bevel_profile.as_ref()?;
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

pub fn mapping_curve_content(control_id: String, owner: CurveMappingOwner, mapping: &CurveMapping) -> CurveContent {
    CurveContent {
        control_id,
        owner: CurveWidgetOwner::Mapping(owner),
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
    }
}

fn falloff_curve_of(part: PartId, shown: &ShownModifier<'_>) -> Option<CurveContent> {
    let index = shown.index;
    let mapping = shown.facts.falloff_curve.as_ref()?;
    let owner = CurveMappingOwner::Modifier { part: part.0, index: index as u32 };

    Some(mapping_curve_content(modifier_control_id(CURVE_MAPPING_PREFIX, part, index), owner, mapping))
}

fn add_projectors(engine: &dyn SnapshotReads, shown: &ShownModifier<'_>, content: &mut PropertiesContent) {
    let count = shown_whole(engine, &format!("{}.projector_count", shown.path)).unwrap_or_default().max(0);
    let names: Vec<String> = (0..count)
        .map(|place| shown_text(engine, &format!("{}.projectors[{place}].object", shown.path)).unwrap_or_default())
        .collect();
    let has_camera = engine.names_a_camera(&names);

    content.local_values.push((format!("{}.{PROJECTOR_CAMERA_FIELD}", shown.path), ShownValue::Flag(has_camera)));
    content.add_list((
        modifier_widget_key(shown.index, PROJECTORS_KEY),
        ListContent { rows: names, active: None, arrival: None, checks: Vec::new() },
    ));
}

fn add_cache_file(engine: &dyn SnapshotReads, shown: &ShownModifier<'_>, content: &mut PropertiesContent) {
    let Some(name) = shown_text(engine, &format!("{}.{CACHE_FILE_KEY}", shown.path)) else { return };
    let Some(cache_file) = engine.cache_file_facts(&name) else { return };

    content
        .panel_roots
        .push((modifier_widget_key(shown.index, CACHE_FILE_KEY), format!("cache_files[\"{}\"]", quoted(&name))));
    content.add_list((
        modifier_widget_key(shown.index, CACHE_LAYERS_KEY),
        ListContent {
            rows: cache_file.layers.names,
            active: cache_file.layers.active,
            arrival: None,
            checks: Vec::new(),
        },
    ));
}

fn shown_modifiers_of(facts: &PartModifierFacts) -> Vec<ShownModifier<'_>> {
    let object = format!("objects[\"{}\"]", quoted(&facts.object_name));

    facts
        .modifiers
        .iter()
        .enumerate()
        .map(|(index, modifier)| ShownModifier {
            index,
            path: format!("{object}.modifiers[\"{}\"]", quoted(&modifier.name)),
            facts: modifier,
        })
        .collect()
}

fn add_object_facts(facts: &PartModifierFacts, mode: ViewportMode, content: &mut PropertiesContent) {
    let shown = [
        (EDIT_MODE_FACT, mode == ViewportMode::Edit),
        (MESH_FACT, facts.is_mesh),
        (HAIR_CURVES_FACT, facts.is_hair_curves),
        (RESHAPE_SOURCE_FACT, facts.has_reshape_source),
    ];

    content.local_values.extend(shown.map(|(path, holds)| (path.to_owned(), ShownValue::Flag(holds))));

    if facts.modifiers.iter().any(|modifier| modifier.struct_name == "SkinModifier") {
        content.local_values.push((SKIN_DATA_FACT.to_owned(), ShownValue::Flag(facts.has_skin_data)));
    }
}

pub fn add_modifier_content(
    engine: &dyn SnapshotReads,
    part: Option<PartId>,
    mode: ViewportMode,
    content: &mut PropertiesContent,
) {
    let Some(part) = part else { return };

    let facts = engine.part_modifier_facts(part);

    add_object_facts(&facts, mode, content);

    for shown in shown_modifiers_of(&facts) {
        if let Some(falloff) = falloff_curve_of(part, &shown) {
            content.curves.push((modifier_widget_key(shown.index, FALLOFF_CURVE_KEY), falloff));
        }

        for (ramp, band) in &shown.facts.color_ramps {
            let family = modifier_ramp_key(&shown.path, ramp.field_path());

            add_modifier_ramp(family, (part, shown.index as u32, *ramp), band, content);
        }

        match shown.facts.struct_name.as_str() {
            "BevelModifier" => {
                if let Some(profile) = profile_curve_of(part, &shown) {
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
            "SubsurfModifier" if facts.refuses_gpu_subdivision => {
                content.computed_texts.push((
                    modifier_widget_key(shown.index, GPU_SUBDIVISION_REFUSED_KEY),
                    GPU_SUBDIVISION_REFUSED_TEXT.to_owned(),
                ));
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
