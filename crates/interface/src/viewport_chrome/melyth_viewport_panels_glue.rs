use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::enum_choices::enum_choices_of;
use crate::panels::panel_definition::{PanelDefinition, PanelsById};
use crate::panels::panel_row::RegionLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_tables::is_workspace_panel;
use crate::panels::properties_content::ListRowOperator;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::live_property_reading::live_property_of;
use crate::region::melyth_region_list_rows::ListRowRequest;
use crate::region::melyth_region_lists::list_row_request;
use crate::region::tab_layout::{property_paths_of, region_layout_of};
use crate::viewport_chrome::automasking_settings::{AUTOMASKING_FIELDS, automasking_path};
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::chrome_mode::{ChromeObjectKind, MeshSelectKind};
use crate::viewport_chrome::mesh_analysis_settings::{MESH_ANALYSIS_FIELDS, mesh_analysis_path};
use crate::viewport_chrome::popover_view_options::DEFAULT_ORIENTATION;
use crate::viewport_chrome::setting_path::{CUSTOM_ORIENTATION_PREFIX, ORIENTATION_SLOT_TYPE, ORIENTATION_SLOTS_FIELD};
use crate::viewport_chrome::setting_path::{ViewAreaField, parse_view_area_field};
use crate::viewport_chrome::sidebar_edit_panels::{MEDIAN_GLOBAL_PATH, median_path, weight_path};
use crate::viewport_chrome::slot_lists::SlotRow;
use crate::viewport_chrome::slot_lists::{
    IMAGE_PAINT_PATH, STENCIL_IMAGE_PATH, STENCIL_UV_PATH, texture_masking_layout, texture_masking_paths,
};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::PARTICLE_SELECT_MODE_PATH;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::{InfoRow, MedianFacts, VertexWeightsFacts, WeightRowFacts};
use crate::viewport_chrome::viewport_popup_kind::TEXTURE_PAINT_MASKING;
use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_action_values::grease_pencil::tool::OrientationSlot;
use melyth_action_values::grease_pencil::tool::ToolSettings;
use melyth_action_values::grease_pencil::tool::TransformOrientation;
use melyth_action_values::rigging::element::median::MedianChange;
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_action_values::rigging::studio_light_library::StudioLightKind;
use melyth_engine_session::object_statistics::ObjectStatistics;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::statistics_rows::{ActiveObject, StatisticsCount, statistics_rows};
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

pub const RENDER_PASS_CHOICES: &str = "View3DShading.render_pass";

pub const RENDER_PASS_PATH: &str = "view.shading.render_pass";

pub const AOV_PASS: &str = "AOV";

pub const CRYPTOMATTE_PASSES: [&str; 3] = ["CryptoObject", "CryptoAsset", "CryptoMaterial"];

pub const TIMING_BUDGET_SECONDS: f64 = 1.0 / 24.0;

pub const STUDIO_LIGHT_FIELDS: [(&str, StudioLightKind); 3] = [
    ("studio_light", StudioLightKind::Studio),
    ("matcap", StudioLightKind::Matcap),
    ("lookdev_light", StudioLightKind::World),
];

pub fn active_object_of(kind: Option<ChromeObjectKind>, is_light: bool) -> ActiveObject {
    match kind {
        _ if is_light => ActiveObject::Light,
        None => ActiveObject::None,
        Some(ChromeObjectKind::Mesh) => ActiveObject::Mesh,
        Some(ChromeObjectKind::PointCloud) => ActiveObject::PointCloud,
        Some(ChromeObjectKind::Lattice) => ActiveObject::Lattice,
        Some(ChromeObjectKind::Metaball) => ActiveObject::Metaball,
        Some(ChromeObjectKind::HairCurves) => ActiveObject::HairCurves,
        Some(_) => ActiveObject::Other,
    }
}

pub fn count_text(count: StatisticsCount) -> String {
    match count {
        StatisticsCount::SelectedOfTotal { selected, total } => format!("{selected}/{total}"),
        StatisticsCount::Total { total } => total.to_string(),
    }
}

pub fn sculpt_statistic_rows(objects: &ObjectStatistics) -> Vec<InfoRow> {
    let (vertices, faces) = if objects.objects[0] > 0 {
        (objects.vertices[0], objects.faces[0])
    } else {
        (objects.vertices[1], objects.faces[1])
    };

    vec![
        InfoRow { label: "Vertices".to_owned(), value: vertices.to_string(), alarming: false },
        InfoRow { label: "Faces".to_owned(), value: faces.to_string(), alarming: false },
    ]
}

pub fn statistic_rows_of(engine: &dyn SnapshotReads, snapshot: &ViewportChromeSnapshot) -> Vec<InfoRow> {
    let is_light = engine.active_object_type() == Some(ObjectType::Light);
    let objects = engine.object_statistics();
    let active = active_object_of(snapshot.object_kind, is_light);

    if snapshot.mode == ChromeMode::Sculpt && active == ActiveObject::Mesh {
        return sculpt_statistic_rows(objects);
    }

    statistics_rows(objects, engine.edit_statistics(), active, snapshot.mode == ChromeMode::Object)
        .into_iter()
        .map(|row| InfoRow { label: row.label, value: count_text(row.count), alarming: false })
        .collect()
}

pub fn timing_rows_of(shown: &View) -> Vec<InfoRow> {
    let timings = shown.frame_timings();
    let total =
        timings.evaluation_seconds.unwrap_or(0.0) + timings.synchronization_seconds + timings.submission_seconds;
    let row = |label: &str, seconds: Option<f64>| InfoRow {
        label: label.to_owned(),
        value: seconds.map_or_else(String::new, |seconds| format!("{:.2} ms", seconds * 1000.0)),
        alarming: seconds.unwrap_or(0.0) > TIMING_BUDGET_SECONDS,
    };

    vec![
        row("Evaluation", timings.evaluation_seconds),
        row("Synchronization", Some(timings.synchronization_seconds)),
        row("Total", Some(total)),
    ]
}

pub fn table_layout_of(
    panels: &[PanelDefinition],
    wanted: Option<&[&str]>,
    engine: &dyn SnapshotReads,
    values: &mut HashMap<String, ShownValue>,
    states: &PanelStateContext,
    poll_reads: &[(&'static str, ShownValue)],
) -> RegionLayout {
    let panels_by_id = PanelsById::of(panels);
    let kept: Vec<PanelDefinition> = panels
        .iter()
        .filter(|panel| !is_workspace_panel(&panel.id))
        .filter(|panel| wanted.is_none_or(|wanted| panels_by_id.shows(panel, wanted)))
        .cloned()
        .collect();
    let live: HashMap<String, LiveProperty> =
        property_paths_of(&kept).into_iter().map(|path| (path.clone(), live_property_of(engine, &path))).collect();

    for (path, property) in &live {
        values.insert(path.clone(), property.value.clone());
    }

    let mut shown_values: HashMap<String, ShownValue> =
        live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();

    for (path, shown) in poll_reads {
        values.insert((*path).to_owned(), shown.clone());
        shown_values.insert((*path).to_owned(), shown.clone());
    }

    region_layout_of(&kept, &HashMap::new(), &live, &shown_values, states)
}

pub const OBJECT_OPTIONS_PANEL: &str = "VIEW3D_PT_tools_object_options";

pub const EDIT_OPTIONS_PANEL: &str = "VIEW3D_PT_tools_meshedit_options";

pub fn tool_options_panel_of(mode: ChromeMode) -> Option<&'static str> {
    match mode {
        ChromeMode::Object => Some(OBJECT_OPTIONS_PANEL),
        ChromeMode::Edit => Some(EDIT_OPTIONS_PANEL),
        _ => None,
    }
}

pub fn named_options(names: impl IntoIterator<Item = String>) -> Vec<ChoiceOption> {
    names
        .into_iter()
        .map(|name| ChoiceOption { identifier: name.clone(), label: name, icon: None, tooltip: None, arrives: None })
        .collect()
}

pub fn active_mesh_name(engine: &dyn SnapshotReads) -> Option<String> {
    engine.object_facts(engine.active_part()?)?.mesh_name
}

pub fn insert_texture_masking(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
) {
    for path in texture_masking_paths() {
        let shown = live_property_of(engine, &path).value;

        panels.values.insert(path, shown);
    }

    let stencil_image = live_property_of(engine, &format!("{IMAGE_PAINT_PATH}.stencil_image")).value;
    let images = named_options(engine.images().into_iter().map(|image| image.name.clone()));
    let uv_maps = content.list("uv_layers").map(|listed| listed.rows.clone()).unwrap_or_default();
    let stencil_uv = active_mesh_name(engine)
        .map(|mesh| live_property_of(engine, &format!("meshes[\"{mesh}\"].uv_layer_stencil")).value);
    let as_choice = |shown: ShownValue| match shown {
        ShownValue::Text(text) | ShownValue::Choice(text) => ShownValue::Choice(text),
        _ => ShownValue::Choice(String::new()),
    };

    panels.values.insert(STENCIL_IMAGE_PATH.to_owned(), as_choice(stencil_image));
    panels.values.insert(STENCIL_UV_PATH.to_owned(), as_choice(stencil_uv.unwrap_or(ShownValue::Missing)));
    panels.choices.insert(STENCIL_IMAGE_PATH.to_owned(), images);
    panels.choices.insert(STENCIL_UV_PATH.to_owned(), named_options(uv_maps));

    let layout = texture_masking_layout(panels);

    panels.table_layouts.insert(TEXTURE_PAINT_MASKING.panel_id.to_owned(), layout);
}

pub fn insert_automasking_values(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    for field in AUTOMASKING_FIELDS {
        let path = automasking_path(field);
        let shown = live_property_of(engine, &path).value;

        panels.values.insert(path, shown);
    }
}

pub fn insert_mesh_analysis_values(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    for field in MESH_ANALYSIS_FIELDS {
        let path = mesh_analysis_path(field);
        let shown = live_property_of(engine, &path).value;

        panels.values.insert(path, shown);
    }
}

pub fn slot_choice(slot: &OrientationSlot, settings: &ToolSettings) -> String {
    let Some(orientation) = slot.orientation else { return DEFAULT_ORIENTATION.to_owned() };
    if orientation == TransformOrientation::Custom {
        let name =
            settings.custom_orientations.get(slot.custom_orientation as usize).map(|custom| custom.name.as_str());

        return format!("{CUSTOM_ORIENTATION_PREFIX}{}", name.unwrap_or_default());
    }

    variant_name_or_empty(&orientation)
}

pub fn insert_tool_extras(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    let select_mode = engine.mode_facts().mesh_select_mode;

    for kind in MeshSelectKind::ALL {
        let on = match kind {
            MeshSelectKind::Vertex => select_mode.vertex,
            MeshSelectKind::Edge => select_mode.edge,
            MeshSelectKind::Face => select_mode.face,
        };

        panels.values.insert(kind.shown_path(), ShownValue::Flag(on));
    }

    let particle_mode = live_property_of(engine, PARTICLE_SELECT_MODE_PATH).value;

    panels.values.insert(PARTICLE_SELECT_MODE_PATH.to_owned(), particle_mode);
}

pub fn parse_orientation_slot(choice: &str, settings: &ToolSettings) -> Option<OrientationSlot> {
    if choice == DEFAULT_ORIENTATION {
        return Some(OrientationSlot::default());
    }
    if let Some(name) = choice.strip_prefix(CUSTOM_ORIENTATION_PREFIX) {
        let index = settings.custom_orientations.iter().position(|custom| custom.name == name)?;

        return Some(OrientationSlot {
            orientation: Some(TransformOrientation::Custom),
            custom_orientation: u32::try_from(index).ok()?,
        });
    }

    let orientation = named_variant::<TransformOrientation>(choice)?;

    Some(OrientationSlot { orientation: Some(orientation), custom_orientation: 0 })
}

pub fn changed_orientation_slot(settings: &mut ToolSettings, field: &str, choice: &str) -> Option<bool> {
    let index: usize = field
        .strip_prefix(ORIENTATION_SLOTS_FIELD)?
        .strip_prefix('.')?
        .strip_suffix(ORIENTATION_SLOT_TYPE)?
        .strip_suffix('.')?
        .parse()
        .ok()?;
    let slot = parse_orientation_slot(choice, settings)?;

    match index.checked_sub(1) {
        None => {
            settings.transform_orientation = slot.orientation?;
            settings.custom_orientation = slot.custom_orientation;
        }
        Some(tool_slot) => *settings.tool_orientations.get_mut(tool_slot)? = slot,
    }

    Some(true)
}

pub fn changed_tool_extra(settings: &mut ToolSettings, field: &str, shown: &ShownValue) -> Option<bool> {
    match (field, shown) {
        (field, ShownValue::Choice(choice)) if field.starts_with(ORIENTATION_SLOTS_FIELD) => {
            changed_orientation_slot(settings, field, choice)
        }
        _ => None,
    }
}

pub fn kind_identifier(kind: StudioLightKind) -> String {
    variant_name_or_empty(&kind)
}

const STUDIO_LIGHT_EXTENSIONS: [&str; 2] = ["sl", "exr"];

pub fn studio_light_title(name: &str) -> String {
    let file = std::path::Path::new(name);
    let is_light_file = file
        .extension()
        .is_some_and(|extension| STUDIO_LIGHT_EXTENSIONS.contains(&extension.to_string_lossy().as_ref()));

    match (is_light_file, file.file_stem()) {
        (true, Some(stem)) => stem.to_string_lossy().into_owned(),
        _ => name.to_owned(),
    }
}

pub fn studio_light_picture(kind: &str, name: &str, flipped: bool) -> u64 {
    let mut hasher = DefaultHasher::new();

    ("studio_light", kind, name, flipped).hash(&mut hasher);

    hasher.finish()
}

pub fn insert_render_passes(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    let Some(scene) = engine.scene_facts() else { return };

    let real_time = scene.render_engine == RenderEngine::RealTime;
    let aovs = engine.valid_aov_names();
    let mut options = Vec::new();

    for choice in enum_choices_of(RENDER_PASS_CHOICES) {
        match choice.identifier {
            AOV_PASS => options.extend(aovs.iter().map(|name| ChoiceOption {
                identifier: name.clone(),
                label: name.clone(),
                icon: None,
                tooltip: None,
                arrives: None,
            })),
            identifier if CRYPTOMATTE_PASSES.contains(&identifier) && !real_time => {}
            _ => options.push(choice.option()),
        }
    }

    panels.choices.insert(RENDER_PASS_PATH.to_owned(), options);
}

pub fn insert_studio_lights(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    matcap_flipped: bool,
    previewed_field: Option<&str>,
) {
    for (field, kind) in STUDIO_LIGHT_FIELDS {
        let path = format!("view.shading.{field}");
        let listing = engine.studio_lights(kind);
        let options: Vec<ChoiceOption> = listing
            .iter()
            .map(|entry| ChoiceOption {
                identifier: entry.name.clone(),
                label: studio_light_title(&entry.name),
                icon: None,
                tooltip: None,
                arrives: None,
            })
            .collect();
        let flipped = kind == StudioLightKind::Matcap && matcap_flipped;

        if previewed_field == Some(field) {
            let pictures = listing
                .iter()
                .map(|entry| studio_light_picture(&kind_identifier(kind), &entry.name, flipped))
                .collect();

            panels.option_pictures.insert(path.clone(), pictures);
        }

        panels.choices.insert(path, options);
    }
}

pub struct StudioLightPicture {
    pub picture: u64,
    pub kind: String,
    pub name: String,
    pub flipped: bool,
}

pub fn viewport_chrome_pictures(snapshot: &ViewportChromeSnapshot) -> Vec<StudioLightPicture> {
    let flipped = snapshot.panels.flag("view.shading.matcap_flipped");

    STUDIO_LIGHT_FIELDS
        .into_iter()
        .flat_map(|(field, kind)| {
            let path = format!("view.shading.{field}");
            let kind_name = kind_identifier(kind);
            let flips = flipped && kind == StudioLightKind::Matcap;
            let pictures = snapshot.panels.option_pictures.get(&path).cloned().unwrap_or_default();
            let options = snapshot.panels.choices.get(&path).cloned().unwrap_or_default();

            options
                .into_iter()
                .zip(pictures)
                .map(move |(option, picture)| StudioLightPicture {
                    picture,
                    kind: kind_name.clone(),
                    name: option.identifier,
                    flipped: flips,
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

pub fn insert_median(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads, global: bool) {
    panels
        .values
        .insert(MEDIAN_GLOBAL_PATH.to_owned(), ShownValue::Choice(if global { "global" } else { "local" }.to_owned()));

    let Some(median) = engine.element_median(global) else { return };

    panels.median = Some(MedianFacts { vertices: median.vertices, edges: median.edges });
    panels.values.insert(median_path("location"), ShownValue::Reals(median.location.map(f64::from).to_vec()));

    for (field, real) in [
        ("vertex_bevel_weight", median.vertex_bevel_weight),
        ("vertex_crease", median.vertex_crease),
        ("edge_bevel_weight", median.edge_bevel_weight),
        ("edge_crease", median.edge_crease),
    ] {
        panels.values.insert(median_path(field), ShownValue::Real(f64::from(real)));
    }
}

pub fn insert_vertex_weights(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    let Some(weights) = engine.vertex_weights() else { return };

    let rows: Vec<WeightRowFacts> = weights
        .weights
        .iter()
        .map(|row| {
            panels.values.insert(weight_path(row.group), ShownValue::Real(f64::from(row.weight)));

            WeightRowFacts { group: row.group, name: row.name.clone(), active: row.active, locked: row.locked }
        })
        .collect();

    panels.vertex_weights = Some(VertexWeightsFacts { rows, copy_disabled: weights.copy_disabled });
}

pub fn three_of(reals: &[f64]) -> [f32; 3] {
    [0, 1, 2].map(|place| reals.get(place).copied().unwrap_or_default() as f32)
}

pub fn median_change_of(field: &str, shown: &ShownValue) -> Option<MedianChange> {
    let real = match shown {
        ShownValue::Real(real) => Some(*real as f32),
        _ => None,
    };

    match (field, shown) {
        ("location", ShownValue::Reals(reals)) => {
            Some(MedianChange { location: Some(three_of(reals)), ..MedianChange::default() })
        }
        ("vertex_bevel_weight", _) => {
            Some(MedianChange { vertex_bevel_weight: Some(real?), ..MedianChange::default() })
        }
        ("vertex_crease", _) => Some(MedianChange { vertex_crease: Some(real?), ..MedianChange::default() }),
        ("edge_bevel_weight", _) => Some(MedianChange { edge_bevel_weight: Some(real?), ..MedianChange::default() }),
        ("edge_crease", _) => Some(MedianChange { edge_crease: Some(real?), ..MedianChange::default() }),
        _ => None,
    }
}

pub fn changed_reflected<Settings: FieldReflect + Clone>(
    settings: &Settings,
    field: &str,
    shown_value: &ShownValue,
) -> Option<Settings> {
    let mut changed = settings.clone();

    matches!(shown_value, ShownValue::Flag(_) | ShownValue::Real(_) | ShownValue::Whole(_))
        .then(|| changed.set_field(field, shown_value))?
        .then_some(changed)
}

pub const LOCK_CAMERA_FIELD: &str = "lock_camera";

pub const LOCAL_CAMERA_ON_FIELD: &str = "use_local_camera";

pub const LOCAL_CAMERA_FIELD: &str = "camera";

pub fn apply_area_setting(
    shown: &mut View,
    field: &str,
    shown_value: &ShownValue,
    camera_target: Option<u64>,
) -> Option<bool> {
    if let ViewAreaField::QuadView(quad_field) = parse_view_area_field(field) {
        let Some(quad) = changed_reflected(&shown.quad_view, quad_field, shown_value) else { return Some(false) };

        shown.set_quad_view(quad);

        return Some(true);
    }
    if field == LOCK_CAMERA_FIELD {
        let current = shown.lock_settings_shown();
        let Some(lock) = changed_reflected(&current, "cameraToView", shown_value) else { return Some(false) };

        if lock != current {
            shown.set_lock_settings(lock);
        }

        return Some(true);
    }

    let mut camera = shown.local_camera_settings;

    match (field, shown_value) {
        (LOCAL_CAMERA_ON_FIELD, ShownValue::Flag(flag)) => camera.is_on = *flag,
        (LOCAL_CAMERA_FIELD, ShownValue::Choice(_)) => camera.camera_id = camera_target,
        (LOCAL_CAMERA_ON_FIELD | LOCAL_CAMERA_FIELD, _) => return Some(false),
        _ => return None,
    }

    shown.set_local_camera_settings(camera);

    Some(true)
}

pub fn slot_rows_of(content: &PropertiesContent, engine: &dyn SnapshotReads, list: &str) -> Vec<SlotRow> {
    let Some(listed) = content.list(list) else { return Vec::new() };

    listed
        .rows
        .iter()
        .enumerate()
        .map(|(index, label)| {
            let row = ListRowOperator { list: list.to_owned(), index };
            let operation = match list_row_request(content, engine, &row) {
                Some(ListRowRequest::Action(_)) => Some(PressedOperation::ListRow(row)),
                _ => None,
            };

            SlotRow { label: label.clone(), operation, active: listed.active == Some(index) }
        })
        .collect()
}

#[cfg(test)]
mod sculpt_statistics_tests {
    use super::*;

    #[test]
    fn sculpt_statistic_rows_show_vertices_and_faces_only() {
        let objects = ObjectStatistics {
            objects: [1, 3],
            vertices: [8, 8],
            edges: [12, 12],
            faces: [6, 6],
            triangles: [12, 12],
            ..ObjectStatistics::default()
        };

        let rows = sculpt_statistic_rows(&objects);

        assert_eq!(
            rows,
            vec![
                InfoRow { label: "Vertices".to_owned(), value: "8".to_owned(), alarming: false },
                InfoRow { label: "Faces".to_owned(), value: "6".to_owned(), alarming: false },
            ]
        );
    }
}
