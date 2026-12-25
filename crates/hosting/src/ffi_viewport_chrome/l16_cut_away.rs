use glam::Vec3;
use melyth_engine_session::l16_tool_reads::CutAwaySource;
use melyth_interface::view_state::l16_tools_host_state::L16ToolsHostState;
use melyth_screen_values::l16_ui_tools::{CutAwayAxis, CutAwayView};

use crate::ffi_host::melyth_engine::MelythEngine;

const DEPTH_STEPS: f64 = 8.0;

pub fn shown_cut_away(
    melyth: &mut MelythEngine,
    state: &mut L16ToolsHostState,
    axis: CutAwayAxis,
    depth_eighths: u8,
) -> bool {
    let Some(cut) = melyth.engine.active_volume_cut_away(axis.index(), f64::from(depth_eighths) / DEPTH_STEPS) else {
        return false;
    };

    state.cut_away_segments = cut.world_segments;
    state.cut_away_source = Some(cut.source);
    state.view.cut_away =
        Some(CutAwayView { axis, depth_eighths, cut_tetrahedra: cut.cut_tetrahedra, over_budget: cut.over_budget });

    true
}

pub fn hidden_cut_away(state: &mut L16ToolsHostState) -> bool {
    state.cut_away_segments.clear();
    state.cut_away_source = None;
    state.view.cut_away = None;
    state.view.cut_away_lines.clear();

    true
}

pub fn cut_away_is_stale(melyth: &MelythEngine, source: CutAwaySource) -> bool {
    melyth.engine.active_cut_away_source() != Some(source)
}

pub fn projected_cut_away_lines(
    melyth: &MelythEngine,
    bound_view: Option<u32>,
    segments: &[[[f32; 3]; 2]],
) -> Vec<[f32; 4]> {
    let Some(shown) = bound_view.and_then(|view| melyth.views.get(&view)).filter(|_| !segments.is_empty()) else {
        return Vec::new();
    };

    let projection = shown.view_projection();
    let points_per_pixel = 1.0 / shown.pixels_per_point.max(1.0);

    segments
        .iter()
        .filter_map(|[from, to]| {
            let from = projection.screen_point_of(Vec3::from(*from))? * points_per_pixel;
            let to = projection.screen_point_of(Vec3::from(*to))? * points_per_pixel;

            Some([from.x, from.y, to.x, to.y])
        })
        .collect()
}
