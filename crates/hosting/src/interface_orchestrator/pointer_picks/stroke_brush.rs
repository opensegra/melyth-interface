use glam::Vec2;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::grease_pencil_paint_action::{BrushToggle, StrokeMode};
use melyth_actions::node_operations::curve_tools::{CurvesPenOptions, PenExtrudeHandle};
use melyth_interface_orchestrator::ffi_view::stroke_capture::StrokeCaptureKind;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

pub const STROKE_BRUSH_OPERATORS: [OperatorId; 9] = [
    OperatorId::GREASE_PENCIL_BRUSH_STROKE,
    OperatorId::GREASE_PENCIL_SCULPT_PAINT,
    OperatorId::GREASE_PENCIL_VERTEX_BRUSH_STROKE,
    OperatorId::GREASE_PENCIL_WEIGHT_BRUSH_STROKE,
    OperatorId::GREASE_PENCIL_ERASE_LASSO,
    OperatorId::GREASE_PENCIL_STROKE_TRIM,
    OperatorId::GREASE_PENCIL_PEN,
    OperatorId::GREASE_PENCIL_TEXTURE_GRADIENT,
    OperatorId::SCULPT_CURVES_BRUSH_STROKE,
];

pub fn stroke_switches_of(variant: &OperatorChoice) -> (StrokeMode, BrushToggle) {
    let mode = if variant.names(ChoiceWord::Invert) { StrokeMode::Invert } else { StrokeMode::Normal };
    let brush_toggle = match (variant.names(ChoiceWord::Smooth), variant.names(ChoiceWord::Erase)) {
        (true, _) => BrushToggle::Smooth,
        (false, true) => BrushToggle::Erase,
        (false, false) => BrushToggle::None,
    };

    (mode, brush_toggle)
}

fn began_stroke(
    melyth: &mut MelythEngine,
    place: ViewOperatorPlace,
    variant: &OperatorChoice,
    kind: StrokeCaptureKind,
) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let switches = stroke_switches_of(variant);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_grease_pencil_stroke(session, kind, switches, pixel);
    });

    began
}

pub fn began_draw_stroke(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Draw)
}

pub fn began_sculpt_stroke(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Sculpt)
}

pub fn began_vertex_stroke(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Vertex)
}

pub fn began_weight_stroke(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Weight)
}

pub fn began_erase_lasso(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::EraseLasso)
}

pub fn began_trim(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Trim)
}

pub fn pen_options_of(variant: &OperatorChoice) -> CurvesPenOptions {
    let size = CurvesPenOptions::default().size;

    if variant.names(ChoiceWord::CycleHandleType) {
        return CurvesPenOptions::on_double_click(size);
    }
    if variant.names(ChoiceWord::InsertPoint) || variant.names(ChoiceWord::DeletePoint) {
        return CurvesPenOptions::on_control_press(size);
    }

    let extrude_handle =
        if variant.names(ChoiceWord::Auto) { PenExtrudeHandle::Auto } else { PenExtrudeHandle::Vector };

    CurvesPenOptions::on_press(extrude_handle, size)
}

pub fn began_pen(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Pen { options: pen_options_of(variant) })
}

pub fn began_gradient(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::Gradient)
}

pub fn began_curves_stroke(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    began_stroke(melyth, place, variant, StrokeCaptureKind::CurvesSculpt)
}

pub fn filled_at(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let invert = variant.names(ChoiceWord::Invert);
    let mut filled = false;

    melyth.with_session(place.view, |view, session| {
        filled = view.fill_grease_pencil_at(session, pixel, invert);
    });

    filled
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_row_s_variant_picks_its_mode_and_brush_toggle() {
        for (variant, expected) in [
            ("", (StrokeMode::Normal, BrushToggle::None)),
            ("invert", (StrokeMode::Invert, BrushToggle::None)),
            ("smooth", (StrokeMode::Normal, BrushToggle::Smooth)),
            ("erase", (StrokeMode::Normal, BrushToggle::Erase)),
        ] {
            assert_eq!(stroke_switches_of(&OperatorChoice::parse_choice(variant)), expected, "{variant}");
        }
    }

    #[test]
    fn a_pen_row_s_variant_picks_the_reference_s_press_options() {
        let size = CurvesPenOptions::default().size;

        assert_eq!(
            pen_options_of(&OperatorChoice::parse_choice("extrude_point.move_point.move_segment.select_point")),
            CurvesPenOptions::on_press(PenExtrudeHandle::Vector, size)
        );
        assert_eq!(
            pen_options_of(&OperatorChoice::parse_choice("auto.extrude_point.move_point.move_segment.select_point")),
            CurvesPenOptions::on_press(PenExtrudeHandle::Auto, size)
        );
        assert_eq!(
            pen_options_of(&OperatorChoice::parse_choice("delete_point.insert_point")),
            CurvesPenOptions::on_control_press(size)
        );
        assert_eq!(
            pen_options_of(&OperatorChoice::parse_choice("cycle_handle_type")),
            CurvesPenOptions::on_double_click(size)
        );
    }
}
