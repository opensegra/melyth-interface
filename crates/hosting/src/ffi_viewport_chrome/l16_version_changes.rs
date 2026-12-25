use glam::Vec3;
use melyth_action_values::document::version_change_detail::VersionChangeDetail;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;

use crate::ffi_host::melyth_engine::MelythEngine;

pub fn shown_version_changes(
    melyth: &mut MelythEngine,
    state: &mut L16ToolsHostState,
    detail: VersionChangeDetail,
) -> bool {
    let Some(shown) = melyth.engine.version_changes(detail) else { return false };

    state.version_change_regions = shown.regions;
    state.view.version_changes = shown.rows;

    true
}

pub fn hidden_version_changes(state: &mut L16ToolsHostState) -> bool {
    state.version_change_regions.clear();
    state.view.version_changes.clear();
    state.view.version_change_boxes.clear();

    true
}

pub fn projected_version_change_boxes(
    melyth: &MelythEngine,
    bound_view: Option<u32>,
    regions: &[([f32; 3], [f32; 3])],
) -> Vec<[f32; 4]> {
    let Some(shown) = bound_view.and_then(|view| melyth.views.get(&view)) else { return Vec::new() };

    let projection = shown.view_projection();
    let points_per_pixel = 1.0 / shown.pixels_per_point.max(1.0);

    regions
        .iter()
        .filter_map(|(low, high)| {
            let corners = (0..8).map(|corner: u8| {
                Vec3::new(
                    if corner & 1 == 0 { low[0] } else { high[0] },
                    if corner & 2 == 0 { low[1] } else { high[1] },
                    if corner & 4 == 0 { low[2] } else { high[2] },
                )
            });
            let screen: Vec<_> = corners.filter_map(|corner| projection.screen_point_of(corner)).collect();
            let first = *screen.first()?;
            let (near, far) =
                screen.iter().fold((first, first), |(near, far), point| (near.min(*point), far.max(*point)));

            Some([
                near.x * points_per_pixel,
                near.y * points_per_pixel,
                far.x * points_per_pixel,
                far.y * points_per_pixel,
            ])
        })
        .collect()
}
