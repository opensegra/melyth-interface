use melyth_foundation::raster::DisplayChannels;
use melyth_screen_values::node_editor_tools::NodeTool;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeAreaOptions {
    pub tool: NodeTool,
    pub snaps: bool,
    pub shows_overlays: bool,
    pub shows_annotations: bool,
    pub shows_wire_colours: bool,
    pub shows_context_path: bool,
    pub shows_reroute_labels: bool,
    pub shows_timings: bool,
    pub shows_named_attributes: bool,
    pub shows_previews: bool,
    pub previews_are_flat: bool,
    pub insert_offset_rightwards: bool,
    pub uses_insert_offset: bool,
    pub shows_backdrop: bool,
    pub backdrop_channels: DisplayChannels,
    pub backdrop_zoom: f32,
    pub backdrop_offset: [f32; 2],
    pub shows_gizmo: bool,
    pub shows_active_node_gizmo: bool,
    pub shows_menus: bool,
}

impl Default for NodeAreaOptions {
    fn default() -> Self {
        Self {
            tool: NodeTool::SelectBox,
            snaps: false,
            shows_overlays: true,
            shows_annotations: true,
            shows_wire_colours: true,
            shows_context_path: true,
            shows_reroute_labels: false,
            shows_timings: false,
            shows_named_attributes: false,
            shows_previews: true,
            previews_are_flat: true,
            insert_offset_rightwards: true,
            uses_insert_offset: true,
            shows_backdrop: false,
            backdrop_channels: DisplayChannels::ColorAlpha,
            backdrop_zoom: 1.0,
            backdrop_offset: [0.0, 0.0],
            shows_gizmo: true,
            shows_active_node_gizmo: true,
            shows_menus: true,
        }
    }
}
