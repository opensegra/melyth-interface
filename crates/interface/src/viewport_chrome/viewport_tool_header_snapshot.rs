use melyth_action_values::sculpt_paint::brush::common_choices::BrushCurvesSculptBrushType;
use melyth_interface_draw::layout_tree::PropertyControl;

#[derive(Clone, Debug, PartialEq)]
pub struct LiveHeaderRow {
    pub label: String,
    pub path: String,
    pub control: PropertyControl,
    pub icon: Option<String>,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolHeaderFacts {
    pub kinds: Vec<String>,
    pub live_rows: Vec<LiveHeaderRow>,
    pub curves_brush_type: Option<BrushCurvesSculptBrushType>,
    pub bevel_profile: Option<crate::viewport_chrome::bevel_profile::ProfileCurveFacts>,
    pub stroke_brush_type: Option<String>,
    pub brush_name: Option<String>,
    pub dynamic_topology: Option<bool>,
}
