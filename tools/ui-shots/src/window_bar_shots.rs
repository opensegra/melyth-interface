use std::collections::BTreeMap;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::window_bars::status_bar_region::StatusBarRegion;
use melyth_interface::window_bars::workspace_sidebar_region::WorkspaceSidebarRegion;

use crate::interface_shot::{BAR_HEIGHT, InterfaceShot};
use crate::shot_scene::{status_bar, workspace_sidebar};

pub const WORKSPACE_SIDEBAR: &str = "workspace-sidebar";
pub const STATUS_BAR: &str = "status-bar";

const SIDEBAR_WIDTH_POINTS: f32 = 220.0;
const SIDEBAR_HEIGHT_POINTS: f32 = 620.0;
const STATUS_BAR_WIDTH_POINTS: f32 = 1280.0;
const PIXELS_PER_POINT: f32 = 2.0;

pub fn compose_workspace_sidebar_shot(glyphs: &mut GlyphAtlas) -> InterfaceShot {
    let mut region = WorkspaceSidebarRegion::new();
    let view =
        RegionView { width_points: SIDEBAR_WIDTH_POINTS, height_points: SIDEBAR_HEIGHT_POINTS, scroll_y_points: 0.0 };

    region.adopt(workspace_sidebar());
    region.respond(&RegionEvent::Resized {
        width_points: view.width_points,
        height_points: view.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });

    let draw = region.laid_out(&view, glyphs).draw.clone();

    InterfaceShot {
        name: WORKSPACE_SIDEBAR,
        draw,
        width_points: view.width_points,
        height_points: view.height_points,
        shown_height_points: view.height_points,
        note: format!(
            "WorkspaceSidebarRegion at {}x{} points, with the listed workspaces and the Melyth section",
            view.width_points, view.height_points
        ),
        measures: BTreeMap::new(),
        words: BTreeMap::new(),
    }
}

pub fn compose_status_bar_shot(glyphs: &mut GlyphAtlas) -> InterfaceShot {
    let mut region = StatusBarRegion::new();

    region.adopt(status_bar());

    let view = RegionView {
        width_points: STATUS_BAR_WIDTH_POINTS,
        height_points: region.preferred_size_points(),
        scroll_y_points: 0.0,
    };
    let draw = region.laid_out(&view, glyphs).draw.clone();

    InterfaceShot {
        name: STATUS_BAR,
        draw,
        width_points: view.width_points,
        height_points: view.height_points,
        shown_height_points: view.height_points,
        note: format!(
            "StatusBarRegion at {}x{} points, with the viewport hints, the scene statistics and the version",
            view.width_points, view.height_points
        ),
        measures: BTreeMap::from([(BAR_HEIGHT, view.height_points)]),
        words: BTreeMap::new(),
    }
}
