use crate::region::live_property_reading::live_property_of;
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::melyth_viewport_panels_glue::slot_choice;
use crate::viewport_chrome::panel_surface::LIST_EXCLUSIVE_CHOICE;
use crate::viewport_chrome::setting_path::{
    CUSTOM_ORIENTATION_FIELD, CUSTOM_ORIENTATION_NAME, CUSTOM_ORIENTATION_PREFIX, DEGREES_SUFFIX,
    OPERATION_SETTING_PREFIX, ROTATION_INCREMENT_FIELD, ROTATION_PRECISION_FIELD, TOOL_SETTING_PREFIX,
    VIEW_SETTING_PREFIX, orientation_slot_path,
};
use crate::viewport_chrome::setting_path::{
    LIST_MEMBER_SEPARATOR, OBJECT_SELECT_FLAG_PREFIX, OBJECT_VIEWPORT_FLAG_PREFIX,
};
use crate::viewport_chrome::setting_path::{ReflectedField, parse_reflected_field};
use crate::viewport_chrome::sidebar_panels::{LOCK_OBJECT_PATH, NO_LOCK_OBJECT};
use crate::viewport_chrome::sidebar_transform_panel::{TRANSFORM_ELEMENT_FIELDS, TRANSFORM_SINGLE_FIELDS};
use crate::viewport_chrome::viewport_panels_snapshot::{
    LastOperationFacts, MotionPathFacts, PanelLabelAnchor, ViewLabel, ViewportActiveObject, ViewportPanelsSnapshot,
    object_path,
};
use crate::viewport_chrome::viewport_poll_reads::PAINT_MASK_VERTEX_FIELD;
use crate::viewport_chrome::viewport_shading::ViewportShading;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::tool::OrientationSlot;
use melyth_action_values::grease_pencil::tool::ToolSettings;
use melyth_action_values::grease_pencil::tool::TransformOrientation;
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::actions_physics::particle_edit_action::ParticleEditAction;
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::render_gpu_core_shading_pipelines::ShadingKind;
use melyth_actions::render_gpu_core_shading_pipelines::SolidLighting;
use melyth_engine_session::measurement_labels::MeshMeasurementLabel;
use melyth_engine_session::object_type_filter::ViewObjectType;
use melyth_engine_session::shown_motion_path::ShownMotionPath;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::view_overlays::ViewOverlays;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use std::collections::HashMap;

pub const ACTION_FIELD: &str = "action";

pub const LIST_TEXT_SEPARATOR: &str = ",";

pub const SCENE_COLLECTION_NAME: &str = "Scene Collection";

pub fn object_key(part: PartId) -> DataBlockKey {
    DataBlockKey { kind: DataBlockKind::Object, id: part.0 }
}

pub fn object_line_of(engine: &dyn SnapshotReads) -> String {
    let frame = engine.scene_timing().map_or(1, |timing| timing.frame_current);
    let active = engine.active_part();
    let place = active
        .and_then(|part| engine.collections().into_iter().find(|collection| collection.objects.contains(&part)))
        .map_or(SCENE_COLLECTION_NAME, |collection| collection.name.as_str());

    match active.and_then(|part| engine.data_block_name(object_key(part))) {
        Some(name) => format!("({frame}) {place} | {name}"),
        None => format!("({frame}) {place}"),
    }
}

pub fn view_title_of(view: &View) -> String {
    let direction =
        if view.is_through_camera() { "Camera" } else { view.camera.axis_view.map_or("User", |axis| axis.name()) };
    let projection = if view.camera.orthographic { "Orthographic" } else { "Perspective" };

    match view.is_local() {
        true => format!("{direction} {projection} (Local)"),
        false => format!("{direction} {projection}"),
    }
}

pub fn chrome_shading_of(kind: ShadingKind) -> ViewportShading {
    match kind {
        ShadingKind::Wireframe => ViewportShading::Wireframe,
        ShadingKind::Solid => ViewportShading::Solid,
        ShadingKind::Material => ViewportShading::Material,
        ShadingKind::Rendered => ViewportShading::Rendered,
    }
}

pub fn solid_lighting_identifier(light: SolidLighting) -> &'static str {
    match light {
        SolidLighting::Studio => "STUDIO",
        SolidLighting::Matcap => "MATCAP",
        SolidLighting::Flat => "FLAT",
    }
}

pub fn shading_kind_of(shading: ViewportShading) -> ShadingKind {
    match shading {
        ViewportShading::Wireframe => ShadingKind::Wireframe,
        ViewportShading::Solid => ShadingKind::Solid,
        ViewportShading::Material => ShadingKind::Material,
        ViewportShading::Rendered => ShadingKind::Rendered,
    }
}

pub fn mode_toggle_action(mode: ChromeMode) -> Option<Action> {
    let object = |action| Some(Action::Object(action));

    match mode {
        ChromeMode::Object => None,
        ChromeMode::Edit => object(ObjectAction::ToggleEditMode),
        ChromeMode::Sculpt => object(ObjectAction::ToggleSculptMode),
        ChromeMode::VertexPaint => object(ObjectAction::ToggleVertexPaintMode),
        ChromeMode::WeightPaint => object(ObjectAction::ToggleWeightPaintMode),
        ChromeMode::TexturePaint => object(ObjectAction::ToggleTexturePaintMode),
        ChromeMode::Pose => object(ObjectAction::TogglePoseMode),
        ChromeMode::SculptCurves => Some(Action::CurvesSculpt(CurvesSculptAction::SculptmodeToggle)),
        ChromeMode::ParticleEdit => Some(Action::ParticleEdit(ParticleEditAction::ParticleEditToggle)),
        ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => {
            object(ObjectAction::ToggleGreasePencilMode { mode: mode.grease_pencil_object_mode()?, back: None })
        }
    }
}

pub const LABEL_OFFSET_PIXELS: f32 = 10.0;

pub fn insert_struct_values(values: &mut HashMap<String, ShownValue>, prefix: &str, settings: &dyn FieldReflect) {
    settings.visit_fields("", &mut |path, shown| {
        if !path.contains('.') && shown != ShownValue::Missing {
            values.insert(format!("{prefix}{path}"), shown);
        }
    });
}

pub fn changed_struct<Settings: FieldReflect + Clone>(
    settings: &Settings,
    field: &str,
    shown: &ShownValue,
) -> Option<Settings> {
    let mut changed = settings.clone();
    let (name, member) = match field.split_once(LIST_MEMBER_SEPARATOR) {
        Some((name, member)) => (name, Some(member)),
        None => (field, None),
    };
    let shown = match member {
        Some(member) => changed_list(changed.field(name), member, shown)?,
        None => shown.clone(),
    };

    changed.set_field(name, &shown).then_some(changed)
}

pub fn changed_list(current: Option<ShownValue>, member: &str, shown: &ShownValue) -> Option<ShownValue> {
    let mut members: Vec<String> = match current {
        Some(ShownValue::Text(joined)) if !joined.is_empty() => {
            joined.split(LIST_TEXT_SEPARATOR).map(str::to_owned).collect()
        }
        Some(ShownValue::Choice(single)) => vec![single],
        _ => Vec::new(),
    };

    match shown {
        ShownValue::Choice(choice) if choice == LIST_EXCLUSIVE_CHOICE => members = vec![member.to_owned()],
        ShownValue::Flag(true) if !members.iter().any(|listed| listed == member) => members.push(member.to_owned()),
        ShownValue::Flag(false) => members.retain(|listed| listed != member),
        ShownValue::Flag(true) => {}
        _ => return None,
    }

    Some(ShownValue::Text(members.join(LIST_TEXT_SEPARATOR)))
}

pub fn degrees_of(shown: ShownValue) -> ShownValue {
    match shown {
        ShownValue::Real(radians) => ShownValue::Real(radians.to_degrees()),
        ShownValue::Reals(radians) => ShownValue::Reals(radians.into_iter().map(f64::to_degrees).collect()),
        other => other,
    }
}

pub fn radians_of(shown: &ShownValue) -> ShownValue {
    match shown {
        ShownValue::Real(degrees) => ShownValue::Real(degrees.to_radians()),
        ShownValue::Reals(degrees) => ShownValue::Reals(degrees.iter().map(|degrees| degrees.to_radians()).collect()),
        other => other.clone(),
    }
}

pub fn insert_engine_value(values: &mut HashMap<String, ShownValue>, engine: &dyn SnapshotReads, path: String) {
    let ReflectedField { name: engine_path, in_degrees } = parse_reflected_field(&path);
    let shown = live_property_of(engine, engine_path).value;

    values.insert(path, if in_degrees { degrees_of(shown) } else { shown });
}

pub fn insert_track_overlay_values(values: &mut HashMap<String, ShownValue>, overlays: &ViewOverlays) {
    for field in TRACK_OVERLAY_FIELDS {
        if let Some(shown) = overlays.field(field) {
            values.insert(format!("{VIEW_SETTING_PREFIX}{field}"), shown);
        }
    }
}

pub fn insert_view_values(values: &mut HashMap<String, ShownValue>, shown: &View, lock_name: Option<String>) {
    let (_, lock_cursor, lock_rotation) = shown.lock_settings();

    insert_struct_values(values, "view.overlays.", &shown.scene_options.overlays);
    insert_track_overlay_values(values, &shown.scene_options.overlays);
    insert_struct_values(values, "view.shading.", &shown.chosen_shading);
    insert_struct_values(values, "view.", &shown.gizmo_settings());
    values.insert(
        format!("view.shading.studiolight_rotate_z{DEGREES_SUFFIX}"),
        ShownValue::Real(f64::from(shown.chosen_shading.studiolight_rotate_z).to_degrees()),
    );
    values.insert("view.lens".to_owned(), ShownValue::Real(f64::from(shown.camera.lens_mm)));
    values.insert("view.clip_start".to_owned(), ShownValue::Real(f64::from(shown.camera.clip_start)));
    values.insert("view.clip_end".to_owned(), ShownValue::Real(f64::from(shown.camera.clip_end)));
    values.insert(
        LOCK_OBJECT_PATH.to_owned(),
        ShownValue::Choice(lock_name.unwrap_or_else(|| NO_LOCK_OBJECT.to_owned())),
    );
    values.insert("view.lock_cursor".to_owned(), ShownValue::Flag(lock_cursor));
    values.insert("view.lock_rotation".to_owned(), ShownValue::Flag(lock_rotation));
}

pub fn last_operation_facts(
    engine: &dyn SnapshotReads,
    values: &mut HashMap<String, ShownValue>,
) -> Option<LastOperationFacts> {
    let last = engine.shown_operation().filter(|last| last.adjustable && last.is_current)?;
    let ShownValue::Choice(kind) = last.action.field(ACTION_FIELD)? else { return None };

    insert_struct_values(values, OPERATION_SETTING_PREFIX, last.action);

    Some(LastOperationFacts { label: last.label.to_owned(), kind, open: true })
}

pub fn labels_of(
    labels: &[MeshMeasurementLabel],
    pixels_per_point: f32,
    offset_pixels: f32,
    anchor: PanelLabelAnchor,
) -> Vec<ViewLabel> {
    labels
        .iter()
        .map(|label| {
            let [red, green, blue] = label.color;

            ViewLabel {
                text: label.text.clone(),
                x_points: (label.x as f32 + offset_pixels) / pixels_per_point,
                y_points: label.y as f32 / pixels_per_point,
                colour: Rgba::new(red as f32, green as f32, blue as f32, 1.0),
                anchor: if label.centred { PanelLabelAnchor::Centre } else { anchor },
                outlined: label.outlined,
            }
        })
        .collect()
}

pub fn motion_paths_of(
    paths: &[(ShownMotionPath, Vec<Option<[f32; 2]>>)],
    pixels_per_point: f32,
) -> Vec<MotionPathFacts> {
    paths
        .iter()
        .map(|(path, pixels)| MotionPathFacts {
            start_frame: i64::from(path.start),
            points: pixels
                .iter()
                .map(|pixel| pixel.map(|[x, y]| (x / pixels_per_point, y / pixels_per_point)))
                .collect(),
            key_frames: path.key_frames.iter().copied().map(i64::from).collect(),
            current_frame: i64::from(path.current_frame),
            frame_step: i64::from(path.settings.frame_step),
            shows_frame_numbers: path.settings.show_frame_numbers,
            shows_keyframe_highlight: path.settings.show_keyframe_highlight,
            shows_keyframe_numbers: path.settings.show_keyframe_numbers,
            colour: path.colour.map(|[red, green, blue]| Rgba::new(red, green, blue, 1.0)),
            line_thickness_points: path.line_thickness as f32,
            draws_lines: path.lines,
        })
        .collect()
}

pub fn insert_active_object(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    let Some(active) = engine.active_part() else { return };
    let Some(name) = engine.data_block_name(object_key(active)) else { return };

    let locked = engine.object_row_facts(active).is_some_and(|row| row.is_locked);
    let facts = ViewportActiveObject { name, locked };

    for attribute in [
        "data.use_mirror_x",
        "data.use_mirror_y",
        "data.use_mirror_z",
        "data.use_mirror_topology",
        PAINT_MASK_VERTEX_FIELD,
    ] {
        insert_engine_value(&mut panels.values, engine, object_path(&facts.name, attribute));
    }

    for (field, count) in TRANSFORM_ELEMENT_FIELDS {
        let path = object_path(&facts.name, field);

        for element in 0..count {
            insert_engine_value(&mut panels.values, engine, format!("{path}[{element}]"));
        }
    }

    for field in TRANSFORM_SINGLE_FIELDS {
        insert_engine_value(&mut panels.values, engine, object_path(&facts.name, field));
    }

    panels.active_object = Some(facts);
}

pub const GIZMO_FIELD_PREFIX: &str = "show_gizmo";

pub const TRACK_OVERLAY_FIELDS: [&str; 5] =
    ["show_reconstruction", "show_camera_path", "show_bundle_names", "tracks_display_type", "tracks_display_size"];

pub enum ViewStructField<'field> {
    Overlay(&'field str),
    Shading { field: &'field str, in_degrees: bool },
    Gizmo(&'field str),
    ObjectType(ObjectTypeFlag),
    Unknown,
}

pub fn parse_view_struct_field(field: &str) -> ViewStructField<'_> {
    if let Some(overlay) = field.strip_prefix("overlays.") {
        return ViewStructField::Overlay(overlay);
    }
    if let Some(shading) = field.strip_prefix("shading.") {
        let ReflectedField { name: field, in_degrees } = parse_reflected_field(shading);

        return ViewStructField::Shading { field, in_degrees };
    }
    if TRACK_OVERLAY_FIELDS.contains(&field) {
        return ViewStructField::Overlay(field);
    }
    if field.starts_with(GIZMO_FIELD_PREFIX) {
        return ViewStructField::Gizmo(field);
    }

    match parse_object_type_flag(field) {
        Some(flag) => ViewStructField::ObjectType(flag),
        None => ViewStructField::Unknown,
    }
}

pub fn apply_view_struct_setting(shown: &mut View, field: &str, shown_value: &ShownValue) -> bool {
    match parse_view_struct_field(field) {
        ViewStructField::Overlay(overlay) => apply_overlay_setting(shown, overlay, shown_value),
        ViewStructField::Shading { field, in_degrees } => apply_shading_setting(shown, field, in_degrees, shown_value),
        ViewStructField::Gizmo(field) => apply_gizmo_setting(shown, field, shown_value),
        ViewStructField::ObjectType(flag) => apply_object_type_setting(shown, flag, shown_value),
        ViewStructField::Unknown => false,
    }
}

fn apply_overlay_setting(shown: &mut View, overlay: &str, shown_value: &ShownValue) -> bool {
    {
        let Some(overlays) =
            changed_struct(&shown.scene_options.overlays, overlay, shown_value).and_then(ViewOverlays::validated)
        else {
            return false;
        };

        shown.set_overlays(overlays);

        true
    }
}

fn apply_shading_setting(shown: &mut View, shading_field: &str, in_degrees: bool, shown_value: &ShownValue) -> bool {
    {
        let shading_value = if in_degrees { radians_of(shown_value) } else { shown_value.clone() };
        let Some(shading) = changed_struct(&shown.chosen_shading, shading_field, &shading_value)
            .and_then(|shading| shading.validated())
        else {
            return false;
        };

        shown.set_shading(shading);

        true
    }
}

fn apply_gizmo_setting(shown: &mut View, field: &str, shown_value: &ShownValue) -> bool {
    {
        let Some(gizmos) = changed_struct(&shown.gizmo_settings(), field, shown_value) else {
            return false;
        };

        shown.set_gizmos(gizmos);

        true
    }
}

fn apply_object_type_setting(shown: &mut View, flag: ObjectTypeFlag, shown_value: &ShownValue) -> bool {
    let mut filter = shown.object_types();
    let ObjectTypeFlag { viewport, index } = flag;

    if let ShownValue::Flag(wanted) = shown_value {
        let held = if viewport { filter.is_shown_at(index) } else { filter.is_selectable_at(index) };

        if held != *wanted {
            if viewport {
                filter.toggle_shown(index);
            } else {
                filter.toggle_selectable(index);
            }
        }

        shown.set_object_types(filter);

        return true;
    }

    false
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectTypeFlag {
    pub viewport: bool,
    pub index: usize,
}

pub fn parse_object_type_flag(field: &str) -> Option<ObjectTypeFlag> {
    let (viewport, name) = field
        .strip_prefix(OBJECT_VIEWPORT_FLAG_PREFIX)
        .map(|name| (true, name))
        .or_else(|| field.strip_prefix(OBJECT_SELECT_FLAG_PREFIX).map(|name| (false, name)))?;
    let index = ViewObjectType::ALL.iter().position(|kind| kind.reference_name() == name)?;

    Some(ObjectTypeFlag { viewport, index })
}

pub fn insert_tool_values(values: &mut HashMap<String, ShownValue>, settings: &ToolSettings) {
    insert_struct_values(values, TOOL_SETTING_PREFIX, settings);

    if settings.transform_orientation == TransformOrientation::Custom
        && let Some(custom) = settings.custom_orientations.get(settings.custom_orientation as usize)
    {
        values.insert(
            format!("{TOOL_SETTING_PREFIX}transform_orientation"),
            ShownValue::Choice(format!("{CUSTOM_ORIENTATION_PREFIX}{}", custom.name)),
        );
        values.insert(
            format!("{TOOL_SETTING_PREFIX}{CUSTOM_ORIENTATION_FIELD}.{CUSTOM_ORIENTATION_NAME}"),
            ShownValue::Text(custom.name.clone()),
        );
    }

    for (field, degrees) in [
        (ROTATION_INCREMENT_FIELD, settings.snap_rotation_increment_degrees),
        (ROTATION_PRECISION_FIELD, settings.snap_rotation_increment_precision_degrees),
    ] {
        values.insert(format!("{TOOL_SETTING_PREFIX}{field}"), ShownValue::Real(f64::from(degrees.to_radians())));
    }

    let scene_slot = OrientationSlot {
        orientation: Some(settings.transform_orientation),
        custom_orientation: settings.custom_orientation,
    };

    for (index, slot) in std::iter::once(&scene_slot).chain(settings.tool_orientations.iter()).enumerate() {
        values.insert(orientation_slot_path(index), ShownValue::Choice(slot_choice(slot, settings)));
    }
}
