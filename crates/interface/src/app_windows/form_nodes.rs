use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use melyth_interface_draw::layout_tree::ChoiceOption;

pub fn choice_options(options: &[(&str, &str)]) -> Vec<ChoiceOption> {
    options
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

pub fn panel(id: &str, title: &str, body: Vec<PanelRow>) -> PanelLayout {
    PanelLayout {
        id: id.to_owned(),
        title: title.to_owned(),
        closed: false,
        hides_header: false,
        header: Vec::new(),
        body,
        children: Vec::new(),
    }
}

pub fn headless_panel(id: &str, body: Vec<PanelRow>) -> PanelLayout {
    PanelLayout { hides_header: true, ..panel(id, "", body) }
}

pub fn form(panels: Vec<PanelLayout>) -> RegionLayout {
    RegionLayout { panels: panels.into(), property_split: true }
}

pub fn stacked_form(panels: Vec<PanelLayout>) -> RegionLayout {
    RegionLayout { panels: panels.into(), property_split: false }
}
