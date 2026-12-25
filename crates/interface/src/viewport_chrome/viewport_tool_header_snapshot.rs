use melyth_interface_draw::layout_tree::PropertyControl;

#[derive(Clone, Debug, PartialEq)]
pub struct LiveHeaderRow {
    pub label: String,
    pub path: String,
    pub control: PropertyControl,
    pub icon: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolHeaderFacts {
    pub kinds: Vec<String>,
    pub live_rows: Vec<LiveHeaderRow>,
    pub bevel_profile: Option<crate::viewport_chrome::bevel_profile::ProfileCurveFacts>,
    pub brush_name: Option<String>,
    pub dynamic_topology: Option<bool>,
}
