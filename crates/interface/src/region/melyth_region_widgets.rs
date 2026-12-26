use melyth_action_values::document::texture_id::TextureId;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::operations::row_operation::RampEdit;
use crate::panels::properties_content::{CurveContent, CurveWidgetOwner, PropertiesContent, RampContent};
use crate::panels::template_widgets::{ramp_colour_suffix, ramp_position_suffix};
use melyth_action_values::document::preferences::mapping_edits::ColorRampEdit;
use melyth_action_values::document::preferences::mapping_edits::ColorRampOwner;
use melyth_action_values::document::preferences::mapping_edits::CurveMappingEdit;
use melyth_action_values::document::preferences::mapping_edits::CurveMappingOwner;
use melyth_action_values::document::preferences::profile_edits::ProfileEdit;
use melyth_action_values::document::preferences::profile_edits::ProfileOwner;
use melyth_action_values::grease_pencil::brush::StrokeBrushCurve;
use melyth_action_values::sculpt_paint::brush::BrushCurve;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::region::color_ramp_content::{
    PAINT_BRUSH_OWNER, RAMP_PREFIX, TEXTURE_OWNER, parse_ramp_owner, ramp_content_of, ramp_locals,
};
use crate::region::melyth_region_modifier_content::{CURVE_MAPPING_PREFIX, mapping_curve_content};
use crate::region::stroke_brush_owner::active_stroke_brush;

const STROKE_BRUSH_OWNER: &str = "stroke_brush";
const STROKE_THICKNESS: &str = "stroke_thickness";
const TOOL_FAMILY: &str = "tool";
const TEXTURE_FAMILY: &str = "texture";
const INTERFACE_SCALE: f32 = 1.0;
const SHOWN_BRUSH_CURVES: [(BrushCurve, &str); 5] = [
    (BrushCurve::DistanceFalloff, "distance_falloff"),
    (BrushCurve::Jitter, "jitter"),
    (BrushCurve::Size, "size"),
    (BrushCurve::Strength, "strength"),
    (BrushCurve::CurveParameterFalloff, "curve_parameter_falloff"),
];

const SHOWN_STROKE_CURVES: [(StrokeBrushCurve, &str); 6] = [
    (StrokeBrushCurve::Size, "size"),
    (StrokeBrushCurve::Strength, "strength"),
    (StrokeBrushCurve::Jitter, "jitter"),
    (StrokeBrushCurve::RandomPressure, "random_pressure"),
    (StrokeBrushCurve::RandomStrength, "random_strength"),
    (StrokeBrushCurve::RandomUv, "random_uv"),
];

pub fn paint_mode_of(mode: ViewportMode) -> Option<PaintMode> {
    match mode {
        ViewportMode::Sculpt => Some(PaintMode::Sculpt),
        ViewportMode::VertexPaint => Some(PaintMode::VertexPaint),
        ViewportMode::WeightPaint => Some(PaintMode::WeightPaint),
        ViewportMode::TexturePaint => Some(PaintMode::TexturePaint),
        ViewportMode::SculptCurves => Some(PaintMode::SculptCurves),
        ViewportMode::Object | ViewportMode::Edit | ViewportMode::Pose => None,
    }
}

fn add_stroke_curves(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    let Some(mode) = engine.mode_facts().grease_pencil_mode else { return };
    let Some(brush) = active_stroke_brush(engine, mode) else { return };

    let paint = &engine.tool_settings().grease_pencil_paint;
    let settings = paint.settings_of(brush);

    for (curve, name) in SHOWN_STROKE_CURVES {
        let control_id = format!("{CURVE_MAPPING_PREFIX}{STROKE_BRUSH_OWNER}.{name}");
        let owner = CurveMappingOwner::StrokeBrush { curve };

        content.curves.push((name.to_owned(), mapping_curve_content(control_id, owner, settings.curve(curve))));
    }

    let control_id = format!("{CURVE_MAPPING_PREFIX}{STROKE_THICKNESS}");
    let thickness = mapping_curve_content(control_id, CurveMappingOwner::StrokeThickness, &paint.thickness_curve);

    content.curves.push((STROKE_THICKNESS.to_owned(), thickness));
}

pub fn add_widget_content(
    engine: &dyn SnapshotReads,
    mode: ViewportMode,
    paint_mode: Option<PaintMode>,
    texture: Option<u64>,
    content: &mut PropertiesContent,
) {
    if let Some(brush) = paint_mode_of(mode).and_then(|paint| engine.active_brush(paint)) {
        let stops: Vec<(f32, [f32; 4])> = brush.gradient.stops.iter().map(|stop| (stop.position, stop.color)).collect();
        let ramp = ramp_content_of(
            format!("{RAMP_PREFIX}{PAINT_BRUSH_OWNER}"),
            ColorRampOwner::PaintBrush { paint_mode },
            &stops,
            brush.gradient.active,
        );

        ramp_locals(&ramp, content);
        content.ramps.push((TOOL_FAMILY.to_owned(), ramp));

        for (curve, name) in SHOWN_BRUSH_CURVES {
            let control_id = format!("{CURVE_MAPPING_PREFIX}{PAINT_BRUSH_OWNER}.{name}");
            let owner = CurveMappingOwner::PaintBrush { curve, paint_mode };

            content.curves.push((name.to_owned(), mapping_curve_content(control_id, owner, brush.curves.curve(curve))));
        }
    }
    if paint_mode.is_none() {
        add_stroke_curves(engine, content);
    }

    let Some(texture) = texture else { return };
    let Some(found) = engine.texture_facts(TextureId(texture)) else { return };

    let stops: Vec<(f32, [f32; 4])> = found.color_ramp.stops.iter().map(|stop| (stop.position, stop.color)).collect();
    let ramp = ramp_content_of(
        format!("{RAMP_PREFIX}{TEXTURE_OWNER}.{texture}"),
        ColorRampOwner::Texture { texture },
        &stops,
        found.color_ramp.active,
    );

    ramp_locals(&ramp, content);
    content.ramps.push((TEXTURE_FAMILY.to_owned(), ramp));
}

fn ramp_of<'content>(content: &'content PropertiesContent, control_id: &str) -> Option<&'content RampContent> {
    content.ramps.iter().map(|(_, ramp)| ramp).find(|ramp| ramp.control_id == control_id)
}

fn ramp_owner_in(content: &PropertiesContent, control_id: &str) -> Option<ColorRampOwner> {
    match ramp_of(content, control_id)?.owner {
        CurveWidgetOwner::Ramp(owner) => Some(owner),
        _ => None,
    }
}

fn profile_request(curve: &CurveContent, owner: ProfileOwner, drag: &AreaDrag) -> Option<Action> {
    let [x_min, y_min, x_max, y_max] = curve.view;
    let (width_units, height_units) = (x_max - x_min, y_max - y_min);
    let edit = match drag.step {
        AreaDragStep::Press => ProfileEdit::Click {
            x: x_min + drag.x * width_units,
            y: y_max - drag.y * height_units,
            pixels_per_unit: drag.width_points / width_units,
            interface_scale: INTERFACE_SCALE,
            inserts: false,
            extends: false,
        },
        AreaDragStep::Drag => ProfileEdit::DragSelection {
            x: (drag.x - drag.from_x) * width_units,
            y: -(drag.y - drag.from_y) * height_units,
            snaps: false,
            precise: false,
        },
        AreaDragStep::Release => ProfileEdit::FinishDrag,
    };

    Some(Action::Data(DataAction::EditCurveProfile {
        owner,
        edit,
        gesture: Some(drag.gesture),
        adjusts_last_operation: None,
    }))
}

fn ramp_request(owner: ColorRampOwner, edit: ColorRampEdit, gesture: Option<u64>) -> Action {
    Action::Data(DataAction::EditColorRamp { owner, edit, gesture })
}

pub fn ramp_stop_request(content: &PropertiesContent, ramp: &str, edit: RampEdit) -> Option<Action> {
    let edit = match edit {
        RampEdit::AddStop => ColorRampEdit::AddStop,
        RampEdit::RemoveStop => ColorRampEdit::RemoveActive,
    };

    Some(ramp_request(ramp_owner_in(content, ramp)?, edit, None))
}

pub fn area_drag_request(content: &PropertiesContent, drag: &AreaDrag) -> Option<Action> {
    if let Some(owner) = ramp_owner_in(content, &drag.control_id) {
        let edit = match drag.step {
            AreaDragStep::Press => ColorRampEdit::PickStop {
                position: drag.x,
                width_pixels: drag.width_points,
                interface_scale: INTERFACE_SCALE,
            },
            AreaDragStep::Drag => ColorRampEdit::DragActive { offset: drag.x - drag.from_x },
            AreaDragStep::Release => return None,
        };

        return Some(ramp_request(owner, edit, Some(drag.gesture)));
    }

    let curve = content.curves.iter().map(|(_, curve)| curve).find(|curve| curve.control_id == drag.control_id)?;
    let owner = match curve.owner {
        CurveWidgetOwner::Profile(owner) => return profile_request(curve, owner, drag),
        CurveWidgetOwner::Mapping(owner) => owner,
        CurveWidgetOwner::Shown | CurveWidgetOwner::Ramp(_) => return None,
    };
    let [x_min, y_min, x_max, y_max] = curve.view;
    let (width_units, height_units) = (x_max - x_min, y_max - y_min);
    let edit = match drag.step {
        AreaDragStep::Press => CurveMappingEdit::Click {
            x: x_min + drag.x * width_units,
            y: y_max - drag.y * height_units,
            pixels_per_unit: [drag.width_points / width_units, drag.height_points / height_units],
            interface_scale: INTERFACE_SCALE,
            inserts: false,
            extends: false,
        },
        AreaDragStep::Drag => CurveMappingEdit::DragSelection {
            x: (drag.x - drag.from_x) * width_units,
            y: -(drag.y - drag.from_y) * height_units,
            snaps: false,
            precise: false,
        },
        AreaDragStep::Release => return None,
    };

    Some(Action::Data(DataAction::EditCurveMapping { owner, edit, gesture: Some(drag.gesture) }))
}

pub fn parse_widget_property_request(
    paint_mode: Option<PaintMode>,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    if let Some(control_id) = path.strip_suffix(ramp_position_suffix()) {
        let ShownValue::Real(position) = shown else { return None };

        return Some(ramp_request(
            parse_ramp_owner(paint_mode, control_id)?,
            ColorRampEdit::SetActivePosition { position: *position as f32 },
            gesture,
        ));
    }

    let control_id = path.strip_suffix(ramp_colour_suffix())?;
    let ShownValue::Reals(channels) = shown else { return None };

    let channel = |index: usize, fallback: f32| channels.get(index).copied().unwrap_or(fallback as f64) as f32;
    let colour = [channel(0, 0.0), channel(1, 0.0), channel(2, 0.0), channel(3, 1.0)];

    Some(ramp_request(
        parse_ramp_owner(paint_mode, control_id)?,
        ColorRampEdit::SetActiveColor { color: colour },
        gesture,
    ))
}
