use crate::region::live_property_reading::live_property_of;
use crate::viewport_chrome::setting_path::DEGREES_SUFFIX;
use crate::viewport_chrome::setting_path::{ViewAreaField, parse_view_area_field};
use crate::viewport_chrome::sidebar_view_panels::{
    CAMERA_TO_VIEW_PATH, LOCAL_CAMERA_ON_PATH, LOCAL_COLLECTIONS_PATH, QUAD_CLIPS_PATH, QUAD_LOCKS_PATH,
    QUAD_SHOWN_PATH, QUAD_SYNCS_PATH, RENDER_REGION_PATH, STEREO_PREFIX, custom_property_path, meta_element_path,
    meta_size_fields, point_median_path,
};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use crate::viewport_chrome::viewport_sidebar_snapshot::{
    CollectionMark, CustomPropertyFacts, CustomPropertyKind, MetaElementFacts, PointMedianFacts,
};
use melyth_action_values::io::export::custom_property::CustomValue;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_document_tools::action_values_requests::point_median::PointMedianField;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::editing_pose_tools::point_median::PointMedianReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_view_layer_core::view_collections::ViewCollectionMark;

pub fn mark_of(mark: ViewCollectionMark) -> CollectionMark {
    match mark {
        ViewCollectionMark::HoldsSelected => CollectionMark::HoldsSelected,
        ViewCollectionMark::HoldsObjects => CollectionMark::HoldsObjects,
        ViewCollectionMark::HoldsNothing => CollectionMark::HoldsNothing,
    }
}

pub fn custom_kind_of(custom_value: &CustomValue) -> (CustomPropertyKind, ShownValue) {
    match custom_value {
        CustomValue::Float(real) => (CustomPropertyKind::Real, ShownValue::Real(*real)),
        CustomValue::Int(whole) => (CustomPropertyKind::Whole, ShownValue::Whole(*whole)),
        CustomValue::Bool(flag) => (CustomPropertyKind::Flag, ShownValue::Flag(*flag)),
        CustomValue::String(text) => (CustomPropertyKind::Text, ShownValue::Text(text.clone())),
        CustomValue::FloatArray(reals) => {
            (CustomPropertyKind::Reals(u8::try_from(reals.len()).unwrap_or(u8::MAX)), ShownValue::Reals(reals.clone()))
        }
        CustomValue::IntArray(wholes) => (
            CustomPropertyKind::Reals(u8::try_from(wholes.len()).unwrap_or(u8::MAX)),
            ShownValue::Reals(wholes.iter().map(|whole| *whole as f64).collect()),
        ),
        CustomValue::BoolArray(_) | CustomValue::DataBlock(_) => (CustomPropertyKind::Other, ShownValue::Missing),
    }
}

pub fn insert_custom_properties(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot) {
    let project = engine.project();
    let Some(part) = project.active_part().and_then(|id| project.parts().by_id(id)) else { return };

    for property in &part.custom_properties {
        let (kind, shown) = custom_kind_of(&property.value);

        panels.values.insert(custom_property_path(&property.name), shown);
        panels.sidebar.custom_properties.push(CustomPropertyFacts { name: property.name.clone(), kind });
    }
}

pub fn insert_point_median(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot, global: bool) {
    let Some(median) = engine.point_median(global) else { return };

    panels.values.insert(point_median_path("location"), ShownValue::Reals(median.location.map(f64::from).to_vec()));

    for (field, real) in
        [("nurbs_weight", median.nurbs_weight), ("softbody_weight", median.softbody_weight), ("radius", median.radius)]
    {
        if let Some(real) = real {
            panels.values.insert(point_median_path(field), ShownValue::Real(f64::from(real)));
        }
    }

    if let Some(tilt) = median.tilt {
        panels.values.insert(
            format!("{}{DEGREES_SUFFIX}", point_median_path("tilt")),
            ShownValue::Real(f64::from(tilt).to_degrees()),
        );
    }

    panels.sidebar.point_median = Some(PointMedianFacts {
        heading: median.heading.clone(),
        points: median.points,
        single: median.control_points == 1,
        nurbs_weight: median.nurbs_weight.is_some(),
        softbody_weight: median.softbody_weight.is_some(),
        radius: median.radius.is_some(),
        tilt: median.tilt.is_some(),
    });
}

pub fn insert_view_values(panels: &mut ViewportPanelsSnapshot, shown: &View) {
    let quad = shown.quad_view;

    panels.values.insert(CAMERA_TO_VIEW_PATH.to_owned(), ShownValue::Flag(shown.lock_settings_shown().camera_to_view));
    panels.values.insert(LOCAL_CAMERA_ON_PATH.to_owned(), ShownValue::Flag(shown.local_camera_settings.is_on));
    panels.values.insert(QUAD_SHOWN_PATH.to_owned(), ShownValue::Flag(quad.is_on));
    panels.values.insert(QUAD_LOCKS_PATH.to_owned(), ShownValue::Flag(quad.locks_rotation));
    panels.values.insert(QUAD_SYNCS_PATH.to_owned(), ShownValue::Flag(quad.syncs_view));
    panels.values.insert(QUAD_CLIPS_PATH.to_owned(), ShownValue::Flag(quad.clips_contents));
    panels.values.insert(LOCAL_COLLECTIONS_PATH.to_owned(), ShownValue::Flag(shown.local_collections().is_some()));
    panels.values.insert(RENDER_REGION_PATH.to_owned(), ShownValue::Flag(shown.render_region.use_border));

    shown.scene_options.overlays.stereo.visit_fields("", &mut |field, stored| {
        let shown_value = match stored {
            ShownValue::Whole(whole) => ShownValue::Real(whole as f64),
            ShownValue::Flag(_) | ShownValue::Real(_) | ShownValue::Choice(_) => stored,
            _ => return,
        };

        if !field.contains('.') {
            panels.values.insert(format!("{STEREO_PREFIX}{field}"), shown_value);
        }
    });
}

pub const RENDER_BORDER_FIELD: &str = "use_render_border";

pub fn apply_view_extra_setting(shown: &mut View, field: &str, shown_value: &ShownValue) -> Option<bool> {
    if field == RENDER_BORDER_FIELD {
        let ShownValue::Flag(used) = shown_value else { return Some(false) };

        shown.set_render_region_used(*used);

        return Some(true);
    }

    let ViewAreaField::Stereo(stereo_field) = parse_view_area_field(field) else { return None };

    let mut overlays = shown.scene_options.overlays;

    if !matches!(shown_value, ShownValue::Flag(_) | ShownValue::Real(_) | ShownValue::Choice(_)) {
        return Some(false);
    }
    if !overlays.stereo.set_field(stereo_field, shown_value) {
        return None;
    }

    shown.set_overlays(overlays);

    Some(true)
}

pub fn point_median_field(named: &str, real: Option<f32>, reals: Option<&Vec<f64>>) -> Option<PointMedianField> {
    let picked = match named {
        "location" => {
            let reals = reals?;

            PointMedianField::Location([0, 1, 2].map(|place| reals.get(place).copied().unwrap_or_default() as f32))
        }
        "nurbs_weight" => PointMedianField::NurbsWeight(real?),
        "softbody_weight" => PointMedianField::SoftbodyWeight(real?),
        "radius" => PointMedianField::Radius(real?),
        "tilt" => PointMedianField::Tilt(real?),
        _ => return None,
    };

    Some(picked)
}

pub fn insert_meta_element(panels: &mut ViewportPanelsSnapshot, engine: &EngineSnapshot) {
    let project = engine.project();
    let Some(metaball) = project.active_part().and_then(|part| project.metaball_of(part)) else { return };

    let quoted = metaball.name.replace('\\', "\\\\").replace('"', "\\\"");
    let root = format!("metaballs[\"{quoted}\"].elements.active");
    if metaball.active_element.is_none() {
        panels.sidebar.meta_element = Some(None);
        return;
    }

    let element_type = match live_property_of(engine, &meta_element_path(&root, "type")).value {
        ShownValue::Choice(chosen) | ShownValue::Text(chosen) => chosen,
        _ => String::new(),
    };
    let fields = ["co", "radius", "stiffness", "type"]
        .into_iter()
        .chain(meta_size_fields(&element_type).iter().map(|(field, _)| *field));

    for field in fields {
        let path = meta_element_path(&root, field);
        let shown = live_property_of(engine, &path).value;

        panels.values.insert(path, shown);
    }

    panels.sidebar.meta_element = Some(Some(MetaElementFacts { root, element_type }));
}
