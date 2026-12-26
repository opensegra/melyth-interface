use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{ListContent, ListRowOperator};
use crate::panels::template_texts::{TemplateText, template_text};

pub const DEFAULT_LIST_ROWS: usize = 5;
const CHECKED_NAME_SHARE: f32 = 0.88;

fn row_icon_of(active: bool) -> TemplateText {
    match active {
        true => TemplateText::ListActiveRowIcon,
        false => TemplateText::ListRowIcon,
    }
}

fn row_icon(list: &ListContent, index: usize) -> String {
    list.icons.get(index).cloned().unwrap_or_else(|| template_text(row_icon_of(list.active == Some(index))).to_owned())
}

fn checked_row(row: PanelRow, check: &str) -> PanelRow {
    let toggle = PanelRow::Property {
        field: PanelField::of(check.to_owned()),
        label: String::new(),
        control: PropertyControl::Toggle,
        icon: None,
        enabled: true,
    };

    PanelRow::Split { factor: CHECKED_NAME_SHARE, children: vec![row, toggle] }
}

pub fn list_node(list_id: &str, title: &str, list: Option<&ListContent>, least_rows: usize) -> PanelRow {
    let mut rows: Vec<PanelRow> = match list {
        Some(ListContent { rows, arrival: Some(arrival), .. }) if rows.is_empty() => {
            vec![PanelRow::Operator {
                operation: PressedOperation::ListPlaceholder { list: list_id.to_owned() },
                label: template_text(TemplateText::ListArrives).replace("{title}", title).replace("{arrival}", arrival),
                icon: None,
                enabled: false,
            }]
        }
        Some(found) => found
            .rows
            .iter()
            .enumerate()
            .map(|(index, name)| {
                let row = PanelRow::Operator {
                    operation: PressedOperation::ListRow(ListRowOperator { list: list_id.to_owned(), index }),
                    label: name.clone(),
                    icon: Some(row_icon(found, index)),
                    enabled: true,
                };

                match found.checks.get(index) {
                    Some(check) => checked_row(row, check),
                    None => row,
                }
            })
            .collect(),
        None => vec![PanelRow::Label { text: title.to_owned(), icon: None }],
    };

    if list.is_some_and(|found| found.arrival.is_none()) {
        let padded = if least_rows == 0 { DEFAULT_LIST_ROWS } else { least_rows };

        while rows.len() < padded {
            rows.push(PanelRow::Label { text: String::new(), icon: None });
        }
    }

    PanelRow::Boxed { children: vec![PanelRow::Column { children: rows, aligned: true, heading: None }] }
}
