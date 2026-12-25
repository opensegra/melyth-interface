use melyth_screen_values::node_editor_tools::NodeTool;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;
use std::collections::{BTreeMap, BTreeSet};

use melyth_foundation::raster::DisplayChannels;
use melyth_action_values::screen_rect::ScreenSize;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::editor_area_state::node_pointer_focus::NodePointerFocus;
use crate::editor_area_state::node_view_transform::NodeViewTransform;

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
pub enum NodeTreeContext {
    #[default]
    Modifier,
    Tool,
}

impl NodeTreeContext {
    pub const ALL: [NodeTreeContext; 2] = [NodeTreeContext::Modifier, NodeTreeContext::Tool];

    pub fn raw_value(self) -> &'static str {
        match self {
            NodeTreeContext::Modifier => "Modifier",
            NodeTreeContext::Tool => "Tool",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(default, rename_all = "snake_case")]
pub struct NodeAreaState {
    pub path: Vec<u64>,
    pub group_nodes: Vec<i32>,
    pub is_shown: bool,
    pub is_pinned: bool,
    pub views: BTreeMap<String, NodeViewTransform>,
    pub tool: NodeTool,
    pub context: NodeTreeContext,
    pub shader_kind: ShaderTreeKind,
    pub snaps: bool,
    pub shows_overlays: bool,
    pub shows_wire_colors: bool,
    pub shows_context_path: bool,
    pub move_requests: i64,
    pub editor: Option<OtherEditor>,
    pub shows_reroute_labels: bool,
    pub shows_timings: bool,
    pub shows_named_attributes: bool,
    pub shows_previews: bool,
    pub previews_are_flat: bool,
    pub insert_offset_rightwards: bool,
    pub shows_backdrop: bool,
    pub backdrop_channels: DisplayChannels,
    pub backdrop_zoom: f64,
    pub backdrop_offset: ScreenSize,
    pub canvas_size: ScreenSize,
    pub backdrop_move_requests: i64,
    pub shows_gizmo: bool,
    pub shows_active_node_gizmo: bool,
}

impl Default for NodeAreaState {
    fn default() -> NodeAreaState {
        NodeAreaState {
            path: Vec::new(),
            group_nodes: Vec::new(),
            is_shown: false,
            is_pinned: false,
            views: BTreeMap::new(),
            tool: NodeTool::SelectBox,
            context: NodeTreeContext::Modifier,
            shader_kind: ShaderTreeKind::Object,
            snaps: false,
            shows_overlays: true,
            shows_wire_colors: true,
            shows_context_path: true,
            move_requests: 0,
            editor: None,
            shows_reroute_labels: true,
            shows_timings: false,
            shows_named_attributes: true,
            shows_previews: true,
            previews_are_flat: true,
            insert_offset_rightwards: true,
            shows_backdrop: false,
            backdrop_channels: DisplayChannels::ColorAlpha,
            backdrop_zoom: 1.0,
            backdrop_offset: ScreenSize::default(),
            canvas_size: ScreenSize::default(),
            backdrop_move_requests: 0,
            shows_gizmo: true,
            shows_active_node_gizmo: true,
        }
    }
}

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct NodeFollowRoots {
    pub modifier: Option<u64>,
    pub material: Option<u64>,
    pub world: Option<u64>,
    pub line_style: Option<u64>,
    pub compositing: Option<u64>,
}

#[derive(
    Clone, Debug, Default, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct NodeAreaStore {
    areas: BTreeMap<String, NodeAreaState>,
    pointer_focus: NodePointerFocus,
}

impl NodeAreaState {
    pub fn stored_or_default(stored: Option<NodeAreaState>) -> NodeAreaState {
        stored.unwrap_or_default()
    }

    pub fn follows_modifier(&self) -> bool {
        self.editor == Some(OtherEditor::GeometryNodes) && self.context == NodeTreeContext::Modifier && !self.is_pinned
    }

    pub fn follows_material(&self) -> bool {
        self.editor == Some(OtherEditor::Shader) && self.shader_kind == ShaderTreeKind::Object && !self.is_pinned
    }

    pub fn follows_world(&self) -> bool {
        self.editor == Some(OtherEditor::Shader) && self.shader_kind == ShaderTreeKind::World && !self.is_pinned
    }

    pub fn follows_line_style(&self) -> bool {
        self.editor == Some(OtherEditor::Shader) && self.shader_kind == ShaderTreeKind::LineStyle && !self.is_pinned
    }

    pub fn follows_compositing(&self) -> bool {
        self.editor == Some(OtherEditor::Compositor) && !self.is_pinned
    }

    pub fn effective_path(&self, roots: &NodeFollowRoots, listed_trees: &[u64]) -> Vec<u64> {
        let listed: BTreeSet<u64> = listed_trees.iter().copied().collect();
        let path: Vec<u64> = self.path.iter().copied().filter(|tree| listed.contains(tree)).collect();
        let root = if self.follows_modifier() {
            roots.modifier
        } else if self.follows_material() {
            roots.material
        } else if self.follows_world() {
            roots.world
        } else if self.follows_line_style() {
            roots.line_style
        } else if self.follows_compositing() {
            roots.compositing
        } else {
            return path;
        };

        let Some(root) = root else { return Vec::new() };

        if path.first() == Some(&root) { path } else { vec![root] }
    }

    pub fn view(&self, tree: u64) -> Option<NodeViewTransform> {
        self.views.get(&tree.to_string()).copied()
    }
}

impl NodeAreaStore {
    pub fn state(&self, area: &str) -> NodeAreaState {
        NodeAreaState::stored_or_default(self.areas.get(area).cloned())
    }

    pub fn areas(&self) -> &BTreeMap<String, NodeAreaState> {
        &self.areas
    }

    pub fn update(&mut self, area: &str, change: impl FnOnce(&mut NodeAreaState)) {
        let mut changed = self.state(area);

        change(&mut changed);

        if self.areas.get(area) != Some(&changed) {
            self.areas.insert(area.to_owned(), changed);
        }
    }

    pub fn effective_path(&self, area: &str, roots: &NodeFollowRoots, listed_trees: &[u64]) -> Vec<u64> {
        self.state(area).effective_path(roots, listed_trees)
    }

    pub fn show(&mut self, tree: Option<u64>, area: &str) {
        self.update(area, |shown| {
            shown.path = tree.map(|tree| vec![tree]).unwrap_or_default();
            shown.group_nodes = Vec::new();
        });
    }

    pub fn enter(&mut self, group: u64, node: i32, area: &str, roots: &NodeFollowRoots, listed_trees: &[u64]) {
        let current = self.effective_path(area, roots, listed_trees);

        self.update(area, |shown| {
            let kept = current.len().saturating_sub(1);

            shown.group_nodes.truncate(kept);
            shown.group_nodes.push(node);
            shown.path = current.iter().copied().chain([group]).collect();
        });
    }

    pub fn set_shown(&mut self, shown: bool, area: &str) {
        self.update(area, |state| state.is_shown = shown);
    }

    pub fn set_view(&mut self, view: NodeViewTransform, area: &str, tree: u64) {
        self.update(area, |shown| {
            shown.views.insert(tree.to_string(), view);
        });
    }
}
