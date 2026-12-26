use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;

pub const CAMERA_BACKGROUND_PANEL: &str = "DATA_PT_camera_background_image";
pub const TEXT_BOX_PANEL: &str = "DATA_PT_text_boxes";

const REPEATED_PANELS: [&str; 2] = [CAMERA_BACKGROUND_PANEL, TEXT_BOX_PANEL];
const NUMBERED_OPERATORS: [OperatorId; 3] =
    [OperatorId::VIEW3D_CAMERA_BACKGROUND_IMAGE_REMOVE, OperatorId::CLIP_RELOAD, OperatorId::FONT_TEXTBOX_REMOVE];

fn is_element_row(row: &PanelRow) -> bool {
    match row {
        PanelRow::Boxed { .. } => true,
        PanelRow::ActiveWhen { children, .. } => children.first().is_some_and(is_element_row),
        _ => false,
    }
}

pub fn parted_element_rows(panel_id: &str, rows: &[PanelRow]) -> (Vec<PanelRow>, Vec<PanelRow>) {
    if !REPEATED_PANELS.contains(&panel_id) {
        return (Vec::new(), rows.to_vec());
    }

    rows.iter().cloned().partition(is_element_row)
}

fn choose_operator(row: &mut PanelRow, choice_of: &dyn Fn(OperatorId) -> Option<OperatorChoice>) {
    match row {
        PanelRow::Operator { operation: PressedOperation::Operator { operator, choice }, .. } => {
            if let Some(chosen) = choice_of(*operator) {
                *choice = chosen;
            }
        }
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::Presented { children, .. } => choose_operators(children, choice_of),
        _ => {}
    }
}

pub fn choose_operators(rows: &mut [PanelRow], choice_of: &dyn Fn(OperatorId) -> Option<OperatorChoice>) {
    for row in rows {
        choose_operator(row, choice_of);
    }
}

pub fn number_rows(rows: &mut [PanelRow], index: usize) {
    choose_operators(rows, &|operator| {
        NUMBERED_OPERATORS.contains(&operator).then(|| {
            OperatorChoice::of_parts(vec![ChoicePart::Number { word: ChoiceWord::Index, number: index as f64 }])
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::content_panels::panels_with_content;
    use crate::panels::properties_content::PropertiesContent;

    fn background_roots(index: usize) -> Vec<(String, String)> {
        vec![("CameraBackgroundImage".to_owned(), format!("cameras[\"Camera\"].background_images[{index}]"))]
    }

    fn drawn_backgrounds(count: usize) -> String {
        let content = PropertiesContent {
            tables: vec![("data".to_owned(), "data.camera".to_owned())].into(),
            owner_roots: vec![("Camera".to_owned(), "objects[\"Camera\"].data".to_owned())],
            repeated_rows: vec![(CAMERA_BACKGROUND_PANEL.to_owned(), (0..count).map(background_roots).collect())],
            ..PropertiesContent::default()
        };
        let panels = panels_with_content("data", &content);

        format!("{:?}", panels.iter().find(|panel| panel.id == CAMERA_BACKGROUND_PANEL))
    }

    #[test]
    fn each_background_image_has_its_own_box() {
        let drawn = drawn_backgrounds(2);

        for index in 0..2 {
            assert!(drawn.contains(&format!("background_images[{index}].show_background_image")), "{index}");
        }

        assert!(drawn.contains("VIEW3D_CAMERA_BACKGROUND_IMAGE_REMOVE") || drawn.contains("background_image_remove"));
    }

    #[test]
    fn a_camera_without_background_images_only_adds_one() {
        let drawn = drawn_backgrounds(0);

        assert!(drawn.contains("Add Image"));
        assert!(!drawn.contains("show_background_image\""));
    }

    #[test]
    fn a_remove_button_names_its_element() {
        let operator = OperatorId::FONT_TEXTBOX_REMOVE;
        let mut rows = vec![PanelRow::Boxed {
            children: vec![PanelRow::Operator {
                operation: PressedOperation::of_operator(operator),
                label: String::new(),
                icon: None,
                enabled: true,
            }],
        }];

        number_rows(&mut rows, 3);

        let numbered = rows.first().and_then(|row| row.child_rows().first());

        assert!(matches!(
            numbered,
            Some(PanelRow::Operator { operation: PressedOperation::Operator { choice, .. }, .. })
                if choice.number_of(ChoiceWord::Index) == Some(3.0)
        ));
    }
}
