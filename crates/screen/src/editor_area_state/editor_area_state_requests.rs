use melyth_actions_core::uv::UvSculptTool;
use melyth_action_values::screen_rect::{ScreenPoint, ScreenRect, ScreenSize};
use melyth_action_values::rigging::node_tree_data::ShaderOwner;
use melyth_screen_values::node_editor_tools::NodeTool;
use melyth_screen_values::node_editor_tools::ShaderTreeKind;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::editor_area_state::compositor_gizmo_placement::CompositorGizmoPlacement;
use crate::editor_area_state::image_area_store::{ImageAreaState, ImageAreaStore, ScopeChannel};
use crate::editor_area_state::image_view_geometry::ImageViewGeometry;
use crate::editor_area_state::node_area_store::{NodeAreaState, NodeAreaStore, NodeFollowRoots};
use crate::editor_area_state::node_hit::NodeHit;
use crate::editor_area_state::node_pointer_focus::NodePointerFocus;
use crate::editor_area_state::node_view_transform::NodeViewTransform;
use crate::editor_area_state::uv_coordinates::UVCoordinates;
use crate::editor_area_state::uv_editor_state::{UVEdgeDisplay, UVEditorTool};
use crate::editor_area_state::uv_snapping::UVSnapping;
use melyth_foundation::raster::{DisplayChannels, WorkingColourSpace};
use melyth_screen_values::editor_area_state::area_emphasis::{AreaEmphasis, MaximizeAllowance};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum EditorAreaStateRequest {
    NodeViewTransformScreen {
        node_view_transform: NodeViewTransform,
        tree_point: ScreenPoint,
    },
    NodeViewTransformTree {
        node_view_transform: NodeViewTransform,
        screen_point: ScreenPoint,
    },
    NodeViewTransformScreenRect {
        node_view_transform: NodeViewTransform,
        rect: Vec<f64>,
    },
    NodeViewTransformPan {
        node_view_transform: NodeViewTransform,
        delta: ScreenSize,
    },
    NodeToolTitle {
        node_tool: NodeTool,
    },
    NodeToolInit {
        title: String,
    },
    ShaderTreeKindOwner {
        shader_tree_kind: ShaderTreeKind,
    },
    NodePointerFocusFocus {
        node_pointer_focus: NodePointerFocus,
        area: String,
        editor: OtherEditor,
    },
    NodePointerFocusPointer {
        node_pointer_focus: NodePointerFocus,
        area: String,
    },
    NodeAreaStoreShow {
        node_area_store: NodeAreaStore,
        tree: Option<u64>,
        area: String,
    },
    NodeAreaStoreEnter {
        node_area_store: NodeAreaStore,
        group: u64,
        node: i32,
        area: String,
        roots: NodeFollowRoots,
        listed_trees: Vec<u64>,
    },
    NodeAreaStoreSetShown {
        node_area_store: NodeAreaStore,
        shown: bool,
        area: String,
    },
    NodeAreaStateView {
        node_area_state: NodeAreaState,
        tree: u64,
    },
    NodeAreaStoreSetView {
        node_area_store: NodeAreaStore,
        view: NodeViewTransform,
        area: String,
        tree: u64,
    },
    CompositorGizmoPlacementPointsPerPixel {
        compositor_gizmo_placement: CompositorGizmoPlacement,
    },
    CompositorGizmoPlacementPoint {
        compositor_gizmo_placement: CompositorGizmoPlacement,
        pixel: Vec<f64>,
    },
    CompositorGizmoPlacementPixel {
        compositor_gizmo_placement: CompositorGizmoPlacement,
        point: ScreenPoint,
    },
    ImageViewGeometryPointsPerPixel {
        image_view_geometry: ImageViewGeometry,
    },
    ImageViewGeometryPixel {
        image_view_geometry: ImageViewGeometry,
        point: ScreenPoint,
    },
    UVCoordinatesScale {
        image_area_state: ImageAreaState,
        shown_image_size: Option<ScreenSize>,
    },
    ImageAreaStateMode {
        image_area_state: ImageAreaState,
        viewport_mode: ViewportMode,
    },
    ImageAreaStoreFocus {
        image_area_store: ImageAreaStore,
        area: String,
    },
    ImageAreaStoreShow {
        image_area_store: ImageAreaStore,
        image: Option<u64>,
        area: String,
    },
    ImageAreaStoreFollow {
        image_area_store: ImageAreaStore,
        image: Option<u64>,
        area: String,
    },
    UVSnappingSnappedMove {
        uv_snapping: UVSnapping,
        raw: [f64; 2],
        origin: [f64; 2],
        nearest_vertex: Option<[f64; 2]>,
    },
    UVEditorToolSculptTool {
        uv_editor_tool: UVEditorTool,
    },
    ScopeChannelTitle {
        scope_channel: ScopeChannel,
    },
    UVEdgeDisplayTitle {
        uv_edge_display: UVEdgeDisplay,
    },
    UVEdgeDisplayHelp {
        uv_edge_display: UVEdgeDisplay,
    },
    WorkingColourSpaceTitle {
        working_colour_space: WorkingColourSpace,
    },
    WorkingColourSpaceSummary {
        working_colour_space: WorkingColourSpace,
    },
    DisplayChannelsTitle {
        display_channels: DisplayChannels,
    },
    DisplayChannelsIcon {
        display_channels: DisplayChannels,
    },
    AreaEmphasisToggledMaximized {
        area_emphasis: AreaEmphasis,
        area: i64,
        allowance: MaximizeAllowance,
    },
    AreaEmphasisToggledFocus {
        area_emphasis: AreaEmphasis,
        area: i64,
        allowance: MaximizeAllowance,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum EditorAreaStateReply {
    NodeViewTransformScreen(ScreenPoint),
    NodeViewTransformTree(ScreenPoint),
    NodeViewTransformScreenRect(ScreenRect),
    NodeViewTransformPan { updated: NodeViewTransform },
    NodeToolTitle(String),
    NodeToolInit(Option<NodeTool>),
    ShaderTreeKindOwner(ShaderOwner),
    NodePointerFocusFocus { updated: NodePointerFocus },
    NodePointerFocusPointer(Option<ScreenPoint>),
    NodeAreaStoreShow { updated: NodeAreaStore },
    NodeAreaStoreEnter { updated: NodeAreaStore },
    NodeAreaStoreSetShown { updated: NodeAreaStore },
    NodeAreaStateView(Option<NodeViewTransform>),
    NodeAreaStoreSetView { updated: NodeAreaStore },
    CompositorGizmoPlacementPointsPerPixel(f64),
    CompositorGizmoPlacementPoint(ScreenPoint),
    CompositorGizmoPlacementPixel(ScreenPoint),
    ImageViewGeometryPointsPerPixel(f64),
    ImageViewGeometryPixel(ScreenPoint),
    UVCoordinatesScale(ScreenSize),
    ImageAreaStateMode(ImageEditorMode),
    ImageAreaStoreFocus { updated: ImageAreaStore },
    ImageAreaStoreShow { updated: ImageAreaStore },
    ImageAreaStoreFollow { updated: ImageAreaStore },
    UVSnappingSnappedMove([f64; 2]),
    UVEditorToolSculptTool(Option<UvSculptTool>),
    ScopeChannelTitle(String),
    UVEdgeDisplayTitle(String),
    UVEdgeDisplayHelp(String),
    WorkingColourSpaceTitle(String),
    WorkingColourSpaceSummary(String),
    DisplayChannelsTitle(String),
    DisplayChannelsIcon(String),
    AreaEmphasisToggledMaximized(AreaEmphasis),
    AreaEmphasisToggledFocus(AreaEmphasis),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
pub struct EditorAreaStateMirroredTypes {
    pub node_hit: NodeHit,
    pub maximize_allowance: MaximizeAllowance,
}

pub fn answer_editor_area_state_request(request: EditorAreaStateRequest) -> EditorAreaStateReply {
    match request {
        EditorAreaStateRequest::NodeViewTransformScreen { node_view_transform, tree_point } => {
            EditorAreaStateReply::NodeViewTransformScreen(node_view_transform.screen(tree_point))
        }
        EditorAreaStateRequest::NodeViewTransformTree { node_view_transform, screen_point } => {
            EditorAreaStateReply::NodeViewTransformTree(node_view_transform.tree(screen_point))
        }
        EditorAreaStateRequest::NodeViewTransformScreenRect { node_view_transform, rect } => {
            EditorAreaStateReply::NodeViewTransformScreenRect(node_view_transform.screen_rect(&rect))
        }
        EditorAreaStateRequest::NodeViewTransformPan { mut node_view_transform, delta } => {
            node_view_transform.pan_by(delta);

            EditorAreaStateReply::NodeViewTransformPan { updated: node_view_transform }
        }
        EditorAreaStateRequest::NodeToolTitle { node_tool } => {
            EditorAreaStateReply::NodeToolTitle(node_tool.title().to_owned())
        }
        EditorAreaStateRequest::NodeToolInit { title } => {
            EditorAreaStateReply::NodeToolInit(NodeTool::from_title(&title))
        }
        EditorAreaStateRequest::ShaderTreeKindOwner { shader_tree_kind } => {
            EditorAreaStateReply::ShaderTreeKindOwner(shader_tree_kind.owner())
        }
        EditorAreaStateRequest::NodePointerFocusFocus { mut node_pointer_focus, area, editor } => {
            node_pointer_focus.focus(&area, editor);

            EditorAreaStateReply::NodePointerFocusFocus { updated: node_pointer_focus }
        }
        EditorAreaStateRequest::NodePointerFocusPointer { node_pointer_focus, area } => {
            EditorAreaStateReply::NodePointerFocusPointer(node_pointer_focus.pointer(&area))
        }
        EditorAreaStateRequest::NodeAreaStoreShow { mut node_area_store, tree, area } => {
            node_area_store.show(tree, &area);

            EditorAreaStateReply::NodeAreaStoreShow { updated: node_area_store }
        }
        EditorAreaStateRequest::NodeAreaStoreEnter { mut node_area_store, group, node, area, roots, listed_trees } => {
            node_area_store.enter(group, node, &area, &roots, &listed_trees);

            EditorAreaStateReply::NodeAreaStoreEnter { updated: node_area_store }
        }
        EditorAreaStateRequest::NodeAreaStoreSetShown { mut node_area_store, shown, area } => {
            node_area_store.set_shown(shown, &area);

            EditorAreaStateReply::NodeAreaStoreSetShown { updated: node_area_store }
        }
        EditorAreaStateRequest::NodeAreaStateView { node_area_state, tree } => {
            EditorAreaStateReply::NodeAreaStateView(node_area_state.view(tree))
        }
        EditorAreaStateRequest::NodeAreaStoreSetView { mut node_area_store, view, area, tree } => {
            node_area_store.set_view(view, &area, tree);

            EditorAreaStateReply::NodeAreaStoreSetView { updated: node_area_store }
        }
        EditorAreaStateRequest::CompositorGizmoPlacementPointsPerPixel { compositor_gizmo_placement } => {
            EditorAreaStateReply::CompositorGizmoPlacementPointsPerPixel(compositor_gizmo_placement.points_per_pixel())
        }
        EditorAreaStateRequest::CompositorGizmoPlacementPoint { compositor_gizmo_placement, pixel } => {
            EditorAreaStateReply::CompositorGizmoPlacementPoint(compositor_gizmo_placement.point(&pixel))
        }
        EditorAreaStateRequest::CompositorGizmoPlacementPixel { compositor_gizmo_placement, point } => {
            EditorAreaStateReply::CompositorGizmoPlacementPixel(compositor_gizmo_placement.pixel(point))
        }
        EditorAreaStateRequest::ImageViewGeometryPointsPerPixel { image_view_geometry } => {
            EditorAreaStateReply::ImageViewGeometryPointsPerPixel(image_view_geometry.points_per_pixel())
        }
        EditorAreaStateRequest::ImageViewGeometryPixel { image_view_geometry, point } => {
            EditorAreaStateReply::ImageViewGeometryPixel(image_view_geometry.pixel(point))
        }
        EditorAreaStateRequest::UVCoordinatesScale { image_area_state, shown_image_size } => {
            EditorAreaStateReply::UVCoordinatesScale(UVCoordinates::scale(&image_area_state, shown_image_size))
        }
        EditorAreaStateRequest::ImageAreaStateMode { image_area_state, viewport_mode } => {
            EditorAreaStateReply::ImageAreaStateMode(image_area_state.mode(viewport_mode))
        }
        EditorAreaStateRequest::ImageAreaStoreFocus { mut image_area_store, area } => {
            image_area_store.focus(&area);

            EditorAreaStateReply::ImageAreaStoreFocus { updated: image_area_store }
        }
        EditorAreaStateRequest::ImageAreaStoreShow { mut image_area_store, image, area } => {
            image_area_store.show(image, &area);

            EditorAreaStateReply::ImageAreaStoreShow { updated: image_area_store }
        }
        EditorAreaStateRequest::ImageAreaStoreFollow { mut image_area_store, image, area } => {
            image_area_store.follow(image, &area);

            EditorAreaStateReply::ImageAreaStoreFollow { updated: image_area_store }
        }
        EditorAreaStateRequest::UVSnappingSnappedMove { uv_snapping, raw, origin, nearest_vertex } => {
            EditorAreaStateReply::UVSnappingSnappedMove(uv_snapping.snapped_move(raw, origin, nearest_vertex))
        }
        EditorAreaStateRequest::UVEditorToolSculptTool { uv_editor_tool } => {
            EditorAreaStateReply::UVEditorToolSculptTool(uv_editor_tool.sculpt_tool())
        }
        EditorAreaStateRequest::ScopeChannelTitle { scope_channel } => {
            EditorAreaStateReply::ScopeChannelTitle(scope_channel.title().to_owned())
        }
        EditorAreaStateRequest::UVEdgeDisplayTitle { uv_edge_display } => {
            EditorAreaStateReply::UVEdgeDisplayTitle(uv_edge_display.title().to_owned())
        }
        EditorAreaStateRequest::UVEdgeDisplayHelp { uv_edge_display } => {
            EditorAreaStateReply::UVEdgeDisplayHelp(uv_edge_display.help().to_owned())
        }
        EditorAreaStateRequest::WorkingColourSpaceTitle { working_colour_space } => {
            EditorAreaStateReply::WorkingColourSpaceTitle(working_colour_space.title().to_owned())
        }
        EditorAreaStateRequest::WorkingColourSpaceSummary { working_colour_space } => {
            EditorAreaStateReply::WorkingColourSpaceSummary(working_colour_space.summary().to_owned())
        }
        EditorAreaStateRequest::DisplayChannelsTitle { display_channels } => {
            EditorAreaStateReply::DisplayChannelsTitle(display_channels.title().to_owned())
        }
        EditorAreaStateRequest::DisplayChannelsIcon { display_channels } => {
            EditorAreaStateReply::DisplayChannelsIcon(display_channels.icon().to_owned())
        }
        EditorAreaStateRequest::AreaEmphasisToggledMaximized { area_emphasis, area, allowance } => {
            EditorAreaStateReply::AreaEmphasisToggledMaximized(area_emphasis.toggled_maximized(area, allowance))
        }
        EditorAreaStateRequest::AreaEmphasisToggledFocus { area_emphasis, area, allowance } => {
            EditorAreaStateReply::AreaEmphasisToggledFocus(area_emphasis.toggled_focus(area, allowance))
        }
    }
}
