use crate::node_editor::node_editor_snapshot::{DrawnNode, NodeEditorSnapshot, NodeShape};

pub const SOCKET_HIT_RADIUS: f32 = 10.0;
pub const RESIZE_MARGIN: f32 = 4.0;
pub const NODE_HEADER_HEIGHT: f32 = 20.0;

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasSpot {
    Socket { node: i32, socket: String, is_input: bool },
    Resize { node: i32 },
    CollapseToggle { node: i32 },
    ViewerToggle { node: i32 },
    SyncToggle { node: i32 },
    Header { node: i32 },
    Body { node: i32 },
    Empty,
}

fn socket_at(node: &DrawnNode, tree_x: f32, tree_y: f32, reach: f32) -> Option<CanvasSpot> {
    node.sockets
        .iter()
        .find(|socket| {
            let delta_x = tree_x - socket.tree_point[0];
            let delta_y = tree_y - socket.tree_point[1];

            delta_x * delta_x + delta_y * delta_y <= reach * reach
        })
        .map(|socket| CanvasSpot::Socket {
            node: node.identifier,
            socket: socket.identifier.clone(),
            is_input: socket.is_input,
        })
}

fn spot_in_node(node: &DrawnNode, tree_x: f32, tree_y: f32) -> Option<CanvasSpot> {
    let rect = node.rect;
    let widened = tree_x >= rect.left - RESIZE_MARGIN
        && tree_x <= rect.right() + RESIZE_MARGIN
        && tree_y <= rect.top
        && tree_y >= rect.bottom();
    if !widened {
        return None;
    }

    let identifier = node.identifier;
    if node.shape != NodeShape::Reroute && !node.collapsed && tree_x >= rect.right() - RESIZE_MARGIN {
        return Some(CanvasSpot::Resize { node: identifier });
    }
    if node.shape == NodeShape::Frame {
        return (tree_y >= rect.top - NODE_HEADER_HEIGHT).then_some(CanvasSpot::Header { node: identifier });
    }
    if node.shape == NodeShape::Reroute || tree_y < rect.top - NODE_HEADER_HEIGHT {
        return Some(CanvasSpot::Body { node: identifier });
    }

    let right_slot = tree_x >= rect.right() - NODE_HEADER_HEIGHT;
    let spot = if node.viewer_active.is_some() && right_slot {
        CanvasSpot::ViewerToggle { node: identifier }
    } else if node.syncs_sockets && right_slot {
        CanvasSpot::SyncToggle { node: identifier }
    } else if tree_x <= rect.left + NODE_HEADER_HEIGHT {
        CanvasSpot::CollapseToggle { node: identifier }
    } else {
        CanvasSpot::Header { node: identifier }
    };

    Some(spot)
}

pub fn locate_canvas_spot(snapshot: &NodeEditorSnapshot, tree_point: [f32; 2], zoom: f32) -> CanvasSpot {
    let [tree_x, tree_y] = tree_point;
    let reach = SOCKET_HIT_RADIUS.max(SOCKET_HIT_RADIUS / zoom.max(0.01) * 0.6);

    for node in snapshot.nodes.iter().rev().filter(|node| node.shape != NodeShape::Frame) {
        if let Some(spot) = socket_at(node, tree_x, tree_y, reach) {
            return spot;
        }
    }

    snapshot.nodes.iter().rev().find_map(|node| spot_in_node(node, tree_x, tree_y)).unwrap_or(CanvasSpot::Empty)
}
