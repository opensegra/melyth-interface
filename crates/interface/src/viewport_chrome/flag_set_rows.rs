use melyth_interface_draw::layout_tree::PropertyControl;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::panels::layout_leaves::mapped_definition_leaves;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::{PanelLayout, PanelRow};
use crate::viewport_chrome::chrome_forms::{SIDEBAR_PANELS_FORM, form_panel, listed_entry};

fn member_toggles(path: &str, control: &PropertyControl) -> Option<PanelLayout> {
    let PropertyControl::Choice { options, .. } = control else {
        return None;
    };

    let members = options
        .iter()
        .map(|option| listed_entry(option.identifier.clone(), option.label.clone(), option.icon.clone().unwrap_or_default()))
        .collect();
    let values = AppWindowSnapshot::default()
        .with_text("flag_set.path", path)
        .with_control("flag_set.toggle", PropertyControl::Toggle)
        .with_list("flag_set.members", members);

    form_panel(SIDEBAR_PANELS_FORM, "flag_set", &values)
}

pub fn with_flag_set_rows(panels: Vec<PanelDefinition>, flag_set_paths: &[&str]) -> Vec<PanelDefinition> {
    mapped_definition_leaves(panels, &|leaf| {
        let toggles = match &leaf {
            PanelRow::Property { field: path, control, .. } if flag_set_paths.contains(&path.path()) => {
                member_toggles(path.path(), control).and_then(|panel| panel.body.into_iter().next())
            }
            _ => None,
        };

        Some(toggles.unwrap_or(leaf))
    })
}
