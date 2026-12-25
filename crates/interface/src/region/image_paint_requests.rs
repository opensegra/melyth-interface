use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_action_values::sculpt_paint::palette_data::PaletteStep;
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::properties_content::PropertiesContent;
use crate::region::brush_texture_rows::{brush_texture_operator_request, brush_texture_request};
use crate::region::melyth_region_data_blocks::data_block_operator_request;
use crate::region::melyth_region_widgets::parse_widget_property_request;
use crate::region::paint_curve_requests::paint_curve_request;
use crate::region::palette_requests::palette_request;
use crate::region::properties_press::panel_press_request;

pub const IMAGE_PAINT_MODE: PaintMode = PaintMode::TexturePaint;

fn palette_operator_request(operator: OperatorId, choice: &OperatorChoice) -> Option<Action> {
    let paint_mode = Some(IMAGE_PAINT_MODE);
    let edit = match operator {
        OperatorId::PALETTE_COLOR_ADD => PaintAction::AddPaletteColor { paint_mode },
        OperatorId::PALETTE_COLOR_DELETE => PaintAction::DeletePaletteColor { index: None, paint_mode },
        OperatorId::PALETTE_COLOR_MOVE if choice.names(ChoiceWord::Down) => {
            PaintAction::MovePaletteColor { step: PaletteStep::Down, paint_mode }
        }
        OperatorId::PALETTE_COLOR_MOVE => PaintAction::MovePaletteColor { step: PaletteStep::Up, paint_mode },
        _ => return None,
    };

    Some(Action::Paint(edit))
}

pub fn image_paint_property_request(
    engine: &dyn SnapshotReads,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    let paint_mode = Some(IMAGE_PAINT_MODE);

    parse_widget_property_request(paint_mode, path, shown, gesture)
        .or_else(|| palette_request(engine, paint_mode, path, shown))
        .or_else(|| paint_curve_request(engine, paint_mode, path, shown))
        .or_else(|| brush_texture_request(engine, paint_mode, path, shown))
}

pub fn image_paint_press_request(
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    operation: &PressedOperation,
) -> Option<Action> {
    let paint_mode = Some(IMAGE_PAINT_MODE);

    match operation {
        PressedOperation::Operator { operator, choice } => palette_operator_request(*operator, choice),
        PressedOperation::Template { .. } => data_block_operator_request(paint_mode, operation)
            .or_else(|| brush_texture_operator_request(engine, paint_mode, operation)),
        _ => panel_press_request(engine, content, operation),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_palette_buttons_edit_the_palette_of_texture_paint() {
        let add = palette_operator_request(OperatorId::PALETTE_COLOR_ADD, &OperatorChoice::default());
        let down = OperatorChoice::parse_choice(ChoiceWord::Down.name());
        let moved = palette_operator_request(OperatorId::PALETTE_COLOR_MOVE, &down);

        assert!(matches!(
            add,
            Some(Action::Paint(PaintAction::AddPaletteColor { paint_mode: Some(PaintMode::TexturePaint) }))
        ));
        assert!(matches!(
            moved,
            Some(Action::Paint(PaintAction::MovePaletteColor {
                step: PaletteStep::Down,
                paint_mode: Some(PaintMode::TexturePaint),
            }))
        ));
        assert!(palette_operator_request(OperatorId::OBJECT_DELETE, &OperatorChoice::default()).is_none());
    }
}
