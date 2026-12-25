use melyth_interface_draw::layout_tree::PropertyControl;

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;

#[derive(Clone, Debug, PartialEq)]
pub enum CellWidget {
    Press { operation: PressedOperation, label: String, icon: Option<String> },
    Field { path: String, label: String, control: PropertyControl, icon: Option<String> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct CellShown {
    pub tooltip: Option<String>,
    pub look: Option<RowLook>,
    pub enabled: bool,
}

impl CellShown {
    pub const PLAIN: CellShown = CellShown { tooltip: None, look: None, enabled: true };

    pub fn described(tooltip: &str) -> CellShown {
        CellShown { tooltip: Some(tooltip.to_owned()), ..CellShown::PLAIN }
    }
}

impl CellWidget {
    pub fn pressed(operation: PressedOperation, label: &str, icon: Option<&str>) -> CellWidget {
        CellWidget::Press { operation, label: label.to_owned(), icon: icon.map(str::to_owned) }
    }

    pub fn field(path: &str, label: &str, control: PropertyControl) -> CellWidget {
        CellWidget::Field { path: path.to_owned(), label: label.to_owned(), control, icon: None }
    }
}

fn leaf_of(widget: CellWidget, enabled: bool) -> PanelRow {
    match widget {
        CellWidget::Press { operation, label, icon } => PanelRow::Operator { operation, label, icon, enabled },
        CellWidget::Field { path, label, control, icon } => {
            PanelRow::Property { field: PanelField::of(path), label, control, icon, enabled }
        }
    }
}

pub fn cell_row(widget: CellWidget, shown: &CellShown) -> PanelRow {
    let leaf = leaf_of(widget, shown.enabled);
    let described = match &shown.tooltip {
        Some(text) => PanelRow::Tooltip { text: text.clone(), children: vec![leaf] },
        None => leaf,
    };

    match shown.look {
        Some(look) => PanelRow::Presented { look, children: vec![described] },
        None => described,
    }
}
