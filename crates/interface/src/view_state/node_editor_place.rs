use crate::node_editor::node_area_options::NodeAreaOptions;
use crate::node_editor::node_editor_snapshot::{GeometryNodesContext, NodeEditorKind, TextureTreeKind};
use melyth_screen_values::node_editor_tools::ShaderTreeKind;

pub const STANDARD_PREVIEW_SIDE: u32 = 120;

#[derive(Clone, Debug, PartialEq)]
pub struct NodeEditorPlace {
    pub kind: NodeEditorKind,
    pub path: Vec<u64>,
    pub pinned: bool,
    pub shader_kind: ShaderTreeKind,
    pub geometry_context: GeometryNodesContext,
    pub texture_kind: TextureTreeKind,
    pub options: NodeAreaOptions,
    pub pixels_per_point: f32,
    pub backdrop_points_per_pixel: Option<f32>,
    pub preview_side: u32,
}

impl Default for NodeEditorPlace {
    fn default() -> Self {
        Self {
            kind: NodeEditorKind::Shader,
            path: Vec::new(),
            pinned: false,
            shader_kind: ShaderTreeKind::Object,
            geometry_context: GeometryNodesContext::Modifier,
            texture_kind: TextureTreeKind::World,
            options: NodeAreaOptions::default(),
            pixels_per_point: 2.0,
            backdrop_points_per_pixel: None,
            preview_side: STANDARD_PREVIEW_SIDE,
        }
    }
}

impl NodeEditorPlace {
    pub fn tree(&self) -> Option<u64> {
        self.path.last().copied()
    }

    pub fn root_tree(&self) -> Option<u64> {
        self.path.first().copied()
    }
}
