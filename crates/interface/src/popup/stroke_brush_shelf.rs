use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_screen_values::screen_layout::asset_shelf_content::{AssetShelfContent, AssetShelfEntry};

const BRUSH_ACTION: &str = "Choosing a brush";
const PREVIEW_POINTS: f64 = 48.0;

const DRAW_ENTRIES: &[(&str, &str)] = &[
    ("Airbrush", "Draw"),
    ("Eraser Hard", "Erase"),
    ("Eraser Soft", "Erase"),
    ("Eraser Stroke", "Erase"),
    ("Fill", "Utilities"),
    ("Ink Pen", "Draw"),
    ("Ink Pen Rough", "Draw"),
    ("Marker Bold", "Draw"),
    ("Marker Chisel", "Draw"),
    ("Pen", "Draw"),
    ("Pencil", "Draw"),
    ("Pencil Soft", "Draw"),
    ("Tint", "Utilities"),
];
const SCULPT_ENTRIES: &[(&str, &str)] = &[
    ("Clone", "Utilities"),
    ("Grab", "Transform"),
    ("Pinch", "Transform"),
    ("Pull", "Transform"),
    ("Randomize", "Contrast"),
    ("Smooth", "Contrast"),
    ("Strength", "Contrast"),
    ("Thickness", "Contrast"),
    ("Twist", "Transform"),
];
const WEIGHT_ENTRIES: &[(&str, &str)] = &[("Average", ""), ("Blur", ""), ("Paint", ""), ("Smear", "")];
const VERTEX_ENTRIES: &[(&str, &str)] = &[("Average", ""), ("Blur", ""), ("Paint", ""), ("Replace", ""), ("Smear", "")];

fn shelf_of(id: &str, entries: &[(&str, &str)], active_name: &str) -> AssetShelfContent {
    AssetShelfContent {
        id: id.to_owned(),
        entries: entries.iter().map(|(name, catalog)| AssetShelfEntry::new(name, catalog, None)).collect(),
        active_name: Some(active_name.to_owned()),
        arrives: String::new(),
        is_shown_at_first: true,
        action: BRUSH_ACTION.to_owned(),
        default_preview_size: PREVIEW_POINTS,
        drag_prefix: None,
    }
}

pub fn stroke_shelf_content(mode: ObjectMode) -> Option<AssetShelfContent> {
    match mode {
        ObjectMode::PaintGreasePencil => Some(shelf_of("brush_gpencil_paint", DRAW_ENTRIES, "Pencil")),
        ObjectMode::SculptGreasePencil => Some(shelf_of("brush_gpencil_sculpt", SCULPT_ENTRIES, "Smooth")),
        ObjectMode::WeightGreasePencil => Some(shelf_of("brush_gpencil_weight", WEIGHT_ENTRIES, "Paint")),
        ObjectMode::VertexGreasePencil => Some(shelf_of("brush_gpencil_vertex", VERTEX_ENTRIES, "Paint")),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_stroke_shelf_lists_its_starting_brush() {
        for mode in [
            ObjectMode::PaintGreasePencil,
            ObjectMode::SculptGreasePencil,
            ObjectMode::WeightGreasePencil,
            ObjectMode::VertexGreasePencil,
        ] {
            let shelf = stroke_shelf_content(mode).unwrap_or_else(|| panic!("{mode:?} has a shelf"));

            assert!(shelf.entries.iter().any(|entry| Some(&entry.name) == shelf.active_name.as_ref()), "{mode:?}");
        }

        assert!(stroke_shelf_content(ObjectMode::Object).is_none());
    }
}
