use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const ADJOINING_POINTS: f32 = 1.0;
pub const ANCHOR_OVERLAP_POINTS: f32 = 1.0;
pub const POPUP_REGION_MARGIN_POINTS: f32 = 12.0;
const SHADOW_ALLOWANCE_UNIT_FACTOR: f32 = 0.2;
const MENU_PADDING_UNIT_FACTOR: f32 = 0.2;
const POPOVER_ARROW_UNIT_FACTOR: f32 = 0.5;
const ANCHOR_TRIM_UNIT_FACTOR: f32 = 0.5;
const ROUNDED_BOTTOM: RoundedCorners = RoundedCorners(RoundedCorners::BOTTOM_LEFT.0 | RoundedCorners::BOTTOM_RIGHT.0);
const ROUNDED_TOP: RoundedCorners = RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0);
const ROUNDED_LEFT: RoundedCorners = RoundedCorners(RoundedCorners::TOP_LEFT.0 | RoundedCorners::BOTTOM_LEFT.0);
const ROUNDED_RIGHT: RoundedCorners = RoundedCorners(RoundedCorners::TOP_RIGHT.0 | RoundedCorners::BOTTOM_RIGHT.0);

pub fn menu_back_corners(
    placement: PopupPlacement,
    anchor: PointRect,
    placed: PointRect,
    opened_as_submenu: bool,
) -> RoundedCorners {
    if opened_as_submenu || !placement.adjoins_its_anchor() {
        return RoundedCorners::ALL;
    }

    let shares_width = placed.x <= anchor.max_x() && anchor.x <= placed.max_x();

    if !shares_width {
        return RoundedCorners::ALL;
    }

    let along_y = if (placed.y - (anchor.max_y() - ANCHOR_OVERLAP_POINTS)).abs() <= ADJOINING_POINTS {
        ROUNDED_BOTTOM
    } else if (placed.max_y() - (anchor.y + ANCHOR_OVERLAP_POINTS)).abs() <= ADJOINING_POINTS {
        ROUNDED_TOP
    } else {
        return RoundedCorners::ALL;
    };

    RoundedCorners(along_y.0 | far_side_corners(anchor, placed).0)
}

fn far_side_corners(anchor: PointRect, placed: PointRect) -> RoundedCorners {
    if placed.width <= anchor.width + ADJOINING_POINTS {
        return RoundedCorners::NONE;
    }

    if (placed.x - anchor.x).abs() <= ADJOINING_POINTS {
        return ROUNDED_RIGHT;
    }

    if (placed.max_x() - anchor.max_x()).abs() <= ADJOINING_POINTS {
        return ROUNDED_LEFT;
    }

    RoundedCorners::ALL
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum PopupPlacement {
    #[default]
    CentredOnAnchor,
    BelowAnchor,
    CentredBelowAnchor,
    FirstRowOnAnchor,
    HangingFromAnchor,
    BesideAnchor,
}

impl PopupPlacement {
    pub fn adjoins_its_anchor(self) -> bool {
        matches!(self, Self::BelowAnchor | Self::CentredBelowAnchor)
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
pub struct SpecRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl SpecRect {
    pub fn point_rect(self) -> PointRect {
        PointRect::new(self.x, self.y, self.width, self.height)
    }

    pub fn is_valid_area(self) -> bool {
        [self.x, self.y, self.width, self.height].iter().all(|number| number.is_finite())
            && self.width > 0.0
            && self.height > 0.0
    }
}

pub fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + rect.width * 0.5, y: rect.y + rect.height * 0.5 }
}

pub fn shift_into_range(low: f32, high: f32, lowest: f32, highest: f32) -> f32 {
    if low < lowest {
        return lowest - low;
    }

    if high > highest {
        return (highest - high).max(lowest - low);
    }

    0.0
}

pub fn shadow_allowance_points() -> f32 {
    SHADOW_ALLOWANCE_UNIT_FACTOR * reference_scale_roots().widget_unit_points()
}

pub fn menu_padding_points() -> f32 {
    (MENU_PADDING_UNIT_FACTOR * reference_scale_roots().widget_unit_points()).floor()
}

pub fn popover_arrow_points() -> f32 {
    POPOVER_ARROW_UNIT_FACTOR * reference_scale_roots().widget_unit_points()
}

pub fn anchor_trim_limit_points() -> f32 {
    ANCHOR_TRIM_UNIT_FACTOR * reference_scale_roots().widget_unit_points()
}

pub fn popup_region_frame(rect: PointRect) -> PointRect {
    let roots = reference_scale_roots();
    let side_points = POPUP_REGION_MARGIN_POINTS * roots.ui_scale_factor;
    let top_points = roots.popup_top_margin_points();

    PointRect::new(
        rect.x - side_points,
        rect.y - top_points,
        rect.width + 2.0 * side_points,
        rect.height + top_points + side_points,
    )
}

pub fn trimmed_to_anchor_width(width_points: f32, anchor_width_points: f32) -> f32 {
    let wider_by_points = width_points - anchor_width_points;

    if wider_by_points >= 0.0 && wider_by_points < anchor_trim_limit_points() {
        return anchor_width_points;
    }

    width_points
}

pub fn opens_below_its_anchor(anchor: PointRect, height_points: f32, confine: PointRect) -> bool {
    let room_below_points = confine.max_y() - anchor.max_y();
    let room_above_points = anchor.y - confine.y;
    let wanted_points = height_points + shadow_allowance_points();
    let fits_below = room_below_points > wanted_points;
    let fits_above = room_above_points > wanted_points;

    if !fits_below && !fits_above {
        return room_below_points >= room_above_points;
    }

    fits_below
}

pub fn opens_right_of_its_anchor(anchor: PointRect, width_points: f32, confine: PointRect) -> bool {
    let wanted_points = width_points + shadow_allowance_points();
    let fits_right = anchor.max_x() + wanted_points < confine.max_x();
    let fits_left = anchor.x - wanted_points > confine.x;

    fits_right || !fits_left
}

pub fn allowed_area(confine: PointRect) -> PointRect {
    let roots = reference_scale_roots();
    let side_margin = roots.screen_margin_points();
    let top_margin = roots.popup_top_margin_points();

    let width = (confine.width - 2.0 * side_margin).max(0.0);
    let height = (confine.height - top_margin - side_margin).max(0.0);

    PointRect::new(confine.x + side_margin, confine.y + top_margin, width, height)
}

pub fn confined(rect: PointRect, confine: PointRect) -> PointRect {
    let allowed = allowed_area(confine);
    let shift_x = shift_into_range(rect.x, rect.max_x(), allowed.x, allowed.max_x());

    if rect.height >= allowed.height {
        return PointRect::new(rect.x + shift_x, allowed.y, rect.width, allowed.height);
    }

    let top = rect.y.max(allowed.y);
    let bottom = rect.max_y().min(allowed.max_y());

    PointRect::new(rect.x + shift_x, top, rect.width, (bottom - top).max(0.0))
}

pub fn place_popup(
    placement: PopupPlacement,
    anchor: PointRect,
    width_points: f32,
    height_points: f32,
    anchor_point_in_popup: RegionPoint,
    confine: PointRect,
) -> PointRect {
    let centre = centre_of(anchor);

    let wanted = match placement {
        PopupPlacement::CentredOnAnchor => {
            PointRect::new(centre.x - width_points * 0.5, centre.y - height_points * 0.5, width_points, height_points)
        }
        PopupPlacement::BelowAnchor => {
            let width = trimmed_to_anchor_width(width_points.max(anchor.width), anchor.width);

            PointRect::new(anchor.x, hanging_top(anchor, height_points, confine, 0.0), width, height_points)
        }
        PopupPlacement::CentredBelowAnchor => {
            let width = trimmed_to_anchor_width(width_points.max(anchor.width), anchor.width);
            let top = hanging_top(anchor, height_points, confine, popover_arrow_points());

            PointRect::new(centre.x - width * 0.5, top, width, height_points)
        }
        PopupPlacement::FirstRowOnAnchor => PointRect::new(
            centre.x - anchor_point_in_popup.x,
            centre.y - anchor_point_in_popup.y,
            width_points,
            height_points,
        ),
        PopupPlacement::HangingFromAnchor => {
            PointRect::new(centre.x - width_points * 0.5, centre.y, width_points, height_points)
        }
        PopupPlacement::BesideAnchor => {
            let width = trimmed_to_anchor_width(width_points, anchor.width);
            let left = if opens_right_of_its_anchor(anchor, width, confine) {
                anchor.max_x() - ANCHOR_OVERLAP_POINTS
            } else {
                anchor.x + ANCHOR_OVERLAP_POINTS - width
            };
            let padding_points = menu_padding_points();
            let top = if opens_below_its_anchor(anchor, height_points, confine) {
                anchor.y - padding_points
            } else {
                anchor.max_y() + padding_points - height_points
            };

            PointRect::new(left, top, width, height_points)
        }
    };

    confined(wanted, confine)
}

fn hanging_top(anchor: PointRect, height_points: f32, confine: PointRect, arrow_offset_points: f32) -> f32 {
    if opens_below_its_anchor(anchor, height_points, confine) {
        return anchor.max_y() - ANCHOR_OVERLAP_POINTS + arrow_offset_points;
    }

    anchor.y + ANCHOR_OVERLAP_POINTS - height_points - arrow_offset_points
}

pub fn union_of(first: PointRect, second: PointRect) -> PointRect {
    let left = first.x.min(second.x);
    let top = first.y.min(second.y);
    let right = first.max_x().max(second.max_x());
    let bottom = first.max_y().max(second.max_y());

    PointRect::new(left, top, right - left, bottom - top)
}

pub fn outset(rect: PointRect, by_points: f32) -> PointRect {
    PointRect::new(rect.x - by_points, rect.y - by_points, rect.width + 2.0 * by_points, rect.height + 2.0 * by_points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_s_adjoining_points_is_drawn() {
        assert_eq!(ADJOINING_POINTS, 1.0, "interface_widgets.cc:3416-3429 (one pixel of shared edge)");
    }
}
