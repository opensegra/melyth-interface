use melyth_action_values::sculpt_paint::brush::common_choices::{
    BrushImageBrushType, BrushSculptBrushType, BrushVertexBrushType,
};
use melyth_action_values::sculpt_paint::brush::common_settings::BrushCommonSettings;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

pub fn brush_capability_reads(brush: &BrushCommonSettings) -> Vec<(&'static str, ShownValue)> {
    sculpt_capabilities(brush.sculpt_brush_type)
        .into_iter()
        .chain([
            ("BrushCapabilitiesVertexPaint.has_color", matches!(brush.vertex_brush_type, BrushVertexBrushType::Draw)),
            (
                "BrushCapabilitiesImagePaint.has_color",
                matches!(brush.image_brush_type, BrushImageBrushType::Draw | BrushImageBrushType::Fill),
            ),
            ("BrushCapabilitiesImagePaint.has_radius", !matches!(brush.image_brush_type, BrushImageBrushType::Fill)),
        ])
        .map(|(read, supported)| (read, ShownValue::Flag(supported)))
        .collect()
}

fn sculpt_capabilities(kind: BrushSculptBrushType) -> [(&'static str, bool); 7] {
    use BrushSculptBrushType as Kind;

    [
        ("BrushCapabilitiesSculpt.has_color", matches!(kind, Kind::Paint)),
        (
            "BrushCapabilitiesSculpt.has_auto_smooth",
            !matches!(kind, Kind::Mask | Kind::Smooth | Kind::Paint | Kind::Smear | Kind::Blur),
        ),
        (
            "BrushCapabilitiesSculpt.has_normal_weight",
            matches!(kind, Kind::Grab | Kind::SnakeHook | Kind::ElasticDeform),
        ),
        ("BrushCapabilitiesSculpt.has_pinch_factor", matches!(kind, Kind::Blob | Kind::Crease | Kind::SnakeHook)),
        ("BrushCapabilitiesSculpt.has_rake_factor", matches!(kind, Kind::SnakeHook)),
        (
            "BrushCapabilitiesSculpt.has_plane_offset",
            matches!(kind, Kind::Clay | Kind::ClayStrips | Kind::ClayThumb | Kind::Plane),
        ),
        ("BrushCapabilitiesSculpt.has_height", matches!(kind, Kind::Layer)),
    ]
}
