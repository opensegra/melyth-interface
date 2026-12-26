use crate::hit_path::region_event::KeyModifiers;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_orchestrator::annotation_gesture::AnnotationGesture;
use melyth_screen_values::node_editor_tools::NodeTool;

use crate::node_editor::canvas_hit_test::{CanvasSpot, locate_canvas_spot};
use crate::node_editor::node_editor_snapshot::NodeEditorSnapshot;
use crate::node_editor::node_view::NodeView;
use crate::operations::node_editor_operator::{NodeEditorOperator, OwnedSocketEnd, PathTool};
use melyth_connection_values::node_select_mode::SelectMode;

pub const DRAG_THRESHOLD_POINTS: f32 = 3.0;
pub const SMALLEST_NODE_WIDTH: f32 = 40.0;
pub const CIRCLE_RADIUS_POINTS: f32 = 25.0;
const ZOOM_DRAG_FACTOR: f32 = 0.01;

#[derive(Clone, Debug, PartialEq)]
pub struct DraggedLink {
    pub start: RegionPoint,
    pub end: RegionPoint,
    pub socket_type: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CanvasTransformKind {
    Rotate,
    Scale,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LazyConnectKind {
    Connect,
    Mix,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SweepKind {
    Box,
    Circle,
    Lasso,
    Path(PathTool),
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasGesture {
    Pending {
        start: RegionPoint,
        spot: CanvasSpot,
        modifiers: KeyModifiers,
    },
    Moving {
        start: RegionPoint,
        offset: [f32; 2],
        nodes: Vec<i32>,
        modal: bool,
        detach_links: bool,
        added: bool,
    },
    Transforming {
        kind: CanvasTransformKind,
        start: RegionPoint,
        centre: RegionPoint,
        centre_tree: [f32; 2],
        pointer: RegionPoint,
    },
    Resizing {
        node: i32,
        start_x: f32,
        start_width: f32,
        width: f32,
    },
    Linking {
        from: OwnedSocketEnd,
        from_input: bool,
        origin: [f32; 2],
        socket_type: String,
        picked_up: Option<OwnedSocketEnd>,
        pointer: RegionPoint,
    },
    Sweeping {
        kind: SweepKind,
        mode: SelectMode,
        start: RegionPoint,
        points: Vec<RegionPoint>,
    },
    Panning {
        last: RegionPoint,
    },
    Zooming {
        last: RegionPoint,
        anchor: RegionPoint,
    },
    MovingBackdrop {
        last: Option<RegionPoint>,
        original_offset: [f32; 2],
        modal: bool,
    },
    DraggingGizmo {
        node: i32,
        handle: String,
        start_pixel: [f32; 2],
        gesture: u64,
    },
    LazyConnecting {
        kind: LazyConnectKind,
        from_node: i32,
        origin: [f32; 2],
        pointer: RegionPoint,
    },
    ChangingFactor {
        start_x: f32,
        factor: f32,
    },
    SamplingBackdrop,
    Annotating(AnnotationGesture),
}

pub fn select_mode_held(modifiers: KeyModifiers) -> SelectMode {
    if modifiers.control || modifiers.command {
        return SelectMode::Subtract;
    }

    if modifiers.shift { SelectMode::Extend } else { SelectMode::Set }
}

fn travelled(start: RegionPoint, point: RegionPoint) -> bool {
    let delta_x = point.x - start.x;
    let delta_y = point.y - start.y;

    delta_x * delta_x + delta_y * delta_y > DRAG_THRESHOLD_POINTS * DRAG_THRESHOLD_POINTS
}

fn begin_link(
    snapshot: &NodeEditorSnapshot,
    node: i32,
    socket: &str,
    is_input: bool,
    pointer: RegionPoint,
) -> Option<CanvasGesture> {
    let drawn = snapshot
        .node(node)?
        .sockets
        .iter()
        .find(|candidate| candidate.identifier == socket && candidate.is_input == is_input)?;

    if is_input
        && let Some(existing) =
            snapshot.links.iter().rev().find(|link| link.to_node == node && link.to_socket == socket)
        && let Some(source) = snapshot.node(existing.from_node).and_then(|from| {
            from.sockets.iter().find(|candidate| candidate.identifier == existing.from_socket && !candidate.is_input)
        })
    {
        return Some(CanvasGesture::Linking {
            from: OwnedSocketEnd { node: existing.from_node, socket: existing.from_socket.clone() },
            from_input: false,
            origin: source.tree_point,
            socket_type: source.socket_type.clone(),
            picked_up: Some(OwnedSocketEnd { node, socket: socket.to_owned() }),
            pointer,
        });
    }

    Some(CanvasGesture::Linking {
        from: OwnedSocketEnd { node, socket: socket.to_owned() },
        from_input: is_input,
        origin: drawn.tree_point,
        socket_type: drawn.socket_type.clone(),
        picked_up: None,
        pointer,
    })
}

pub fn sweep_of_tool(tool: NodeTool, modifiers: KeyModifiers) -> Option<(SweepKind, SelectMode)> {
    let held = select_mode_held(modifiers);

    match tool {
        NodeTool::Tweak => (held == SelectMode::Set && !modifiers.option).then_some((SweepKind::Box, SelectMode::Set)),
        NodeTool::SelectBox => Some((SweepKind::Box, held)),
        NodeTool::SelectCircle => Some((SweepKind::Circle, held)),
        NodeTool::SelectLasso => Some((SweepKind::Lasso, held)),
        NodeTool::LinksCut => Some((SweepKind::Path(PathTool::CutLinks), SelectMode::Set)),
        NodeTool::LinksMute => Some((SweepKind::Path(PathTool::MuteLinks), SelectMode::Set)),
        NodeTool::AddReroute => Some((SweepKind::Path(PathTool::AddReroute), SelectMode::Set)),
        NodeTool::Annotate | NodeTool::AnnotateLine | NodeTool::AnnotatePolygon | NodeTool::AnnotateEraser => None,
    }
}

pub struct DragStart<'start> {
    pub snapshot: &'start NodeEditorSnapshot,
    pub start: RegionPoint,
    pub spot: &'start CanvasSpot,
    pub modifiers: KeyModifiers,
    pub pointer: RegionPoint,
    pub sweep: Option<(SweepKind, SelectMode)>,
}

pub fn begin_drag(drag: &DragStart<'_>, commands: &mut Vec<NodeEditorOperator>) -> Option<CanvasGesture> {
    let DragStart { snapshot, start, spot, modifiers, pointer, sweep } = drag;
    let sweeping = |(kind, mode): (SweepKind, SelectMode)| CanvasGesture::Sweeping {
        kind,
        mode,
        start: *start,
        points: vec![*start],
    };

    if let Some(chosen) = sweep {
        return Some(sweeping(*chosen));
    }

    match spot {
        CanvasSpot::Socket { node, socket, is_input } => begin_link(snapshot, *node, socket, *is_input, *pointer),
        CanvasSpot::Resize { node } => {
            let width = snapshot.node(*node)?.rect.width;

            Some(CanvasGesture::Resizing { node: *node, start_x: start.x, start_width: width, width })
        }
        CanvasSpot::Empty if modifiers.option && (modifiers.command || modifiers.control) => {
            Some(sweeping((SweepKind::Lasso, if modifiers.shift { SelectMode::Subtract } else { SelectMode::Extend })))
        }
        CanvasSpot::Empty => None,
        CanvasSpot::CollapseToggle { node }
        | CanvasSpot::ViewerToggle { node }
        | CanvasSpot::SyncToggle { node }
        | CanvasSpot::Header { node }
        | CanvasSpot::Body { node } => {
            let selected = snapshot.node(*node).is_some_and(|found| found.selected);
            let nodes = if selected {
                Vec::new()
            } else {
                commands.push(NodeEditorOperator::SelectClick { node: Some(*node), extend: false, deselect_all: true });
                vec![*node]
            };

            Some(CanvasGesture::Moving {
                start: *start,
                offset: [0.0, 0.0],
                nodes,
                modal: false,
                detach_links: modifiers.option,
                added: false,
            })
        }
    }
}

pub fn click_operator(spot: &CanvasSpot, modifiers: KeyModifiers) -> NodeEditorOperator {
    let extend = modifiers.shift;
    let views = modifiers.shift && (modifiers.control || modifiers.command);

    match spot {
        CanvasSpot::ViewerToggle { node } => NodeEditorOperator::ToggleViewer { node: *node },
        CanvasSpot::SyncToggle { node } => NodeEditorOperator::SocketsSync { node: *node },
        CanvasSpot::CollapseToggle { node } => NodeEditorOperator::CollapseToggle { node: *node },
        CanvasSpot::Body { node } | CanvasSpot::Header { node } if views => {
            NodeEditorOperator::LinkViewer { node: *node }
        }
        CanvasSpot::Socket { node, .. }
        | CanvasSpot::Resize { node }
        | CanvasSpot::Body { node }
        | CanvasSpot::Header { node } => {
            NodeEditorOperator::SelectClick { node: Some(*node), extend, deselect_all: !extend }
        }
        CanvasSpot::Empty => NodeEditorOperator::SelectClick {
            node: None,
            extend: false,
            deselect_all: !modifiers.shift && !modifiers.control && !modifiers.command && !modifiers.option,
        },
    }
}

pub fn double_click_operator(snapshot: &NodeEditorSnapshot, spot: &CanvasSpot) -> Option<NodeEditorOperator> {
    match spot {
        CanvasSpot::Body { node } | CanvasSpot::Header { node } => {
            let group = snapshot.node(*node)?.group?;

            Some(NodeEditorOperator::EnterGroup { group, node: *node })
        }
        CanvasSpot::Empty if snapshot.header.inside_group => Some(NodeEditorOperator::ExitGroup),
        _ => None,
    }
}

pub fn move_gesture(gesture: &mut CanvasGesture, point: RegionPoint, view: &mut NodeView) {
    match gesture {
        CanvasGesture::Moving { start, offset, .. } => {
            *offset = [(point.x - start.x) / view.zoom, (start.y - point.y) / view.zoom];
        }
        CanvasGesture::Transforming { pointer, .. }
        | CanvasGesture::Linking { pointer, .. }
        | CanvasGesture::LazyConnecting { pointer, .. } => *pointer = point,
        CanvasGesture::ChangingFactor { start_x, factor } => {
            *factor = ((point.x - *start_x) * 0.005).clamp(-1.0, 1.0);
        }
        CanvasGesture::Resizing { start_x, start_width, width, .. } => {
            *width = (*start_width + (point.x - *start_x) / view.zoom).max(SMALLEST_NODE_WIDTH);
        }
        CanvasGesture::Sweeping { kind: SweepKind::Box, points, .. } => {
            points.truncate(1);
            points.push(point);
        }
        CanvasGesture::Sweeping { points, .. } => points.push(point),
        CanvasGesture::Panning { last } => {
            view.pan_by(point.x - last.x, point.y - last.y);
            *last = point;
        }
        CanvasGesture::Zooming { last, anchor } => {
            let factor = 1.0 + ((point.x - last.x) - (point.y - last.y)) * ZOOM_DRAG_FACTOR;

            view.zoom_by(factor.max(0.1), *anchor);
            *last = point;
        }
        CanvasGesture::Pending { .. }
        | CanvasGesture::MovingBackdrop { .. }
        | CanvasGesture::DraggingGizmo { .. }
        | CanvasGesture::SamplingBackdrop
        | CanvasGesture::Annotating(_) => {}
    }
}

pub fn lazy_connect_operator(
    snapshot: &NodeEditorSnapshot,
    view: &NodeView,
    gesture: &CanvasGesture,
) -> Option<NodeEditorOperator> {
    let CanvasGesture::LazyConnecting { kind, from_node, pointer, .. } = gesture else { return None };

    let target = match locate_canvas_spot(snapshot, view.tree_point(*pointer), view.zoom) {
        CanvasSpot::Body { node } | CanvasSpot::Header { node } | CanvasSpot::Socket { node, .. }
            if node != *from_node =>
        {
            node
        }
        _ => return None,
    };

    Some(match kind {
        LazyConnectKind::Connect => NodeEditorOperator::LazyConnect { from: *from_node, to: target },
        LazyConnectKind::Mix => NodeEditorOperator::LazyMix { from: *from_node, to: target },
    })
}

pub fn pending_has_travelled(gesture: &CanvasGesture, point: RegionPoint) -> bool {
    matches!(gesture, CanvasGesture::Pending { start, .. } if travelled(*start, point))
}

pub fn finish_link(
    snapshot: &NodeEditorSnapshot,
    view: &NodeView,
    gesture: &CanvasGesture,
    point: RegionPoint,
) -> Option<NodeEditorOperator> {
    let CanvasGesture::Linking { from, from_input, picked_up, .. } = gesture else { return None };

    let target = match locate_canvas_spot(snapshot, view.tree_point(point), view.zoom) {
        CanvasSpot::Socket { node, socket, is_input } if is_input != *from_input && node != from.node => {
            Some(OwnedSocketEnd { node, socket })
        }
        _ => None,
    };

    match (target, picked_up) {
        (Some(target), _) => {
            let (output, input) = if *from_input { (target, from.clone()) } else { (from.clone(), target) };
            let picked = picked_up.clone().filter(|picked| *picked != input);

            Some(NodeEditorOperator::Link { from: output, to: input, picked_up: picked })
        }
        (None, Some(picked)) => Some(NodeEditorOperator::Unlink { to: picked.clone() }),
        (None, None) => None,
    }
}

pub fn transform_operator(gesture: &CanvasGesture) -> Option<NodeEditorOperator> {
    let CanvasGesture::Transforming { kind, start, centre, centre_tree, pointer } = gesture else { return None };

    let start_from = [start.x - centre.x, start.y - centre.y];
    let now_from = [pointer.x - centre.x, pointer.y - centre.y];
    let angle_radians = start_from[1].atan2(start_from[0]) - now_from[1].atan2(now_from[0]);
    let scale = now_from[0].hypot(now_from[1]) / start_from[0].hypot(start_from[1]).max(1.0);

    Some(match kind {
        CanvasTransformKind::Rotate => {
            NodeEditorOperator::TransformLocations { center: *centre_tree, angle_radians, scale: 1.0 }
        }
        CanvasTransformKind::Scale => {
            NodeEditorOperator::TransformLocations { center: *centre_tree, angle_radians: 0.0, scale }
        }
    })
}

pub fn sweep_operator(gesture: &CanvasGesture, view: &NodeView) -> Option<NodeEditorOperator> {
    let CanvasGesture::Sweeping { kind, mode, start, points } = gesture else { return None };

    let tree_points: Vec<[f32; 2]> = points.iter().map(|point| view.tree_point(*point)).collect();

    match kind {
        SweepKind::Box => {
            let end = points.last().copied().unwrap_or(*start);

            Some(NodeEditorOperator::SelectBox {
                corners: [view.tree_point(*start), view.tree_point(end)],
                mode: *mode,
            })
        }
        SweepKind::Lasso if tree_points.len() > 1 => {
            Some(NodeEditorOperator::SelectLasso { points: tree_points, mode: *mode })
        }
        SweepKind::Path(tool) if tree_points.len() > 1 && tree_points.iter().any(|point| *point != tree_points[0]) => {
            Some(NodeEditorOperator::PathEdit { tool: *tool, points: tree_points })
        }
        _ => None,
    }
}

pub fn circle_operator(point: RegionPoint, mode: SelectMode, view: &NodeView) -> NodeEditorOperator {
    NodeEditorOperator::SelectCircle { center: view.tree_point(point), radius: CIRCLE_RADIUS_POINTS / view.zoom, mode }
}

pub fn box_rect(start: RegionPoint, pointer: RegionPoint) -> PointRect {
    PointRect::new(
        start.x.min(pointer.x),
        start.y.min(pointer.y),
        (pointer.x - start.x).abs(),
        (pointer.y - start.y).abs(),
    )
}

pub fn dragged_link_of(gesture: &CanvasGesture, view: &NodeView) -> Option<DraggedLink> {
    if let CanvasGesture::LazyConnecting { origin, pointer, .. } = gesture {
        let origin_point = view.region_point(origin[0], origin[1]);

        return Some(DraggedLink { start: origin_point, end: *pointer, socket_type: "RGBA".to_owned() });
    }

    let CanvasGesture::Linking { origin, socket_type, pointer, from_input, .. } = gesture else { return None };

    let origin_point = view.region_point(origin[0], origin[1]);
    let (start, end) = if *from_input { (*pointer, origin_point) } else { (origin_point, *pointer) };

    Some(DraggedLink { start, end, socket_type: socket_type.clone() })
}
