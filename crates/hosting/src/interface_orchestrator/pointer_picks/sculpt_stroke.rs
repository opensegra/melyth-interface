use std::sync::atomic::{AtomicU64, Ordering};

use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::grease_pencil_paint_action::BrushToggle;

use crate::interface_orchestrator::pointer_picks::stroke_brush::STROKE_BRUSH_OPERATORS;
use crate::interface_orchestrator::view_operators::ViewOperatorPlace;

static NEXT_SCULPT_GESTURE: AtomicU64 = AtomicU64::new(2_000_000);

const PAINT_STROKE_OPERATORS: [OperatorId; 4] = [
    OperatorId::SCULPT_BRUSH_STROKE,
    OperatorId::PAINT_WEIGHT_PAINT,
    OperatorId::PAINT_VERTEX_PAINT,
    OperatorId::PAINT_IMAGE_PAINT,
];

pub fn drives_paint_stroke(operator: OperatorId) -> bool {
    PAINT_STROKE_OPERATORS.contains(&operator) || STROKE_BRUSH_OPERATORS.contains(&operator)
}

pub fn brush_toggle_of(variant: &OperatorChoice) -> BrushToggle {
    if variant.names(ChoiceWord::Mask) {
        return BrushToggle::Mask;
    }

    match (variant.names(ChoiceWord::Smooth), variant.names(ChoiceWord::Erase)) {
        (true, _) => BrushToggle::Smooth,
        (false, true) => BrushToggle::Erase,
        (false, false) => BrushToggle::None,
    }
}

pub fn began_sculpt_stroke(melyth: &mut MelythEngine, place: ViewOperatorPlace, variant: &OperatorChoice) -> bool {
    let pixel = Vec2::new(place.pixel.0, place.pixel.1);
    let inverted = variant.names(ChoiceWord::Invert);
    let brush_toggle = brush_toggle_of(variant);
    let gesture = NEXT_SCULPT_GESTURE.fetch_add(1, Ordering::Relaxed);
    let mut began = false;

    melyth.with_session(place.view, |view, session| {
        began = view.begin_sculpt_stroke(session, (pixel, 1.0), (inverted, brush_toggle), gesture).unwrap_or(false);
    });

    began
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weight_and_vertex_paint_presses_drive_the_same_stroke_as_a_sculpt_brush() {
        assert!(drives_paint_stroke(OperatorId::SCULPT_BRUSH_STROKE));
        assert!(drives_paint_stroke(OperatorId::PAINT_WEIGHT_PAINT));
        assert!(drives_paint_stroke(OperatorId::PAINT_VERTEX_PAINT));
        assert!(drives_paint_stroke(OperatorId::PAINT_IMAGE_PAINT));
        assert!(!drives_paint_stroke(OperatorId::PAINT_SAMPLE_COLOR));
        assert!(drives_paint_stroke(OperatorId::GREASE_PENCIL_BRUSH_STROKE));
        assert!(drives_paint_stroke(OperatorId::GREASE_PENCIL_WEIGHT_BRUSH_STROKE));
        assert!(drives_paint_stroke(OperatorId::SCULPT_CURVES_BRUSH_STROKE));
        assert!(!drives_paint_stroke(OperatorId::GREASE_PENCIL_FILL));
    }

    #[test]
    fn a_shift_row_strokes_with_the_smooth_brush_toggle_and_a_plain_row_with_none() {
        for (variant, expected) in [
            ("smooth", BrushToggle::Smooth),
            ("erase", BrushToggle::Erase),
            ("invert", BrushToggle::None),
            ("mask", BrushToggle::Mask),
            ("mask.invert", BrushToggle::Mask),
            ("", BrushToggle::None),
        ] {
            assert_eq!(brush_toggle_of(&OperatorChoice::parse_choice(variant)), expected, "{variant}");
        }
    }
}
