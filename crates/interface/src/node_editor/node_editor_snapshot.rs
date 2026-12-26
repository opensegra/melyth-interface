use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::named_colours::named_colour;
use melyth_interface_draw::draw_list::PictureId;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;

use crate::node_editor::backdrop_snapshot::{BackdropSnapshot, CompositorGizmoShape};
use crate::node_editor::group_snapshot::{CompositorSettings, FileOutputSnapshot, GroupSnapshot, ItemList};
use crate::node_editor::node_row_snapshot::{DrawnRow, ReferenceKind};
use crate::region::annotation_panel::AnnotationPanelShown;
use crate::region::custom_property_panel::CustomPropertyPanelShown;
use melyth_action_values::rigging::driver::node_socket::SocketShape;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum NodeEditorKind {
    #[default]
    Shader,
    GeometryNodes,
    Compositor,
    TextureNodes,
}

impl NodeEditorKind {
    pub fn title(self) -> &'static str {
        match self {
            Self::Shader => "Shader Editor",
            Self::GeometryNodes => "Geometry Node Editor",
            Self::Compositor => "Compositor",
            Self::TextureNodes => "Texture Node Editor",
        }
    }

    pub fn tree_type(self) -> &'static str {
        match self {
            Self::Shader => "ShaderNodeTree",
            Self::Compositor => "CompositorNodeTree",
            Self::GeometryNodes => "GeometryNodeTree",
            Self::TextureNodes => "TextureNodeTree",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TreeRect {
    pub left: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

impl TreeRect {
    pub fn bottom(&self) -> f32 {
        self.top - self.height
    }

    pub fn right(&self) -> f32 {
        self.left + self.width
    }

    pub fn contains(&self, tree_x: f32, tree_y: f32) -> bool {
        tree_x >= self.left && tree_x <= self.right() && tree_y <= self.top && tree_y >= self.bottom()
    }

    pub fn union(&self, other: &TreeRect) -> TreeRect {
        let left = self.left.min(other.left);
        let top = self.top.max(other.top);
        let right = self.right().max(other.right());
        let bottom = self.bottom().min(other.bottom());

        TreeRect { left, top, width: right - left, height: top - bottom }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NodeShape {
    #[default]
    Node,
    Frame,
    Reroute,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawnSocket {
    pub identifier: String,
    pub name: String,
    pub is_input: bool,
    pub socket_type: String,
    pub shape: SocketShape,
    pub tree_point: [f32; 2],
    pub linked: bool,
    pub multi_input: bool,
    pub link_count: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WarningLevel {
    Error,
    #[default]
    Warning,
    Info,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ZoneShape {
    pub outline: Vec<[f32; 2]>,
    pub colour: Rgba,
    pub theme_path: &'static str,
    pub invalid: bool,
}

impl ZoneShape {
    pub fn drawn_colour(&self) -> Rgba {
        named_colour(self.theme_path).unwrap_or(self.colour)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrawnNode {
    pub identifier: i32,
    pub name: String,
    pub label: String,
    pub title: String,
    pub shape: NodeShape,
    pub rect: TreeRect,
    pub header_colour: Rgba,
    pub header_theme_path: &'static str,
    pub custom_colour: Option<Rgba>,
    pub selected: bool,
    pub active: bool,
    pub muted: bool,
    pub collapsed: bool,
    pub group: Option<u64>,
    pub viewer_active: Option<bool>,
    pub syncs_sockets: bool,
    pub sync_description: Option<String>,
    pub warnings: Vec<String>,
    pub worst_warning: Option<WarningLevel>,
    pub rows: Vec<DrawnRow>,
    pub sidebar_rows: Vec<DrawnRow>,
    pub sockets: Vec<DrawnSocket>,
    pub idname: String,
    pub show_options: bool,
    pub show_preview: bool,
    pub preview: Option<PictureId>,
    pub timing_ms: Option<f64>,
    pub named_attributes: Vec<String>,
    pub auto_label: Option<String>,
    pub warning_propagation: Option<String>,
    pub item_lists: Vec<ItemList>,
    pub file_output: Option<FileOutputSnapshot>,
}

impl DrawnNode {
    pub fn drawn_header_colour(&self) -> Rgba {
        named_colour(self.header_theme_path).unwrap_or(self.header_colour)
    }
}

impl Default for DrawnNode {
    fn default() -> Self {
        Self {
            identifier: 0,
            name: String::new(),
            label: String::new(),
            title: String::new(),
            shape: NodeShape::Node,
            rect: TreeRect::default(),
            header_colour: Rgba::grey(0.3),
            header_theme_path: "",
            custom_colour: None,
            selected: false,
            active: false,
            muted: false,
            collapsed: false,
            group: None,
            viewer_active: None,
            syncs_sockets: false,
            sync_description: None,
            warnings: Vec::new(),
            worst_warning: None,
            rows: Vec::new(),
            sidebar_rows: Vec::new(),
            sockets: Vec::new(),
            idname: String::new(),
            show_options: true,
            show_preview: false,
            preview: None,
            timing_ms: None,
            named_attributes: Vec::new(),
            auto_label: None,
            warning_propagation: None,
            item_lists: Vec::new(),
            file_output: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawnLink {
    pub from_node: i32,
    pub from_socket: String,
    pub to_node: i32,
    pub to_socket: String,
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub from_type: String,
    pub to_type: String,
    pub muted: bool,
    pub valid: bool,
    pub highlighted: bool,
    pub field: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedBlock {
    pub id: u64,
    pub name: String,
    pub fake_user: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataBlockTemplate {
    pub kind: ReferenceKind,
    pub current: Option<ListedBlock>,
    pub candidates: Vec<ListedBlock>,
    pub new_arrives: Option<String>,
    pub locked: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotMenu {
    pub active: usize,
    pub names: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextureTreeKind {
    #[default]
    World,
    Brush,
    LineStyle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GeometryNodesContext {
    #[default]
    Modifier,
    Tool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeHeaderSnapshot {
    pub shows_menus: bool,
    pub shader_kind: ShaderTreeKind,
    pub geometry_context: GeometryNodesContext,
    pub texture_kind: TextureTreeKind,
    pub texture_use_nodes: Option<bool>,
    pub slots: Option<SlotMenu>,
    pub data_block: Option<DataBlockTemplate>,
    pub shows_pin: bool,
    pub pinned: bool,
    pub inside_group: bool,
    pub line_style_use_nodes: Option<bool>,
    pub object_type: Option<String>,
    pub world_converts_volume: bool,
}

impl StoredBlock for ListedBlock {
    type Key = u64;

    fn store_key(&self) -> u64 {
        self.id
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReferenceChoices {
    pub objects: Store<ListedBlock>,
    pub collections: Store<ListedBlock>,
    pub materials: Store<ListedBlock>,
    pub images: Store<ListedBlock>,
    pub node_trees: Store<ListedBlock>,
    pub worlds: Store<ListedBlock>,
    pub textures: Store<ListedBlock>,
}

impl ReferenceChoices {
    pub fn of_kind(&self, kind: ReferenceKind) -> &Store<ListedBlock> {
        match kind {
            ReferenceKind::Object => &self.objects,
            ReferenceKind::Collection => &self.collections,
            ReferenceKind::Material => &self.materials,
            ReferenceKind::Image => &self.images,
            ReferenceKind::NodeTree => &self.node_trees,
            ReferenceKind::World => &self.worlds,
            ReferenceKind::Texture => &self.textures,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PathCrumb {
    pub title: String,
    pub icon: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeEditorSnapshot {
    pub kind: NodeEditorKind,
    pub tree: Option<u64>,
    pub root_tree: Option<u64>,
    pub annotation: AnnotationPanelShown,
    pub active_node_properties: CustomPropertyPanelShown,
    pub header: NodeHeaderSnapshot,
    pub nodes: Vec<DrawnNode>,
    pub links: Vec<DrawnLink>,
    pub context_path: Vec<PathCrumb>,
    pub notice: Option<String>,
    pub references: ReferenceChoices,
    pub zones: Vec<ZoneShape>,
    pub backdrop: Option<BackdropSnapshot>,
    pub gizmo: Option<CompositorGizmoShape>,
    pub group: Option<GroupSnapshot>,
    pub compositor_settings: Option<CompositorSettings>,
    pub has_viewer_image: bool,
    pub render_engine: RenderEngine,
}

impl NodeEditorSnapshot {
    pub fn node(&self, identifier: i32) -> Option<&DrawnNode> {
        self.nodes.iter().find(|node| node.identifier == identifier)
    }

    pub fn active_node(&self) -> Option<&DrawnNode> {
        self.nodes.iter().find(|node| node.active)
    }

    pub fn lone_node(&self, only_selected: bool) -> Option<&DrawnNode> {
        let mut framed = self.nodes.iter().filter(|node| !only_selected || node.selected);
        let lone = framed.next()?;

        (framed.next().is_none() && lone.shape != NodeShape::Frame).then_some(lone)
    }

    pub fn bounds(&self, only_selected: bool) -> Option<TreeRect> {
        self.nodes
            .iter()
            .filter(|node| !only_selected || node.selected)
            .map(|node| node.rect)
            .reduce(|merged, rect| merged.union(&rect))
    }
}
