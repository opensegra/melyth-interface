use melyth_foundation::interface_draw_list::rgba::Rgba;

use melyth_connection_values::joint_side::JointSide;

pub const TRANSPARENT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
pub const WHITE: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
pub const CANVAS: Rgba = Rgba::new(0.114, 0.114, 0.114, 1.0);
pub const ACCENT: Rgba = Rgba::new(0.0, 0.478, 1.0, 1.0);
pub const TRACE: Rgba = Rgba::new(0.94, 0.48, 0.66, 1.0);
pub const LASSO_ADD: Rgba = Rgba::new(0.204, 0.78, 0.349, 1.0);
pub const LASSO_SUBTRACT: Rgba = Rgba::new(1.0, 0.231, 0.188, 1.0);
pub const SECONDARY_LABEL: Rgba = Rgba::new(0.6, 0.6, 0.6, 1.0);
pub const SHADOW: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.45);
pub const LABEL_BACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.7);
pub const GRID_MINOR: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.18);
pub const GRID_MAJOR: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.4);
pub const GRID_ORIGIN: Rgba = Rgba::new(0.0, 0.478, 1.0, 0.8);
pub const GRID_LABEL: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.85);
pub const GRID_LABEL_BACK: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.55);
pub const OTHER_OUTLINE: Rgba = Rgba::new(1.0, 1.0, 1.0, 0.55);
pub const HEADER_EDGE: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.25);
pub const TEXT_DIMMED: Rgba = Rgba::new(0.55, 0.55, 0.55, 1.0);
pub const TEXT_STRONG: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
pub const UNPLACED_JOINT: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.55);
pub const PLACED_JOINT_RING: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.6);
pub const SUGGESTED_WIDTH: Rgba = Rgba::new(0.0, 0.478, 1.0, 0.45);
pub const LOUPE_BACK: Rgba = Rgba::new(0.08, 0.08, 0.08, 1.0);

pub fn joint_colour(side: JointSide) -> Rgba {
    match side {
        JointSide::Centre => WHITE,
        JointSide::Left => Rgba::new(0.0, 0.478, 1.0, 1.0),
        JointSide::Right => Rgba::new(1.0, 0.584, 0.0, 1.0),
    }
}

pub fn with_alpha(colour: Rgba, alpha: f32) -> Rgba {
    Rgba::new(colour.red, colour.green, colour.blue, colour.alpha * alpha)
}
