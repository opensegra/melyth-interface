use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{ListContent, ListRowOperator};
use crate::panels::template_texts::{TemplateText, template_text};

pub const DEFAULT_LIST_ROWS: usize = 5;

fn row_icon_of(active: bool) -> TemplateText {
    match active {
        true => TemplateText::ListActiveRowIcon,
        false => TemplateText::ListRowIcon,
    }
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
            .map(|(index, name)| PanelRow::Operator {
                operation: PressedOperation::ListRow(ListRowOperator { list: list_id.to_owned(), index }),
                label: name.clone(),
                icon: Some(template_text(row_icon_of(found.active == Some(index))).to_owned()),
                enabled: true,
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
