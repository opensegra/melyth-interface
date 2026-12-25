use crate::image_editor::node_gizmo_shown::{GizmoHandleShown, NodeGizmoShown};
use crate::image_editor_drawing::image_editor_colours::{BLACK, WHITE, faded};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_view_transform::ImageViewTransform;
use melyth_action_values::node_editor::compositor_gizmo_drag::{CompositorGizmoHandle, CompositorGizmoSurface};
use melyth_actions::actions_nodes::NodeAction;
use melyth_actions::operator_ids::Action;

const ELLIPSE_SEGMENTS: usize = 48;
const CROSS_ARM_POINTS: f32 = 8.0;
const ROTATE_DOT_POINTS: f32 = 8.0;
const HANDLE_SIDE_POINTS: f32 = 6.0;
const ACTIVE_HANDLE: Rgba = Rgba::new(1.0, 0.75, 0.25, 1.0);

#[derive(Clone, Debug, PartialEq)]
pub struct NodeGizmoPointerDrag {
    pub node: i32,
    pub handle: CompositorGizmoHandle,
    pub start_pixels: [f32; 2],
    pub gesture: u64,
}

fn point_of_pixel(view: &ImageViewTransform, gizmo: &NodeGizmoShown, pixel: [f32; 2]) -> RegionPoint {
    let size = [gizmo.image_size[0].max(1.0), gizmo.image_size[1].max(1.0)];

    view.point_of_uv([pixel[0] / size[0], pixel[1] / size[1]])
}

pub fn pixel_of_point(view: &ImageViewTransform, gizmo: &NodeGizmoShown, point: RegionPoint) -> [f32; 2] {
    let uv = view.uv_at(point);

    [uv[0] * gizmo.image_size[0], uv[1] * gizmo.image_size[1]]
}

fn inside_quad(quad: &[[f32; 2]; 4], pixel: [f32; 2]) -> bool {
    let mut inside = false;

    for index in 0..quad.len() {
        let from = quad[index];
        let to = quad[(index + 1) % quad.len()];

        if (from[1] > pixel[1]) != (to[1] > pixel[1])
            && pixel[0] < from[0] + (pixel[1] - from[1]) / (to[1] - from[1]) * (to[0] - from[0])
        {
            inside = !inside;
        }
    }

    inside
}

fn inside_ellipse(centre: [f32; 2], radii: [f32; 2], pixel: [f32; 2]) -> bool {
    let dx = (pixel[0] - centre[0]) / radii[0].max(f32::EPSILON);
    let dy = (pixel[1] - centre[1]) / radii[1].max(f32::EPSILON);

    dx * dx + dy * dy <= 1.0
}

pub fn find_handle_at(gizmo: &NodeGizmoShown, pixel: [f32; 2]) -> Option<&GizmoHandleShown> {
    gizmo.handles.iter().find(|shown| match (shown.quad, shown.centre, shown.radii) {
        (Some(quad), _, _) => inside_quad(&quad, pixel),
        (None, Some(centre), Some(radii)) => inside_ellipse(centre, radii, pixel),
        _ => false,
    })
}

fn scales(handle: CompositorGizmoHandle) -> bool {
    matches!(
        handle,
        CompositorGizmoHandle::ScaleMinX
            | CompositorGizmoHandle::ScaleMaxX
            | CompositorGizmoHandle::ScaleMinY
            | CompositorGizmoHandle::ScaleMaxY
            | CompositorGizmoHandle::ScaleMinXMinY
            | CompositorGizmoHandle::ScaleMinXMaxY
            | CompositorGizmoHandle::ScaleMaxXMinY
            | CompositorGizmoHandle::ScaleMaxXMaxY
    )
}

pub fn drag_request(drag: &NodeGizmoPointerDrag, end_pixels: [f32; 2], shift_held: bool) -> ImageEditorCommand {
    let dragged = NodeAction::DragCompositorGizmo {
        tree: None,
        node: drag.node,
        surface: CompositorGizmoSurface::ViewerImage,
        handle: drag.handle,
        start: drag.start_pixels,
        end: end_pixels,
        shift_held,
        backdrop: None,
        gesture: Some(drag.gesture),
    };

    ImageEditorCommand::Apply(Box::new(Action::Node(dragged)))
}

fn paint_closed(painter: &mut ImageEditorPainter<'_>, points: &[RegionPoint], colour: Rgba) {
    for (index, from) in points.iter().enumerate() {
        let to = points[(index + 1) % points.len()];

        painter.push_line(*from, to, 3.0, faded(BLACK, 0.5));
        painter.push_line(*from, to, 1.0, colour);
    }
}

fn ellipse_points(corners: &[RegionPoint; 4]) -> Vec<RegionPoint> {
    let centre = RegionPoint {
        x: 0.25 * corners.iter().map(|point| point.x).sum::<f32>(),
        y: 0.25 * corners.iter().map(|point| point.y).sum::<f32>(),
    };
    let across = [0.5 * (corners[1].x - corners[0].x), 0.5 * (corners[1].y - corners[0].y)];
    let up = [0.5 * (corners[3].x - corners[0].x), 0.5 * (corners[3].y - corners[0].y)];

    (0..ELLIPSE_SEGMENTS)
        .map(|index| {
            let angle = index as f32 / ELLIPSE_SEGMENTS as f32 * std::f32::consts::TAU;
            RegionPoint {
                x: centre.x + across[0] * angle.cos() + up[0] * angle.sin(),
                y: centre.y + across[1] * angle.cos() + up[1] * angle.sin(),
            }
        })
        .collect()
}

pub fn paint_node_gizmo(
    painter: &mut ImageEditorPainter<'_>,
    view: &ImageViewTransform,
    gizmo: &NodeGizmoShown,
    dragged: Option<CompositorGizmoHandle>,
) {
    if let Some(outline) = gizmo.outline {
        let corners = outline.map(|pixel| point_of_pixel(view, gizmo, pixel));
        let shown = if gizmo.is_circle { ellipse_points(&corners) } else { corners.to_vec() };

        paint_closed(painter, &shown, WHITE);
    }
    if let Some(rotate) = gizmo.rotate_handle {
        painter.push_dot(point_of_pixel(view, gizmo, rotate), ROTATE_DOT_POINTS, WHITE);
    }

    for shown in &gizmo.handles {
        let colour = if dragged == Some(shown.handle) { ACTIVE_HANDLE } else { WHITE };
        match (shown.quad, shown.centre) {
            (Some(quad), _) if scales(shown.handle) => {
                let centre = point_of_pixel(
                    view,
                    gizmo,
                    [
                        0.25 * quad.iter().map(|pixel| pixel[0]).sum::<f32>(),
                        0.25 * quad.iter().map(|pixel| pixel[1]).sum::<f32>(),
                    ],
                );
                painter.push_dot(centre, HANDLE_SIDE_POINTS, colour);
            }
            (None, Some(centre)) => {
                let middle = point_of_pixel(view, gizmo, centre);

                painter.push_line(
                    RegionPoint { x: middle.x - CROSS_ARM_POINTS, y: middle.y },
                    RegionPoint { x: middle.x + CROSS_ARM_POINTS, y: middle.y },
                    2.0,
                    colour,
                );
                painter.push_line(
                    RegionPoint { x: middle.x, y: middle.y - CROSS_ARM_POINTS },
                    RegionPoint { x: middle.x, y: middle.y + CROSS_ARM_POINTS },
                    2.0,
                    colour,
                );
            }
            _ => {}
        }
    }
}
