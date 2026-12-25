use melyth_action_values::node_editor::compositor_gizmo_drag::CompositorGizmoHandle;

#[derive(Clone, Debug, PartialEq)]
pub struct GizmoHandleShown {
    pub handle: CompositorGizmoHandle,
    pub quad: Option<[[f32; 2]; 4]>,
    pub centre: Option<[f32; 2]>,
    pub radii: Option<[f32; 2]>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeGizmoShown {
    pub node: i32,
    pub kind: String,
    pub image_size: [f32; 2],
    pub outline: Option<[[f32; 2]; 4]>,
    pub is_circle: bool,
    pub rotate_handle: Option<[f32; 2]>,
    pub handles: Vec<GizmoHandleShown>,
}
