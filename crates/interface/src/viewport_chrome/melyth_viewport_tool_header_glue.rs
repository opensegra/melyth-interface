use crate::view_state::active_tool_state::{ActiveToolState, ChosenToolNames};
use crate::viewport_chrome::bevel_profile::ProfileCurveFacts;
use crate::viewport_chrome::blender_tool_tables::ToolModeFacts;
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::setting_path::DEGREES_SUFFIX;
use crate::viewport_chrome::tool_header_kinds::{ChosenSculptTool, ChosenTools, tool_header_orientation_gizmo};
use crate::viewport_chrome::tool_header_layout::tool_header_path;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_action_values::grease_pencil::tool::ToolSettings;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::gizmo_tool::GizmoTool;
use std::collections::BTreeMap;

pub const SELECT_MODE_KEY: &str = "select_mode";

pub const DEFAULT_SELECT_MODE: &str = "set";

pub const PLACEMENT_KEY: &str = "placement";

pub const DRAG_KEY: &str = "drag";

pub const ACTIVE_DRAG: &str = "active";

pub const SCENE_PREFIX: &str = "scene.";

pub const CURVE_PAINT_KEY: &str = "curve_paint";

pub const PLACEMENT_SCENE_FIELDS: [&str; 5] =
    ["placement_depth", "placement_orientation", "placement_snap_target", "placement_axis", "placement_auto_axis"];

pub const PRESSURE_ICON: &str = "STYLUS_PRESSURE";

pub const SCULPT_BRUSH_KIND: &str = "sculpt.brush";

pub const WEIGHT_VALUE_KIND: &str = "paint.weight_value";

pub const DIRECTION_IDENTIFIER: &str = "direction";

pub const MULTIRES_TYPE: &str = "MULTIRES";

pub const DIRECTION_ICONS: [(&str, &str); 2] = [("ADD", "ADD"), ("SUBTRACT", "REMOVE")];

pub fn is_header_shown(shown: &ShownValue) -> bool {
    !matches!(shown, ShownValue::Text(_) | ShownValue::Missing)
}

pub fn listed_choices(titles: &[String]) -> Vec<ChoiceOption> {
    titles
        .iter()
        .map(|title| ChoiceOption {
            identifier: title.clone(),
            label: title.clone(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn insert_scene_values(panels: &mut ViewportPanelsSnapshot, settings: &ToolSettings) {
    for field in PLACEMENT_SCENE_FIELDS {
        if let Some(shown) = settings.field(field).filter(is_header_shown) {
            panels.values.insert(tool_header_path(&format!("{SCENE_PREFIX}{field}")), shown);
        }
    }

    settings.curve_paint.visit_fields("", &mut |field, shown| {
        if field.contains('.') || !is_header_shown(&shown) {
            return;
        }

        let key = format!("{SCENE_PREFIX}{CURVE_PAINT_KEY}.{field}");

        if field == "corner_angle_radians"
            && let ShownValue::Real(radians) = shown
        {
            panels
                .values
                .insert(tool_header_path(&format!("{key}{DEGREES_SUFFIX}")), ShownValue::Real(radians.to_degrees()));
        }

        panels.values.insert(tool_header_path(&key), shown);
    });
}

pub fn paint_settings_path(mode: ChromeMode) -> Option<&'static str> {
    match mode {
        ChromeMode::Sculpt => Some("scene.tool_settings.sculpt"),
        ChromeMode::VertexPaint => Some("scene.tool_settings.vertex_paint"),
        ChromeMode::WeightPaint => Some("scene.tool_settings.weight_paint"),
        ChromeMode::TexturePaint => Some("scene.tool_settings.image_paint"),
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => None,
    }
}

pub fn live_identifiers(mode: ChromeMode, kinds: &[String]) -> Vec<(&'static str, &'static str, bool)> {
    let has = |kind: &str| kinds.iter().any(|listed| listed == kind);
    let mut identifiers = Vec::new();

    match mode {
        ChromeMode::Sculpt if !has(SCULPT_BRUSH_KIND) => return identifiers,
        ChromeMode::WeightPaint if has(WEIGHT_VALUE_KIND) => identifiers.push(("weight", "Weight", false)),
        ChromeMode::VertexPaint | ChromeMode::TexturePaint => {
            identifiers.extend([("color", "", false), ("secondary_color", "", false), ("blend", "", false)]);
        }
        _ => {}
    }

    identifiers.extend([
        ("size", "Size", false),
        ("use_pressure_size", "", true),
        ("strength", "Strength", false),
        ("use_pressure_strength", "", true),
    ]);
    if mode == ChromeMode::Sculpt {
        identifiers.push((DIRECTION_IDENTIFIER, "", false));
    }

    identifiers
}

pub fn expanded_direction(control: PropertyControl) -> PropertyControl {
    let PropertyControl::Choice { options, .. } = control else { return control };

    let options = options
        .into_iter()
        .map(|option| {
            let icon = DIRECTION_ICONS
                .iter()
                .find(|(identifier, _)| *identifier == option.identifier)
                .map(|(_, icon)| (*icon).to_owned());

            ChoiceOption { icon: option.icon.or(icon), ..option }
        })
        .collect();

    PropertyControl::Choice { options, expanded: true }
}

pub fn brush_paint_mode(mode: ChromeMode) -> Option<PaintMode> {
    match mode {
        ChromeMode::Sculpt => Some(PaintMode::Sculpt),
        ChromeMode::VertexPaint => Some(PaintMode::VertexPaint),
        ChromeMode::WeightPaint => Some(PaintMode::WeightPaint),
        ChromeMode::TexturePaint => Some(PaintMode::TexturePaint),
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => None,
    }
}

pub fn tool_mode_facts_of(engine: &EngineSnapshot) -> ToolModeFacts {
    let project = engine.project();
    let part = project.active_part().and_then(|part| project.part(part));
    let sculpt = part.and_then(|part| part.mesh).and_then(|mesh| project.mesh(mesh)).map(|mesh| &mesh.sculpt);

    ToolModeFacts {
        dynamic_topology: sculpt.is_some_and(|sculpt| sculpt.use_dynamic_topology),
        multires: part.is_some_and(|part| {
            part.modifiers.iter().any(|modifier| modifier.settings.type_identifier() == MULTIRES_TYPE)
        }),
        face_mask: sculpt.is_some_and(|sculpt| sculpt.use_paint_mask),
        vertex_mask: sculpt.is_some_and(|sculpt| sculpt.use_paint_mask_vertex),
        posing: !project.posing().is_empty(),
    }
}

pub fn orientation_slot_of(mode: ChromeMode, tools: &ChosenTools<'_>) -> Option<usize> {
    tool_header_orientation_gizmo(mode, tools)
        .and_then(named_variant::<GizmoTool>)
        .and_then(GizmoTool::orientation_slot)
}

pub fn chosen_sculpt_tool_of(chosen: &ChosenToolNames) -> Option<ChosenSculptTool<'_>> {
    match chosen.sculpt_tool.as_deref()? {
        "brush" => Some(ChosenSculptTool::Brush),
        "gesture" => Some(ChosenSculptTool::Gesture {
            target_title: &chosen.sculpt_gesture_target,
            line: chosen.sculpt_gesture_line,
        }),
        "mesh_filter" => Some(ChosenSculptTool::MeshFilter),
        "cloth_filter" => Some(ChosenSculptTool::ClothFilter),
        "color_filter" => Some(ChosenSculptTool::ColourFilter),
        "edit_face_set" => Some(ChosenSculptTool::EditFaceSet),
        "mask_by_color" => Some(ChosenSculptTool::MaskByColour),
        "transform" => Some(ChosenSculptTool::Transform),
        _ => None,
    }
}

pub fn named_text(found: &Option<String>) -> Option<&str> {
    found.as_deref().filter(|found| !found.is_empty())
}

pub fn chosen_tools_of(chosen: &ChosenToolNames) -> ChosenTools<'_> {
    let text = named_text;

    ChosenTools {
        placement_primitive: text(&chosen.placement_primitive),
        cursor_chosen: chosen.cursor_chosen,
        measure_chosen: chosen.measure_chosen,
        sculpt_tool: chosen_sculpt_tool_of(chosen),
        paint_tool_title: text(&chosen.paint_tool_title),
        shown_edit_curve_tool_title: text(&chosen.shown_edit_curve_tool_title),
        shown_edit_mesh_tool_title: text(&chosen.shown_edit_mesh_tool_title),
        gizmo_identifier: text(&chosen.gizmo_identifier),
        select_tool_title: &chosen.select_tool_title,
        tool_falls_back: chosen.tool_falls_back,
    }
}

pub fn kept_kind(current: Option<&ShownValue>, changed: ShownValue) -> ShownValue {
    match (current, changed) {
        (Some(ShownValue::Whole(_)), ShownValue::Real(real)) => ShownValue::Whole(real.round() as i64),
        (_, changed) => changed,
    }
}

pub fn shown_tool_values(state: &ActiveToolState) -> BTreeMap<String, ShownValue> {
    let mut shown = state.values.clone();
    let select_mode = state
        .select_modes
        .get(&state.select_tool)
        .cloned()
        .unwrap_or_else(|| ShownValue::Choice(DEFAULT_SELECT_MODE.to_owned()));
    let placement =
        state.placement_slot.as_ref().map(|slot| state.placement_by_tool.get(slot).unwrap_or(&state.placement_default));

    shown.insert(SELECT_MODE_KEY.to_owned(), select_mode);

    if let Some(placement) = placement {
        for (field, held) in placement {
            shown.insert(format!("{PLACEMENT_KEY}.{field}"), held.clone());
        }
    }

    shown
}

pub fn stored_change(state: &mut ActiveToolState, key: &str, changed: ShownValue) -> bool {
    if key == SELECT_MODE_KEY {
        return state.change_select_mode(changed);
    }

    match key.strip_prefix(PLACEMENT_KEY).and_then(|rest| rest.strip_prefix('.')) {
        Some(field) if state.placement_slot.is_some() => state.change_placement(field, changed),
        _ => state.change(key, changed),
    }
}

pub fn bevel_profile_of(settings: &ToolSettings) -> Option<ProfileCurveFacts> {
    let profile = &settings.custom_bevel_profile;
    let [x_min, x_max, y_min, y_max] = profile.view;

    Some(ProfileCurveFacts {
        points: profile.points.iter().map(|point| point.position.to_array()).collect(),
        selected: profile.points.iter().map(|point| point.select).collect(),
        view: [x_min, y_min, x_max, y_max],
    })
}
