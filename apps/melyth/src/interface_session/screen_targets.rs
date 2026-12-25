use super::*;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::screen::accessible_controls::{AccessibleControl, accessible_controls};
use melyth_interface::screen::screen_reply::ScreenRoute;
use melyth_interface::screen::spoken_scene::{SpokenScene, spoken_scene_of};

const POPUP_AREA: i64 = -1;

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

    pub fn spoken_scene(&mut self) -> SpokenScene {
        spoken_scene_of(&*self.melyth.engine.published_snapshot())
    }

    pub fn accessible_controls(&mut self, scene: &str) -> Vec<AccessibleControl> {
        let popups = self.popup_targets();
        let shown = self.screen_targets();
        let listed = popups
            .iter()
            .map(|target| (POPUP_AREA, target))
            .chain(shown.iter().map(|(area, target)| (*area, target)));
        let mut controls = accessible_controls(listed);

        controls.extend(
            self.viewport_areas().into_iter().map(|(area, rect)| AccessibleControl::of_viewport(area, rect, scene)),
        );

        controls
    }

    pub fn popup_targets(&mut self) -> Vec<HitTarget> {
        self.popups.targets(&mut self.atlas).into_iter().map(|(_, target)| target).collect()
    }
}
