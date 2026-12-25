use melyth_interface_draw::point_rect::RegionPoint;

pub const DEFAULT_MOUSE_DRAG_THRESHOLD_POINTS: f32 = 3.0;
pub const DEFAULT_TABLET_DRAG_THRESHOLD_POINTS: f32 = 10.0;
pub const DEFAULT_KEY_DRAG_THRESHOLD_POINTS: f32 = 30.0;
pub const DEFAULT_DOUBLE_CLICK_MILLISECONDS: u32 = 350;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PointerThresholds {
    pub mouse_drag_points: f32,
    pub tablet_drag_points: f32,
    pub key_drag_points: f32,
    pub double_click_milliseconds: u32,
}

impl Default for PointerThresholds {
    fn default() -> Self {
        Self {
            mouse_drag_points: DEFAULT_MOUSE_DRAG_THRESHOLD_POINTS,
            tablet_drag_points: DEFAULT_TABLET_DRAG_THRESHOLD_POINTS,
            key_drag_points: DEFAULT_KEY_DRAG_THRESHOLD_POINTS,
            double_click_milliseconds: DEFAULT_DOUBLE_CLICK_MILLISECONDS,
        }
    }
}

impl PointerThresholds {
    pub fn drags_on_either_axis(self, from: RegionPoint, to: RegionPoint) -> bool {
        (to.x - from.x).abs() > self.mouse_drag_points || (to.y - from.y).abs() > self.mouse_drag_points
    }

    pub fn travelled_past_drag(self, from: RegionPoint, to: RegionPoint) -> bool {
        (to.x - from.x).abs() + (to.y - from.y).abs() > self.mouse_drag_points
    }
}
