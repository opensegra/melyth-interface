use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::EDITOR_BORDER;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
pub const AREA_GAP_POINTS: f32 = 3.5;
pub const SCREEN_SIDE_MARGIN_POINTS: f32 = 2.0;
pub const SCREEN_TOP_MARGIN_POINTS: f32 = 0.5;
pub const AREA_TOP_INSET_POINTS: f32 = 0.75;
pub const EDGE_REACH_MARGIN_POINTS: f32 = 3.0;
pub const AREA_EDGE_REACH_POINTS: f32 = AREA_GAP_POINTS + EDGE_REACH_MARGIN_POINTS;
pub const SCREEN_GAP_COLOUR: Rgba = EDITOR_BORDER;
