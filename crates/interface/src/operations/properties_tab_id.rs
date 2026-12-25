use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
const TAB_CONTROL_PREFIX: &str = "tab.";

pub fn tab_control_id(tab_id: &str) -> String {
    format!("{TAB_CONTROL_PREFIX}{tab_id}")
}

pub fn parse_properties_tab(control_id: &str) -> Option<PropertiesTab> {
    control_id.strip_prefix(TAB_CONTROL_PREFIX).and_then(PropertiesTab::of_id)
}
