use glam::{Mat4, Vec3};
use melyth_engine::tetrahedral_meshing::volume_cut_away::{
    CUT_AWAY_SEGMENT_BUDGET, CutAwayPlane, cut_away_of, offset_at_depth_metres,
};
use melyth_interface::view_state::l16_tools_host_state::{CutAwaySource, L16ToolsHostState};
use melyth_screen_values::l16_ui_tools::{CutAwayAxis, CutAwayView};

use crate::ffi_host::melyth_engine::MelythEngine;

const DEPTH_STEPS: f64 = 8.0;

pub fn shown_cut_away(
    melyth: &mut MelythEngine,
    state: &mut L16ToolsHostState,
    axis: CutAwayAxis,
    depth_eighths: u8,
) -> bool {
    let Some(part) = melyth.engine.project().selection().active else { return false };
    let Some(mesh) = melyth.engine.project().mesh_of(part) else { return false };
    let Some(volume) = mesh.volume_mesh.as_ref() else { return false };
    let Some(offset_metres) =
        offset_at_depth_metres(&volume.positions, axis.index(), f64::from(depth_eighths) / DEPTH_STEPS)
    else {
        return false;
    };

    let plane = CutAwayPlane { axis: axis.index(), offset_metres };
    let cut = cut_away_of(&volume.positions, &volume.tetrahedra, plane, CUT_AWAY_SEGMENT_BUDGET);
    let source = CutAwaySource { part, surface_key: volume.surface_key, tetrahedra: volume.tetrahedron_count() };
    let applied = mesh.data_transform.map_or(Mat4::IDENTITY, |columns| Mat4::from_cols_array(&columns));

    melyth.engine.refresh_solved_meshes();

    let Some(world) =
        melyth.engine.published_snapshot().evaluated_outputs.solved_facts.world_matrix(part).map(|placed| placed * applied)
    else {
        return false;
    };

    let world_point = |point: [f64; 3]| world.transform_point3(Vec3::from(point.map(|axis| axis as f32))).to_array();

    state.cut_away_segments = cut.segments.iter().map(|[from, to]| [world_point(*from), world_point(*to)]).collect();
    state.cut_away_source = Some(source);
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
    let project = melyth.engine.project();
    let current = project.mesh_of(source.part).and_then(|mesh| mesh.volume_mesh.as_ref());

    project.selection().active != Some(source.part)
        || current.is_none_or(|volume| {
            volume.surface_key != source.surface_key || volume.tetrahedron_count() != source.tetrahedra
        })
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
