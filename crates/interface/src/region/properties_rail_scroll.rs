use melyth_interface_draw::point_rect::PointRect;

use crate::region::navigation_chrome::{RailPlacement, RailSlot};

pub fn rail_hidden_points(placement: &RailPlacement, rail: PointRect) -> f32 {
    let Some(last) = placement.slots.last() else { return 0.0 };

    let content_height_points = last.rect.max_y() - rail.y;

    (content_height_points - rail.height).max(0.0)
}

pub fn rail_scrolled_to(placement: &RailPlacement, offset_points: f32) -> RailPlacement {
    if offset_points.abs() < 0.01 {
        return placement.clone();
    }

    let slots = placement
        .slots
        .iter()
        .map(|slot| RailSlot {
            tab_id: slot.tab_id.clone(),
            rect: PointRect::new(slot.rect.x, slot.rect.y - offset_points, slot.rect.width, slot.rect.height),
        })
        .collect();

    RailPlacement { slots, icon_side_points: placement.icon_side_points }
}

#[cfg(test)]
mod tests {
    use crate::layout::header_strip::scrolled_by;

    use crate::region::properties_navigation::{NavigationTab, PropertiesNavigation};

    use super::*;
    use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

    fn tab(id: &str) -> NavigationTab {
        NavigationTab {
            tab: PropertiesTab::of_id(id).unwrap_or(PropertiesTab::Tool),
            id: id.to_owned(),
            title: id.to_owned(),
            icon: format!("{}_ICON", id.to_uppercase()),
            dimmed: false,
            crumbs: Vec::new(),
        }
    }

    fn navigation() -> PropertiesNavigation {
        PropertiesNavigation {
            groups: vec![vec![tab("tool")], (0..13).map(|index| tab(&format!("tab{index}"))).collect()]
                .into_iter()
                .map(Into::into)
                .collect(),
            rail_width_points: 40.0,
            context_height_points: 0.0,
            rail_on_right: false,
        }
    }

    fn placement_in(rail: PointRect) -> RailPlacement {
        RailPlacement::of(&navigation(), rail, 20.0)
    }

    #[test]
    fn a_rail_shorter_than_its_tabs_hides_the_rest() {
        let rail = PointRect::new(0.0, 26.0, 40.0, 200.0);
        let placement = placement_in(rail);
        let hidden = rail_hidden_points(&placement, rail);

        assert_eq!(placement.slots.len(), 14);
        assert!(hidden > 0.0, "fourteen tabs of 28 points do not fit 200 points");
        assert_eq!(hidden, placement.slots[13].rect.max_y() - rail.y - rail.height);
    }

    #[test]
    fn a_rail_with_room_for_every_tab_hides_nothing() {
        let rail = PointRect::new(0.0, 26.0, 40.0, 900.0);
        let placement = placement_in(rail);

        assert_eq!(rail_hidden_points(&placement, rail), 0.0);
        assert_eq!(rail_hidden_points(&RailPlacement::default(), rail), 0.0);
    }

    #[test]
    fn scrolling_the_rail_lifts_every_tab_and_clamps_at_both_ends() {
        let rail = PointRect::new(0.0, 26.0, 40.0, 200.0);
        let placement = placement_in(rail);
        let hidden = rail_hidden_points(&placement, rail);

        let lifted = rail_scrolled_to(&placement, scrolled_by(0.0, 40.0, hidden));

        assert_eq!(lifted.slots[0].rect.y, placement.slots[0].rect.y - 40.0);
        assert_eq!(lifted.slots[13].rect.y, placement.slots[13].rect.y - 40.0);
        assert_eq!(lifted.slots[0].rect.x, placement.slots[0].rect.x);
        assert_eq!(scrolled_by(0.0, -40.0, hidden), 0.0);
        assert_eq!(scrolled_by(hidden, 400.0, hidden), hidden);

        let furthest = rail_scrolled_to(&placement, hidden);

        assert_eq!(furthest.slots[13].rect.max_y(), rail.max_y());
    }
}
