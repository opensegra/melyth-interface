use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelLayout;

pub const EXPORTERS_PANEL: &str = "COLLECTION_PT_exporters";

pub fn exporter_panels(layouts: &[PanelLayout], tab: &str) -> Vec<PanelDefinition> {
    let mut panels = Vec::new();

    add_nested_panels(layouts, tab, EXPORTERS_PANEL, &mut panels);

    panels
}

fn add_nested_panels(layouts: &[PanelLayout], tab: &str, parent: &str, panels: &mut Vec<PanelDefinition>) {
    for layout in layouts {
        panels.push(PanelDefinition {
            id: layout.id.clone(),
            tab: tab.to_owned(),
            title: layout.title.clone(),
            parent: Some(parent.to_owned()),
            closed_at_first: layout.closed,
            hides_header: layout.hides_header,
            shown_when: None,
            header: layout.header.clone(),
            body: layout.body.clone(),
        });
        add_nested_panels(&layout.children, tab, &layout.id, panels);
    }
}
