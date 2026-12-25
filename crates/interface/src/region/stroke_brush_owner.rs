use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::brush_id::BrushId;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::region::live_property_reading::live_property_of;

pub const STROKE_SCULPT_ROOT: &str = "scene.tool_settings.gpencil_sculpt";

const STROKE_DRAW_ROOT: &str = "scene.tool_settings.gpencil_paint";

pub fn stroke_paint_root(mode: ObjectMode) -> Option<&'static str> {
    match mode {
        ObjectMode::PaintGreasePencil => Some(STROKE_DRAW_ROOT),
        ObjectMode::SculptGreasePencil => Some("scene.tool_settings.gpencil_sculpt_paint"),
        ObjectMode::WeightGreasePencil => Some("scene.tool_settings.gpencil_weight_paint"),
        ObjectMode::VertexGreasePencil => Some("scene.tool_settings.gpencil_vertex_paint"),
        ObjectMode::Object
        | ObjectMode::Edit
        | ObjectMode::Sculpt
        | ObjectMode::VertexPaint
        | ObjectMode::WeightPaint
        | ObjectMode::TexturePaint
        | ObjectMode::Pose
        | ObjectMode::SculptCurves => None,
    }
}

fn brush_type_property(mode: ObjectMode) -> Option<&'static str> {
    match mode {
        ObjectMode::PaintGreasePencil => Some("gpencil_brush_type"),
        ObjectMode::SculptGreasePencil => Some("gpencil_sculpt_brush_type"),
        ObjectMode::WeightGreasePencil => Some("gpencil_weight_brush_type"),
        ObjectMode::VertexGreasePencil => Some("gpencil_vertex_brush_type"),
        ObjectMode::Object
        | ObjectMode::Edit
        | ObjectMode::Sculpt
        | ObjectMode::VertexPaint
        | ObjectMode::WeightPaint
        | ObjectMode::TexturePaint
        | ObjectMode::Pose
        | ObjectMode::SculptCurves => None,
    }
}

pub fn stroke_brush_type(engine: &dyn SnapshotReads, mode: ObjectMode) -> Option<String> {
    let path = format!("{}.brush.{}", stroke_paint_root(mode)?, brush_type_property(mode)?);

    match live_property_of(engine, &path).value {
        ShownValue::Choice(brush_type) => Some(brush_type),
        _ => None,
    }
}

pub fn active_stroke_brush(engine: &dyn SnapshotReads, mode: ObjectMode) -> Option<BrushId> {
    let brushes = &engine.tool_settings().grease_pencil_paint.active_brushes;

    match mode {
        ObjectMode::PaintGreasePencil => brushes.draw,
        ObjectMode::SculptGreasePencil => brushes.sculpt,
        ObjectMode::WeightGreasePencil => brushes.weight,
        ObjectMode::VertexGreasePencil => brushes.vertex,
        ObjectMode::Object
        | ObjectMode::Edit
        | ObjectMode::Sculpt
        | ObjectMode::VertexPaint
        | ObjectMode::WeightPaint
        | ObjectMode::TexturePaint
        | ObjectMode::Pose
        | ObjectMode::SculptCurves => None,
    }
}

pub fn stroke_brush_name(engine: &dyn SnapshotReads, mode: ObjectMode) -> Option<String> {
    let active = active_stroke_brush(engine, mode)?;

    engine.data_block_name(DataBlockKey { kind: DataBlockKind::Brush, id: active.0 })
}

pub fn stroke_owner_roots(mode: Option<ObjectMode>) -> Vec<(&'static str, String)> {
    let mut owner_roots = vec![
        ("GPencilSculptSettings", STROKE_SCULPT_ROOT.to_owned()),
        ("GPencilSculptGuide", format!("{STROKE_SCULPT_ROOT}.guide")),
    ];

    if let Some(paint) = mode.and_then(stroke_paint_root) {
        owner_roots.extend([
            ("Brush", format!("{paint}.brush")),
            ("BrushGpencilSettings", format!("{paint}.brush.gpencil_settings")),
            ("GpPaint", STROKE_DRAW_ROOT.to_owned()),
            ("Paint", paint.to_owned()),
            ("UnifiedPaintSettings", format!("{paint}.unified_paint_settings")),
        ]);
    }

    owner_roots
}

#[cfg(test)]
mod tests {
    use super::*;

    const STROKE_MODES: [ObjectMode; 4] = [
        ObjectMode::PaintGreasePencil,
        ObjectMode::SculptGreasePencil,
        ObjectMode::WeightGreasePencil,
        ObjectMode::VertexGreasePencil,
    ];

    #[test]
    fn each_stroke_mode_reads_its_own_brush() {
        let mut roots: Vec<String> = STROKE_MODES
            .into_iter()
            .flat_map(|mode| stroke_owner_roots(Some(mode)))
            .filter(|(owner, _)| *owner == "Brush")
            .map(|(_, root)| root)
            .collect();

        roots.dedup();

        assert_eq!(roots.len(), STROKE_MODES.len());
    }

    #[test]
    fn outside_the_stroke_modes_only_the_sculpt_settings_have_an_owner() {
        let owners: Vec<&str> = stroke_owner_roots(None).into_iter().map(|(owner, _)| owner).collect();

        assert_eq!(owners, ["GPencilSculptSettings", "GPencilSculptGuide"]);
        assert_eq!(stroke_paint_root(ObjectMode::Sculpt), None);
    }
}
