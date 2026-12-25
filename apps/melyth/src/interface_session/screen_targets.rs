use super::*;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::screen::screen_reply::ScreenRoute;

impl InterfaceSession {
    pub fn control_places(&self) -> Vec<(String, PointRect)> {
        self.entry
            .screen
            .every_shown_area()
            .flat_map(|area| area.targets())
            .map(|target| (target.control_id.clone(), target.rect))
            .collect()
    }

    pub fn control_at_point(&self, event: &RegionEvent) -> Option<String> {
        match event {
            RegionEvent::PointerPressed { point, .. } => self.control_at(*point),
            _ => None,
        }
    }

    pub fn control_at(&self, point: RegionPoint) -> Option<String> {
        self.entry
            .screen
            .every_shown_area()
            .flat_map(|area| area.targets())
            .find(|target| target.rect.contains(point))
            .map(|target| target.control_id.clone())
    }

    pub fn routed(&self, event: &RegionEvent) -> Option<ScreenRoute> {
        self.entry.screen.route_of(event)
    }

    pub fn screen_targets(&self) -> Vec<(i64, HitTarget)> {
        self.entry
            .screen
            .every_shown_area()
            .flat_map(|area| area.targets().into_iter().map(move |target| (area.id, target)))
            .collect()
    }

    pub fn popup_targets(&mut self) -> Vec<HitTarget> {
        self.popups.targets(&mut self.atlas).into_iter().map(|(_, target)| target).collect()
    }
}
