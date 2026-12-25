use crate::hit_path::region_event::RegionEvent;
use melyth_interface_draw::point_rect::RegionPoint;

#[derive(Clone, Debug, PartialEq)]
pub enum PopupEvent {
    Region(RegionEvent),
    KeyReleased { key: String },
    FrameTick,
}

impl PopupEvent {
    pub fn pointer_point(&self) -> Option<RegionPoint> {
        match self {
            Self::Region(
                RegionEvent::PointerMoved { point, .. }
                | RegionEvent::PointerPressed { point, .. }
                | RegionEvent::PointerReleased { point, .. }
                | RegionEvent::Scrolled { point, .. },
            ) => Some(*point),
            _ => None,
        }
    }

    pub fn is_press(&self) -> bool {
        matches!(self, Self::Region(RegionEvent::PointerPressed { .. }))
    }

    pub fn is_key_press(&self) -> bool {
        matches!(self, Self::Region(RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. }))
    }

    pub fn is_escape(&self) -> bool {
        matches!(self, Self::Region(RegionEvent::KeyPressed { key, .. }) if key == ESCAPE_KEY)
    }

    pub fn moved_by(&self, x_points: f32, y_points: f32) -> Self {
        let shift = |point: &RegionPoint| RegionPoint { x: point.x + x_points, y: point.y + y_points };

        match self {
            Self::Region(RegionEvent::PointerMoved { point, modifiers }) => {
                Self::Region(RegionEvent::PointerMoved { point: shift(point), modifiers: *modifiers })
            }
            Self::Region(RegionEvent::PointerPressed { point, button, modifiers, clicks }) => {
                Self::Region(RegionEvent::PointerPressed {
                    point: shift(point),
                    button: *button,
                    modifiers: *modifiers,
                    clicks: *clicks,
                })
            }
            Self::Region(RegionEvent::PointerReleased { point, button, modifiers }) => {
                Self::Region(RegionEvent::PointerReleased {
                    point: shift(point),
                    button: *button,
                    modifiers: *modifiers,
                })
            }
            Self::Region(RegionEvent::Scrolled { point, delta_x_points, delta_y_points }) => {
                Self::Region(RegionEvent::Scrolled {
                    point: shift(point),
                    delta_x_points: *delta_x_points,
                    delta_y_points: *delta_y_points,
                })
            }
            other => other.clone(),
        }
    }
}

pub const ESCAPE_KEY: &str = "escape";
pub const RETURN_KEY: &str = "return";
pub const UP_KEY: &str = "up";
pub const DOWN_KEY: &str = "down";
pub const LEFT_KEY: &str = "left";
pub const RIGHT_KEY: &str = "right";
pub const SPACE_KEY: &str = "space";
pub const DELETE_KEY: &str = "delete";
