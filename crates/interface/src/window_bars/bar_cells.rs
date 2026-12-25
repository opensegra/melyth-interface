use std::collections::HashMap;
use std::sync::OnceLock;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::{PanelRow, RegionLayout};
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

const WINDOW_BAR_CELLS_FORM: &str = include_str!("../../data/interface/forms/window_bar_cells.tsv");
const PRESS_KEY: &str = "cell.press";
const PANEL_LINE_START: &str = "panel\t";

static FORM_BY_CELL: OnceLock<HashMap<&'static str, String>> = OnceLock::new();

fn form_by_cell() -> &'static HashMap<&'static str, String> {
    FORM_BY_CELL.get_or_init(|| {
        let first_panel = WINDOW_BAR_CELLS_FORM.find(PANEL_LINE_START).unwrap_or_default();
        let (opening, panels) = WINDOW_BAR_CELLS_FORM.split_at(first_panel);
        let mut forms: HashMap<&'static str, String> = HashMap::new();
        let mut cell = "";

        for line in panels.lines() {
            if let Some(panel) = line.strip_prefix(PANEL_LINE_START) {
                cell = panel.split('\t').next().unwrap_or_default();
            }

            let form = forms.entry(cell).or_insert_with(|| opening.to_owned());

            form.push_str(line);
            form.push('\n');
        }

        forms
    })
}

#[derive(Clone, Debug, Default)]
pub struct BarCell<'cell> {
    pub cell: &'cell str,
    pub press: Option<PressedOperation>,
    pub icon: &'cell str,
    pub tooltip: &'cell str,
    pub text: &'cell str,
    pub path: &'cell str,
    pub look: RowLook,
    pub options: Vec<ChoiceOption>,
    pub disabled: bool,
}

fn supply_choice(rows: &mut [PanelRow], cell: &BarCell<'_>) {
    for row in rows {
        match row {
            PanelRow::Property { control: PropertyControl::Choice { options, .. }, icon, .. } => {
                options.clone_from(&cell.options);
                *icon = Some(cell.icon.to_owned()).filter(|icon| !icon.is_empty());
            }
            PanelRow::Tooltip { children, .. } | PanelRow::Presented { children, .. } => supply_choice(children, cell),
            _ => {}
        }
    }
}

pub fn bar_cell_layout(cell: &BarCell<'_>) -> RegionLayout {
    let mut shown = AppWindowSnapshot::default()
        .with_text("cell.icon", cell.icon)
        .with_text("cell.tooltip", cell.tooltip)
        .with_text("cell.text", cell.text)
        .with_text("cell.path", cell.path)
        .with_look("cell.look", cell.look)
        .with_value("cell.disabled", ShownValue::Flag(cell.disabled));

    if let Some(press) = &cell.press {
        shown.operations.insert(PRESS_KEY.to_owned(), press.clone());
    }

    let form = form_by_cell().get(cell.cell).map_or("", String::as_str);
    let mut layout = form_of_table(form, &shown);

    for panel in layout.panels.iter_mut() {
        supply_choice(&mut panel.body, cell);
    }

    layout
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_row::PanelRow;

    #[test]
    fn a_cell_loads_only_its_own_table_row_with_the_supplied_values() {
        let cell = BarCell {
            cell: "workspace.compact",
            press: Some(PressedOperation::EditorTypeMenu),
            icon: "WORKSPACE",
            tooltip: "Layout",
            look: RowLook::PLAIN.flat().pressed(true),
            ..BarCell::default()
        };
        let layout = bar_cell_layout(&cell);

        assert_eq!(layout.panels.len(), 1);

        let [PanelRow::Tooltip { text, children }] = layout.panels[0].body.as_slice() else {
            panic!("the compact cell is a tooltip row");
        };
        let [PanelRow::Presented { look, children }] = children.as_slice() else {
            panic!("the compact cell is presented");
        };

        assert_eq!(text, "Layout");
        assert_eq!(look.pressed, Some(true));
        assert!(matches!(children.as_slice(), [PanelRow::Operator { icon: Some(icon), .. }] if icon == "WORKSPACE"));
    }

    #[test]
    fn every_cell_of_the_table_has_a_form_of_its_own() {
        let listed: Vec<&str> = WINDOW_BAR_CELLS_FORM
            .lines()
            .filter_map(|line| line.strip_prefix(PANEL_LINE_START)?.split('\t').next())
            .collect();

        assert_eq!(listed.len(), form_by_cell().len());

        for cell in listed {
            let layout = bar_cell_layout(&BarCell { cell, ..BarCell::default() });

            assert!(layout.panels.iter().map(|panel| panel.id.as_str()).eq([cell]), "{cell}");
        }
    }

    #[test]
    fn a_badge_cell_is_a_right_aligned_dimmed_label() {
        let layout = bar_cell_layout(&BarCell { cell: "workspace.badge", text: "#12", ..BarCell::default() });

        assert!(matches!(layout.panels[0].body.as_slice(), [PanelRow::StyledLabel { text, .. }] if text == "#12"));
    }

    #[test]
    fn a_choice_cell_takes_the_supplied_options_and_icon() {
        let option = ChoiceOption {
            identifier: "Scene".to_owned(),
            label: "Scene".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        };
        let cell = BarCell {
            cell: "top.choice",
            path: "top_bar.scene",
            icon: "SCENE_DATA",
            tooltip: "Browse Scene to be linked",
            options: vec![option.clone()],
            ..BarCell::default()
        };
        let layout = bar_cell_layout(&cell);
        let [PanelRow::Tooltip { children, .. }] = layout.panels[0].body.as_slice() else {
            panic!("the choice cell is a tooltip row");
        };

        assert!(matches!(
            children.as_slice(),
            [PanelRow::Property { field, icon: Some(icon), control: PropertyControl::Choice { options, .. }, .. }]
                if field.path() == "top_bar.scene" && icon == "SCENE_DATA" && options == &vec![option.clone()]
        ));
    }
}
