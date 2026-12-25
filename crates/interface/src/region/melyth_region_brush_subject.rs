use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub const FIELD_IDENTIFIERS: [(&str, &str); 1] = [("size_unit", "use_locked_size")];

pub struct BrushSubjectSource {
    pub subject_mode: &'static str,
    pub paint_settings: &'static str,
    pub brush_type: &'static str,
    pub shelf: &'static str,
}

pub fn source_of(mode: PaintMode) -> BrushSubjectSource {
    match mode {
        PaintMode::Sculpt => BrushSubjectSource {
            subject_mode: "sculpt",
            paint_settings: "sculpt",
            brush_type: "sculpt_brush_type",
            shelf: "brush_sculpt",
        },
        PaintMode::TexturePaint => BrushSubjectSource {
            subject_mode: "texture_paint",
            paint_settings: "image_paint",
            brush_type: "image_brush_type",
            shelf: "brush_texture_paint",
        },
        PaintMode::VertexPaint => BrushSubjectSource {
            subject_mode: "vertex_paint",
            paint_settings: "vertex_paint",
            brush_type: "vertex_brush_type",
            shelf: "brush_vertex_paint",
        },
        PaintMode::WeightPaint => BrushSubjectSource {
            subject_mode: "weight_paint",
            paint_settings: "weight_paint",
            brush_type: "weight_brush_type",
            shelf: "brush_weight_paint",
        },
    }
}

pub fn word_of(property_value: PropertyValue) -> Option<String> {
    match property_value {
        PropertyValue::Boolean(flag) => Some(flag.to_string()),
        PropertyValue::Choice(text) | PropertyValue::Text(text) => Some(text.to_lowercase()),
        _ => None,
    }
}

pub fn read_word(engine: &EngineSnapshot, path: &str) -> Option<String> {
    let parsed = PropertyPath::parse(path).ok()?;

    engine.property(&parsed).ok()?.value.and_then(word_of)
}
