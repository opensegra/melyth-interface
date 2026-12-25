use melyth_interface_draw::draw_list::PictureId;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackdropSnapshot {
    pub picture: PictureId,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoCage {
    pub outline: Vec<[f32; 2]>,
    pub center: [f32; 2],
    pub is_circle: bool,
    pub center_handle: bool,
    pub corner_handles: bool,
    pub handle_radius_points: f32,
    pub rotate_handle: Option<[f32; 2]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoCross {
    pub handle: String,
    pub position: [f32; 2],
    pub radii: [f32; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GizmoHandleArea {
    pub handle: String,
    pub quad: Option<[[f32; 2]; 4]>,
    pub ellipse: Option<([f32; 2], [f32; 2])>,
}

impl GizmoHandleArea {
    pub fn contains(&self, pixel: [f32; 2]) -> bool {
        if let Some(corners) = self.quad {
            let sides: Vec<f32> = (0..4)
                .map(|index| {
                    let from = corners[index];
                    let to = corners[(index + 1) % 4];

                    (to[0] - from[0]) * (pixel[1] - from[1]) - (to[1] - from[1]) * (pixel[0] - from[0])
                })
                .collect();

            return sides.iter().all(|side| *side >= 0.0) || sides.iter().all(|side| *side <= 0.0);
        }

        let Some((center, radii)) = self.ellipse else { return false };
        if radii[0] <= 0.0 || radii[1] <= 0.0 {
            return false;
        }

        let across = (pixel[0] - center[0]) / radii[0];
        let down = (pixel[1] - center[1]) / radii[1];

        across * across + down * down < 1.0
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CompositorGizmoShape {
    pub node: i32,
    pub cage: Option<GizmoCage>,
    pub crosses: Vec<GizmoCross>,
    pub handles: Vec<GizmoHandleArea>,
}

impl CompositorGizmoShape {
    pub fn find_handle_at(&self, pixel: [f32; 2]) -> Option<&str> {
        self.handles.iter().find(|area| area.contains(pixel)).map(|area| area.handle.as_str())
    }
}
