use melyth_action_values::grease_pencil::tool::uv::UvToolSettings;
use melyth_screen_values::image_view_geometry::uv_snapping::{UvSnapSettings, UvSnapping};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(rename_all = "snake_case")]
pub struct UVSnapping {
    pub settings: UvToolSettings,
    pub affects_move: bool,
    pub affects_rotate: bool,
    pub affects_scale: bool,
    pub uv_per_pixel: f64,
    pub holds_control: bool,
    pub holds_shift: bool,
}

impl UVSnapping {
    pub const GRID_DIMENSION: f64 = 8.0;
    pub const GRID_STEP_COUNT: i32 = 8;

    fn snapping(&self) -> UvSnapping {
        let settings = &self.settings;

        UvSnapping {
            settings: UvSnapSettings {
                use_snap: settings.use_snap,
                snap_increment: settings.snap_increment,
                snap_grid: settings.snap_grid,
                snap_vertex: settings.snap_vertex,
                rotation_increment_degrees: settings.snap_rotation_increment_degrees,
                rotation_precision_degrees: settings.snap_rotation_precision_degrees,
                affects_move: self.affects_move,
                affects_rotate: self.affects_rotate,
                affects_scale: self.affects_scale,
            },
            uv_per_pixel: self.uv_per_pixel,
            holds_control: self.holds_control,
            holds_shift: self.holds_shift,
        }
    }

    pub fn is_on(&self) -> bool {
        self.snapping().is_on()
    }

    pub fn increment(&self) -> f64 {
        self.snapping().increment()
    }

    pub fn snapped_move(&self, raw: [f64; 2], origin: [f64; 2], nearest_vertex: Option<[f64; 2]>) -> [f64; 2] {
        self.snapping().snapped_move(raw, origin, nearest_vertex)
    }

    pub fn snapped_rotation(&self, raw_radians: f64) -> f64 {
        self.snapping().snapped_rotation(raw_radians)
    }

    pub fn snapped_scale(&self, raw: f64) -> f64 {
        self.snapping().snapped_scale(raw)
    }
}
