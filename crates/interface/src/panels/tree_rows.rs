use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::ListRowOperator;
use crate::panels::row_look::RowLook;

pub const BLANK_ICON: &str = "BLANK1";
pub const HIDE_ICON: &str = "HIDE_OFF";
const OPEN_ICON: &str = "DISCLOSURE_TRI_DOWN";
const CLOSED_ICON: &str = "DISCLOSURE_TRI_RIGHT";

pub fn icon_toggle(path: String, tooltip: &str, icon: &str, is_active: bool) -> PanelRow {
    let toggle = PanelRow::Property {
        field: PanelField::of(path),
        label: String::new(),
        control: PropertyControl::Toggle,
        icon: Some(icon.to_owned()),
        enabled: true,
    };
    let named = PanelRow::Tooltip { text: tooltip.to_owned(), children: vec![toggle] };

    if is_active { named } else { PanelRow::Inactive { children: vec![named] } }
}

pub fn name_button(list: &str, index: usize, (name, icon): (&str, Option<&str>), look: RowLook) -> PanelRow {
    PanelRow::Presented {
        look: look.flat().text_left(),
        children: vec![PanelRow::Operator {
            operation: PressedOperation::ListRow(ListRowOperator { list: list.to_owned(), index }),
            label: name.to_owned(),
            icon: icon.map(str::to_owned),
            enabled: true,
        }],
    }
}

pub fn flat_row(children: Vec<PanelRow>) -> PanelRow {
    PanelRow::Presented { look: RowLook::PLAIN.flat(), children: vec![PanelRow::Row { children, aligned: true }] }
}

pub fn boxed_rows(mut rows: Vec<PanelRow>, least_rows: usize) -> PanelRow {
    while rows.len() < least_rows {
        rows.push(PanelRow::Label { text: String::new(), icon: None });
    }

    PanelRow::Boxed { children: vec![PanelRow::Column { children: rows, aligned: true, heading: None }] }
}

pub fn icon_label(icon: &str) -> PanelRow {
    PanelRow::Label { text: String::new(), icon: Some(icon.to_owned()) }
}

pub fn disclosure(root: &str, is_expanded: bool) -> PanelRow {
    let icon = if is_expanded { OPEN_ICON } else { CLOSED_ICON };

    icon_toggle(format!("{root}.is_expanded"), "Expanded", icon, true)
}

pub fn indented(row: PanelRow, depth: usize) -> PanelRow {
    match depth {
        0 => row,
        depth => PanelRow::Indented { levels: u8::try_from(depth).unwrap_or(u8::MAX), children: vec![row] },
    }
}
