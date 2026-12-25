mod annotation;
mod brush_radial;
mod cursor_placement;
mod face_set_visibility;
mod region_gesture;
mod region_select;
mod ruler;
mod sample_color;
mod sculpt_stroke;
mod stroke_brush;
mod stroke_shape;

use crate::interface_orchestrator::view_operators::ViewOperator;
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_orchestrator::shape_edit::StrokeShape;

pub use region_gesture::{RegionGesture, applied_region_gesture};
pub use sculpt_stroke::drives_paint_stroke;

pub const ROWS: &[ViewOperator] = &[
    ViewOperator { id: OperatorId::GPENCIL_ANNOTATE, choice: "", run: annotation::began_annotation },
    ViewOperator { id: OperatorId::VIEW3D_CURSOR3D, choice: "", run: cursor_placement::placed_cursor },
    ViewOperator { id: OperatorId::VIEW3D_RULER_ADD, choice: "", run: ruler::added_ruler },
    ViewOperator { id: OperatorId::VIEW3D_RULER_REMOVE, choice: "", run: ruler::removed_ruler },
    ViewOperator { id: OperatorId::SCULPT_BRUSH_STROKE, choice: "", run: sculpt_stroke::began_sculpt_stroke },
    ViewOperator { id: OperatorId::PAINT_WEIGHT_PAINT, choice: "", run: sculpt_stroke::began_sculpt_stroke },
    ViewOperator { id: OperatorId::PAINT_VERTEX_PAINT, choice: "", run: sculpt_stroke::began_sculpt_stroke },
    ViewOperator { id: OperatorId::PAINT_IMAGE_PAINT, choice: "", run: sculpt_stroke::began_sculpt_stroke },
    ViewOperator { id: OperatorId::VIEW3D_SELECT_CIRCLE, choice: "", run: region_select::selected_region },
    ViewOperator {
        id: OperatorId::SCULPT_FACE_SET_CHANGE_VISIBILITY,
        choice: "",
        run: face_set_visibility::changed_face_set_visibility,
    },
    ViewOperator { id: OperatorId::PAINT_SAMPLE_COLOR, choice: "", run: sample_color::sampled_color },
    ViewOperator { id: OperatorId::GREASE_PENCIL_BRUSH_STROKE, choice: "", run: stroke_brush::began_draw_stroke },
    ViewOperator { id: OperatorId::GREASE_PENCIL_SCULPT_PAINT, choice: "", run: stroke_brush::began_sculpt_stroke },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_VERTEX_BRUSH_STROKE,
        choice: "",
        run: stroke_brush::began_vertex_stroke,
    },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_WEIGHT_BRUSH_STROKE,
        choice: "",
        run: stroke_brush::began_weight_stroke,
    },
    ViewOperator { id: OperatorId::GREASE_PENCIL_FILL, choice: "", run: stroke_brush::filled_at },
    ViewOperator { id: OperatorId::GREASE_PENCIL_ERASE_LASSO, choice: "", run: stroke_brush::began_erase_lasso },
    ViewOperator { id: OperatorId::GREASE_PENCIL_STROKE_TRIM, choice: "", run: stroke_brush::began_trim },
    ViewOperator { id: OperatorId::GREASE_PENCIL_PEN, choice: "", run: stroke_brush::began_pen },
    ViewOperator { id: OperatorId::GREASE_PENCIL_TEXTURE_GRADIENT, choice: "", run: stroke_brush::began_gradient },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_PRIMITIVE_LINE,
        choice: "",
        run: |melyth, place, _| stroke_shape::began_shape(melyth, place, StrokeShape::Line),
    },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_PRIMITIVE_POLYLINE,
        choice: "",
        run: |melyth, place, _| stroke_shape::began_shape(melyth, place, StrokeShape::Polyline),
    },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_PRIMITIVE_ARC,
        choice: "",
        run: |melyth, place, _| stroke_shape::began_shape(melyth, place, StrokeShape::Arc),
    },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_PRIMITIVE_CURVE,
        choice: "",
        run: |melyth, place, _| stroke_shape::began_shape(melyth, place, StrokeShape::Curve),
    },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_PRIMITIVE_BOX,
        choice: "",
        run: |melyth, place, _| stroke_shape::began_shape(melyth, place, StrokeShape::Box),
    },
    ViewOperator {
        id: OperatorId::GREASE_PENCIL_PRIMITIVE_CIRCLE,
        choice: "",
        run: |melyth, place, _| stroke_shape::began_shape(melyth, place, StrokeShape::Circle),
    },
    ViewOperator { id: OperatorId::GREASE_PENCIL_INTERPOLATE, choice: "", run: stroke_shape::began_interpolation },
    ViewOperator { id: OperatorId::SCULPT_CURVES_BRUSH_STROKE, choice: "", run: stroke_brush::began_curves_stroke },
    ViewOperator { id: OperatorId::WM_RADIAL_CONTROL, choice: "", run: brush_radial::began_brush_radial },
];

#[cfg(test)]
mod tests {
    use crate::interface_orchestrator::view_operator_table::find_view_operator;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn pointer_pick_rows_resolve_their_operator_ids_and_variants() {
        for (id, expected_base, expected_variant) in [
            (OperatorId::VIEW3D_CURSOR3D.idname(), OperatorId::VIEW3D_CURSOR3D.idname(), ""),
            (OperatorId::VIEW3D_RULER_ADD.idname(), OperatorId::VIEW3D_RULER_ADD.idname(), ""),
            (OperatorId::VIEW3D_RULER_REMOVE.idname(), OperatorId::VIEW3D_RULER_REMOVE.idname(), ""),
            ("sculpt.brush_stroke.invert", OperatorId::SCULPT_BRUSH_STROKE.idname(), "invert"),
            ("paint.weight_paint.invert", OperatorId::PAINT_WEIGHT_PAINT.idname(), "invert"),
            (OperatorId::PAINT_VERTEX_PAINT.idname(), OperatorId::PAINT_VERTEX_PAINT.idname(), ""),
            ("paint.vertex_paint.smooth", OperatorId::PAINT_VERTEX_PAINT.idname(), "smooth"),
            ("paint.image_paint.invert", OperatorId::PAINT_IMAGE_PAINT.idname(), "invert"),
            (
                "sculpt.face_set_change_visibility.hide_active",
                OperatorId::SCULPT_FACE_SET_CHANGE_VISIBILITY.idname(),
                "hide_active",
            ),
            (OperatorId::PAINT_SAMPLE_COLOR.idname(), OperatorId::PAINT_SAMPLE_COLOR.idname(), ""),
            (
                "view3d.select_circle.sub.no_wait_for_input",
                OperatorId::VIEW3D_SELECT_CIRCLE.idname(),
                "sub.no_wait_for_input",
            ),
        ] {
            let found = find_view_operator(id);

            assert_eq!(
                found.map(|(row, variant)| (row.id.idname(), variant.text())),
                Some((expected_base, expected_variant.to_owned()))
            );
        }
    }
}
