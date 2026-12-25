use crate::hit_path::hit_list::{HitTarget, WidgetKind};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SAFETY_POINTS: f32 = 4.0;
const LABEL_SAFETY_POINTS: f32 = 4.0;
const ARROW_SAFETY_POINTS: f32 = 8.0;
const ICON_SAFETY_POINTS: f32 = 16.0;
const FAR_APART_POINTS: f32 = 24.0;
const WIDEST_SWITCHING_MENU_POINTS: f32 = 600.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuOpening {
    Downwards,
    Sideways,
}

#[derive(Clone, Copy, Debug)]
pub struct OpenMenu {
    pub anchor: PointRect,
    pub width_points: f32,
    pub opening: MenuOpening,
}

pub fn switches_menu(open: &OpenMenu, hovered: &HitTarget, drawn: &[DrawItem], pointer: RegionPoint) -> bool {
    if hovered.rect == open.anchor || !hovered.enabled || hovered.kind != WidgetKind::Menu {
        return false;
    }

    if open.opening == MenuOpening::Sideways {
        return overlaps_x(open.anchor, hovered.rect);
    }

    if open.width_points > WIDEST_SWITCHING_MENU_POINTS || !overlaps_y(open.anchor, hovered.rect) {
        return false;
    }

    let mut safety = SAFETY_POINTS;
    let labelled = draws_text(drawn, hovered.rect);

    if labelled {
        safety += LABEL_SAFETY_POINTS;
    }

    let (left, right) = if hovered.rect.x < open.anchor.x {
        if open.anchor.x - hovered.rect.max_x() > FAR_APART_POINTS {
            return true;
        }

        (hovered.rect.max_x() - (safety + ARROW_SAFETY_POINTS), open.anchor.max_x())
    } else {
        if hovered.rect.x - open.anchor.max_x() > FAR_APART_POINTS {
            return true;
        }

        if labelled && draws_icon(drawn, hovered.rect) {
            safety += ICON_SAFETY_POINTS;
        }

        (open.anchor.x, hovered.rect.x + safety)
    };

    pointer.x < left || pointer.x > right
}

fn overlaps_x(one: PointRect, other: PointRect) -> bool {
    one.x < other.max_x() && other.x < one.max_x()
}

fn overlaps_y(one: PointRect, other: PointRect) -> bool {
    one.y < other.max_y() && other.y < one.max_y()
}

fn draws_text(drawn: &[DrawItem], within: PointRect) -> bool {
    drawn.iter().any(|painted| match painted {
        DrawItem::Text(run) => within.contains(run.baseline_origin),
        DrawItem::StyledText(styled) => within.contains(styled.run.baseline_origin),
        _ => false,
    })
}

fn draws_icon(drawn: &[DrawItem], within: PointRect) -> bool {
    drawn.iter().any(|painted| match painted {
        DrawItem::Icon(mark) => within.contains(RegionPoint { x: mark.rect.x, y: mark.rect.y }),
        _ => false,
    })
}
