use glam::{Vec2, Vec3};
use melyth_action_values::operator_connection::OperatorId;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::size_edit_frame::SizeEditFrame;
use melyth_engine_session::view_projection::ViewProjection;
use melyth_render::renderer_core_viewport_new::renderer::{MarkerShape, ScreenMarker, ToolOverlay};
use melyth_render::view_engine_session::ViewEngineSession;
use melyth_render_core::gpu_core::vertex_layouts::LineVertex;

use crate::ffi_view::view::view_core::View;
use crate::size_edit::{DottedBrush, SizeEdit, SizeEditStart, framed_size};

const DOT_RADIUS_POINTS: f32 = 1.5;
const DOT_GREY: f32 = 0.9;
const DOT_LIFT_METRES: f32 = 0.0001;
const MOST_DOTS_FROM_CENTRE: f32 = 64.0;
const FADING_PIXELS: f32 = 20.0;
const RING_COLOR: [f32; 4] = [1.0, 1.0, 1.0, 0.9];
const PREVIEW_GREY: f32 = 0.9;
const OUTLINE_ALPHA: f32 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DottedSurface {
    brush: DottedBrush,
    point: Vec3,
    normal: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OpenSizeEdit {
    pub edit: SizeEdit,
    pub dotted_surface: Option<DottedSurface>,
    pub frame: Option<SizeEditFrame>,
}

fn dotted_surface_of(brush: DottedBrush, (world_point, world_normal): (Vec3, Vec3)) -> DottedSurface {
    let point = brush.curves_to_world.inverse().transform_point3(world_point);
    let normal = brush.curves_to_world.transpose().transform_vector3(world_normal).normalize_or_zero();

    DottedSurface { brush, point, normal }
}

fn dot_alpha(pixels_from_centre: f32, radius_pixels: f32) -> f32 {
    (1.0 - (pixels_from_centre - (radius_pixels - FADING_PIXELS)) / FADING_PIXELS).clamp(0.0, 1.0)
}

fn surface_dots(surface: &DottedSurface, spacing: f32, view: &ViewProjection) -> Vec<ScreenMarker> {
    let DottedSurface { brush, point, normal } = *surface;
    let to_world = |curves_point: Vec3| brush.curves_to_world.transform_point3(curves_point);
    let pixel_of = |curves_point: Vec3| view.screen_point_of(to_world(curves_point));
    let across = normal.cross(Vec3::Z).try_normalize().unwrap_or_else(|| normal.cross(Vec3::Y).normalize_or_zero());
    let along = normal.cross(across).normalize_or_zero();
    let Some(centre) = pixel_of(point) else { return Vec::new() };

    let nearest_pixels = [across, along, -across, -along]
        .into_iter()
        .filter_map(|direction| pixel_of(point + direction * spacing))
        .map(|pixel| pixel.distance(centre))
        .fold(f32::INFINITY, f32::min);
    let reach = (brush.radius_pixels * 2.0 / nearest_pixels.max(f32::EPSILON)).min(MOST_DOTS_FROM_CENTRE) as i32;

    (-reach..=reach)
        .flat_map(|column| (-reach..=reach).map(move |row| (column as f32, row as f32)))
        .filter_map(|(column, row)| {
            let dot = point + normal * DOT_LIFT_METRES + (across * column + along * row) * spacing;
            let alpha = dot_alpha(pixel_of(dot)?.distance(centre), brush.radius_pixels);

            (alpha > 0.0).then(|| ScreenMarker {
                center: to_world(dot),
                radius_points: DOT_RADIUS_POINTS,
                shape: MarkerShape::Dot,
                color: [DOT_GREY, DOT_GREY, DOT_GREY, alpha],
            })
        })
        .collect()
}

fn preview_vertices(lines: &[(Vec3, Vec3)], alpha: f32) -> impl Iterator<Item = LineVertex> + '_ {
    let color = [PREVIEW_GREY, PREVIEW_GREY, PREVIEW_GREY, alpha];

    lines.iter().flat_map(move |(start, end)| [LineVertex::new(*start, color), LineVertex::new(*end, color)])
}

fn frame_overlay(frame: &SizeEditFrame, chosen: f32) -> ToolOverlay {
    let preview = frame.preview(chosen);
    let front_lines = preview_vertices(&preview.outline, OUTLINE_ALPHA)
        .chain(preview_vertices(&preview.grid, preview.grid_alpha))
        .collect();

    ToolOverlay { front_lines, ..ToolOverlay::default() }
}

impl View {
    pub fn size_edit_frame(
        &self,
        session: &mut dyn ViewEngineSession,
        operator: OperatorId,
        pixel: Vec2,
    ) -> Option<SizeEditFrame> {
        session.size_edit_frame(self.view_projection(), framed_size(operator)?, (pixel, self.pixels_per_point))
    }

    pub fn begin_size_edit(
        &mut self,
        session: &mut dyn ViewEngineSession,
        (start, frame): (SizeEditStart, Option<SizeEditFrame>),
        pixel: Vec2,
    ) -> bool {
        self.sync(session);

        let dotted_surface = match start.dotted_brush {
            Some(brush) => {
                let (origin, direction) = self.view_projection().pixel_ray(pixel);
                let Some(hit) = session.surface_hit_and_normal(origin, direction) else { return false };

                Some(dotted_surface_of(brush, hit))
            }
            None => None,
        };

        let edit = SizeEdit::started(start, f64::from(pixel.x));

        self.size_edit = Some(OpenSizeEdit { edit, dotted_surface, frame });

        true
    }

    pub fn follow_size_edit(
        &mut self,
        session: &mut dyn ViewEngineSession,
        pixel: Vec2,
        (slow, sampling): (bool, bool),
    ) {
        let projection = self.view_projection();
        let Some(open) = self.size_edit.as_mut() else { return };

        if !(sampling && open.edit.samples_with_control()) {
            open.edit.move_to(f64::from(pixel.x), slow);

            return;
        }

        let sampled = open.frame.and_then(|frame| frame.sampled_detail(session.average_edge_at(projection, pixel)?));

        if let Some(detail) = sampled {
            open.edit.take_size(f64::from(detail));
        }
    }

    pub fn cancel_size_edit(&mut self) {
        self.size_edit = None;
    }

    pub fn confirm_size_edit(&mut self, session: &mut dyn ViewEngineSession) -> Result<bool, EngineSessionError> {
        let Some(open) = self.size_edit.take() else { return Ok(false) };

        let operator = open.edit.operator();

        match session.perform_sampled_operation(operator, open.edit.committed_action()) {
            Some(performed) => performed.map(|_| true),
            None => Ok(false),
        }
    }

    pub fn size_edit_overlay(&self, view: &ViewProjection) -> Option<ToolOverlay> {
        let open = self.size_edit.as_ref()?;

        if let Some(frame) = &open.frame {
            return Some(frame_overlay(frame, open.edit.current() as f32));
        }

        let surface = open.dotted_surface.as_ref()?;
        let ring = ScreenMarker {
            center: surface.brush.curves_to_world.transform_point3(surface.point),
            radius_points: surface.brush.radius_pixels / self.pixels_per_point.max(f32::EPSILON),
            shape: MarkerShape::Ring { dashes: 0 },
            color: RING_COLOR,
        };
        let mut front_markers = surface_dots(surface, open.edit.current() as f32, view);

        front_markers.push(ring);

        Some(ToolOverlay { front_markers, ..ToolOverlay::default() })
    }
}

#[cfg(test)]
mod tests {
    use glam::Mat4;
    use melyth_actions::render_gpu_core::OrbitCamera;
    use melyth_engine_session::size_edit_frame::SizeEditShape;

    use super::*;

    fn surface_at_origin() -> DottedSurface {
        let brush = DottedBrush { radius_pixels: 50.0, curves_to_world: Mat4::IDENTITY };

        dotted_surface_of(brush, (Vec3::ZERO, Vec3::Z))
    }

    fn startup_view() -> ViewProjection {
        ViewProjection { camera: OrbitCamera::startup(), width_pixels: 1000.0, height_pixels: 800.0 }
    }

    #[test]
    fn a_dot_fades_out_at_the_edge_of_the_brush() {
        assert_eq!(dot_alpha(0.0, 50.0), 1.0);
        assert_eq!(dot_alpha(40.0, 50.0), 0.5);
        assert_eq!(dot_alpha(60.0, 50.0), 0.0);
    }

    #[test]
    fn dots_twice_as_far_apart_are_fewer_and_stay_inside_the_brush() {
        let view = startup_view();
        let near = surface_dots(&surface_at_origin(), 0.05, &view);
        let far = surface_dots(&surface_at_origin(), 0.1, &view);
        let centre = view.screen_point_of(Vec3::ZERO).unwrap_or_else(|| panic!("the origin is in view"));

        assert!(near.len() > far.len() && !far.is_empty());

        for dot in &near {
            let pixel = view.screen_point_of(dot.center).unwrap_or_else(|| panic!("a dot in view"));

            assert!(pixel.distance(centre) <= 51.0);
        }
    }

    #[test]
    fn the_preview_draws_the_outline_and_the_grid_of_the_value_being_edited() {
        let corners = [Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y];
        let frame = SizeEditFrame { object_to_world: Mat4::IDENTITY, shape: SizeEditShape::VoxelFace { corners } };
        let coarse = frame_overlay(&frame, 0.25).front_lines;
        let fine = frame_overlay(&frame, 0.1).front_lines;

        assert_eq!(coarse[..8], fine[..8], "the outline stays");
        assert!(fine.len() > coarse.len());
    }

    #[test]
    fn a_vanishing_distance_keeps_the_dots_bounded() {
        let most = (2.0 * MOST_DOTS_FROM_CENTRE + 1.0).powi(2) as usize;

        assert!(surface_dots(&surface_at_origin(), 1e-9, &startup_view()).len() <= most);
    }
}
