use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_foundation::names::name_words::words_after;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;

pub const PAINT_CURVE_FAMILY: &str = "paint_curve";
pub const PAINT_CURVE_NAME_PATH: &str = "paint_curve_block.name";
pub const PALETTE_FAMILY: &str = "palette";
pub const PALETTE_NAME_PATH: &str = "palette_block.name";
pub const PALETTE_SORT_PATH: &str = "palette_block.sort_by";
const SWATCH_WORD: &str = "palette_swatch";
const SWATCHES_PER_ROW: usize = 10;
const SORT_ICON: &str = "SORTSIZE";
const SORT_TOOLTIP: &str = "Sort By";
const SORT_ORDERS: [(&str, &str); 4] =
    [("HSV", "Hue"), ("SVH", "Saturation"), ("VHS", "Value"), ("LUMINANCE", "Luminance")];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PaletteContent {
    pub colour_count: usize,
    pub active_colour: usize,
}

pub fn swatch_path(index: usize) -> String {
    format!("{SWATCH_WORD}.{index}")
}

pub fn swatch_index_of(path: &str) -> Option<usize> {
    words_after(path, &[SWATCH_WORD], '.')?.parse().ok()
}

fn palette_button(operator: OperatorId, choice: &str, icon: &str, tooltip: &str) -> PanelRow {
    PanelRow::Tooltip {
        text: tooltip.to_owned(),
        children: vec![PanelRow::Operator {
            operation: PressedOperation::Operator { operator, choice: OperatorChoice::parse_choice(choice) },
            label: String::new(),
            icon: Some(icon.to_owned()),
            enabled: true,
        }],
    }
}

fn sort_menu() -> PanelRow {
    let options = SORT_ORDERS
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();

    PanelRow::Tooltip {
        text: SORT_TOOLTIP.to_owned(),
        children: vec![PanelRow::Property {
            field: PanelField::of(PALETTE_SORT_PATH.to_owned()),
            label: String::new(),
            control: PropertyControl::Choice { options, expanded: false },
            icon: Some(SORT_ICON.to_owned()),
            enabled: true,
        }],
    }
}

fn swatch_row(first: usize, content: PaletteContent) -> PanelRow {
    let children = (first..first + SWATCHES_PER_ROW)
        .map(|index| {
            if index >= content.colour_count {
                return PanelRow::Label { text: String::new(), icon: None };
            }

            PanelRow::Property {
                field: PanelField::of(swatch_path(index)),
                label: String::new(),
                control: PropertyControl::PaletteSwatch { is_active: index == content.active_colour },
                icon: None,
                enabled: true,
            }
        })
        .collect();

    PanelRow::Row { children, aligned: true }
}

pub fn palette_template_rows(palette: Option<PaletteContent>) -> Vec<PanelRow> {
    let Some(content) = palette else { return Vec::new() };

    let mut buttons = vec![
        palette_button(OperatorId::PALETTE_COLOR_ADD, "", "ADD", "New Palette Color"),
        palette_button(OperatorId::PALETTE_COLOR_DELETE, "", "REMOVE", "Delete Palette Color"),
    ];

    if content.colour_count > 0 {
        let up = ChoiceWord::Up.name();
        let down = ChoiceWord::Down.name();

        buttons.push(palette_button(OperatorId::PALETTE_COLOR_MOVE, up, "TRIA_UP", "Move Palette Color Up"));
        buttons.push(palette_button(OperatorId::PALETTE_COLOR_MOVE, down, "TRIA_DOWN", "Move Palette Color Down"));
        buttons.push(sort_menu());
    }

    let swatches = (0..content.colour_count).step_by(SWATCHES_PER_ROW).map(|first| swatch_row(first, content));

    vec![
        PanelRow::Row { children: buttons, aligned: true },
        PanelRow::Column { children: swatches.collect(), aligned: true, heading: None },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn swatches_in(rows: &[PanelRow]) -> Vec<(String, bool)> {
        let mut found = Vec::new();

        for row in rows {
            if let PanelRow::Property { field, control: PropertyControl::PaletteSwatch { is_active }, .. } = row {
                found.push((field.path().to_owned(), *is_active));
            }

            found.extend(swatches_in(row.child_rows()));
        }

        found
    }

    #[test]
    fn no_palette_shows_nothing_and_an_empty_one_only_adds_and_removes() {
        assert!(palette_template_rows(None).is_empty());

        let rows = palette_template_rows(Some(PaletteContent::default()));

        assert_eq!(rows[0].child_rows().len(), 2);
        assert!(swatches_in(&rows).is_empty());
    }

    #[test]
    fn every_colour_is_a_swatch_and_the_last_row_keeps_the_swatch_width() {
        let rows = palette_template_rows(Some(PaletteContent { colour_count: 12, active_colour: 11 }));
        let swatches = swatches_in(&rows);

        assert_eq!(rows[0].child_rows().len(), 5);
        assert_eq!(swatches.len(), 12);
        assert_eq!(swatches.iter().filter(|(_, is_active)| *is_active).count(), 1);
        assert_eq!(swatches[11], (swatch_path(11), true));
        assert_eq!(rows[1].child_rows()[1].child_rows().len(), SWATCHES_PER_ROW);
        assert_eq!(swatch_index_of(&swatches[11].0), Some(11));
    }
}
