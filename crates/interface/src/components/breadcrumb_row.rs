use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use crate::panels::template_texts::{TemplateText, template_text};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Crumb<'crumb> {
    pub title: &'crumb str,
    pub icon: &'crumb str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CrumbEnd<'end> {
    pub operation: PressedOperation,
    pub icon: &'end str,
    pub tooltip: &'end str,
}

pub fn breadcrumb_row(crumbs: &[Crumb<'_>], end: &CrumbEnd<'_>) -> PanelRow {
    let mut children = Vec::with_capacity(2 * crumbs.len() + 2);

    for (index, crumb) in crumbs.iter().enumerate() {
        if index > 0 {
            let arrow = template_text(TemplateText::BreadcrumbArrowIcon);

            children.push(PanelRow::Label { text: String::new(), icon: Some(arrow.to_owned()) });
        }

        children.push(PanelRow::Label { text: crumb.title.to_owned(), icon: Some(crumb.icon.to_owned()) });
    }

    let pressed = PanelRow::Operator {
        operation: end.operation.clone(),
        label: String::new(),
        icon: Some(end.icon.to_owned()),
        enabled: true,
    };
    let presented = PanelRow::Presented { look: RowLook::PLAIN.flat(), children: vec![pressed] };

    children.push(PanelRow::FlexibleSpace);
    children.push(PanelRow::Tooltip { text: end.tooltip.to_owned(), children: vec![presented] });

    PanelRow::Row { children, aligned: false }
}
