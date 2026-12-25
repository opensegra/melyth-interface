use super::twin_digest_replies::{AreaRegions, RegionReading};
use melyth_hosting::part_hosts::viewport_host::viewport_chrome_of;
use melyth_interface::layout::region_frame::{PlacedRegion, RegionPixelRect, RegionType};
use melyth_interface::layout::toolbar_width_rule::toolbar_arrangement_of;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::viewport_chrome::sidebar_tab::SidebarTab;

use super::InterfaceSession;
use super::twin_digest::{pixel_rect, reference_types_of};
use melyth_interface_draw::point_rect::PointRect;

fn window_rect(pixels: RegionPixelRect, window_height_pixels: i32) -> [i32; 4] {
    [pixels.x_min, window_height_pixels + pixels.y_min, pixels.width() + 1, pixels.height() + 1]
}

fn inside(rect: [i32; 4], outer: [i32; 4]) -> bool {
    rect[2] > 0
        && outer[2] > 0
        && rect[0] >= outer[0]
        && rect[1] >= outer[1]
        && rect[0] + rect[2] <= outer[0] + outer[2]
        && rect[1] + rect[3] <= outer[1] + outer[3]
}

fn shown_rect(placed: &PlacedRegion, window_height_pixels: i32) -> [i32; 4] {
    match placed.rect {
        Some(_) => window_rect(placed.pixels, window_height_pixels),
        None => [0, 0, 0, 0],
    }
}

fn region_reading(
    area: &ScreenArea,
    placed: &PlacedRegion,
    main: [i32; 4],
    window_height_pixels: i32,
    pixels_per_point: f32,
) -> RegionReading {
    let rect = shown_rect(placed, window_height_pixels);
    let hidden = placed.rect.is_none();
    let mut reading = RegionReading {
        kind: placed.region.reference_name(),
        alignment: placed.alignment.reference_name(),
        rect,
        hidden,
        overlap: placed.region != RegionType::Window && inside(rect, main),
        tabs: None,
        active_tab: None,
        columns: None,
        labelled: None,
    };

    match (viewport_chrome_of(area), placed.region) {
        (Some(chrome), RegionType::Ui) if !hidden => {
            let mut tabs: Vec<&str> = SidebarTab::ALL.iter().map(|tab| tab.title()).collect();

            tabs.sort_unstable();
            reading.tabs = Some(tabs);
            reading.active_tab = Some(chrome.sidebar_tab().title());
        }
        (Some(_), RegionType::Tools) if !hidden => {
            let width_points = (placed.pixels.width() + 1) as f32 / pixels_per_point;
            let arrangement = toolbar_arrangement_of(width_points);

            reading.columns = Some(arrangement.columns);
            reading.labelled = Some(arrangement.labelled);
        }
        _ => {}
    }

    reading
}

impl InterfaceSession {
    pub(super) fn reference_regions(&self, window_height_points: f32, pixels_per_point: f32) -> Vec<AreaRegions> {
        let window_height_pixels = (window_height_points * pixels_per_point).round() as i32;

        self.entry
            .screen
            .every_shown_area()
            .filter(|area| !area.region().family().belongs_to_window())
            .map(|area| {
                let (space, ui_type) = reference_types_of(&area.editor);
                let flipped = PointRect::new(
                    area.frame.x,
                    window_height_points - area.frame.max_y(),
                    area.frame.width,
                    area.frame.height,
                );
                let placed = area.placed_regions();
                let main = placed
                    .iter()
                    .find(|shown| shown.region == RegionType::Window)
                    .map_or([0, 0, 0, 0], |shown| shown_rect(shown, window_height_pixels));
                let regions = placed
                    .iter()
                    .map(|shown| region_reading(area, shown, main, window_height_pixels, pixels_per_point))
                    .collect();

                AreaRegions { space, ui_type, rect: pixel_rect(flipped, pixels_per_point), regions }
            })
            .collect()
    }
}
