use crate::tree::node_id::{NO_NODE_INDEX, TreePartId};
use crate::tree::node_rect::TreeNodeRect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum InterfaceNodeKind {
    Window,
    Workspace,
    Area,
    Region,
    Panel,
    Layout,
    Row,
    Widget,
    ViewportLayer,
}

impl InterfaceNodeKind {
    pub fn accepts_child(self, child: InterfaceNodeKind) -> bool {
        match self {
            InterfaceNodeKind::Window => child == InterfaceNodeKind::Workspace,
            InterfaceNodeKind::Workspace => child == InterfaceNodeKind::Area,
            InterfaceNodeKind::Area => matches!(child, InterfaceNodeKind::Region | InterfaceNodeKind::ViewportLayer),
            InterfaceNodeKind::Region => {
                matches!(
                    child,
                    InterfaceNodeKind::Panel
                        | InterfaceNodeKind::Layout
                        | InterfaceNodeKind::Row
                        | InterfaceNodeKind::Widget
                )
            }
            InterfaceNodeKind::Panel | InterfaceNodeKind::Layout => {
                matches!(child, InterfaceNodeKind::Layout | InterfaceNodeKind::Row | InterfaceNodeKind::Widget)
            }
            InterfaceNodeKind::Row => child == InterfaceNodeKind::Widget,
            InterfaceNodeKind::Widget | InterfaceNodeKind::ViewportLayer => false,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeRevisions {
    pub content: u32,
    pub layout: u32,
    pub paint: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct InterfaceNode {
    pub parent: u32,
    pub first_child: u32,
    pub last_child: u32,
    pub next_sibling: u32,
    pub region_slot: u32,
    pub instance_start: u32,
    pub generation: u32,
    pub part: TreePartId,
    pub rect: TreeNodeRect,
    pub revisions: NodeRevisions,
    pub instance_count: u16,
    pub kind: InterfaceNodeKind,
    pub needs_layout: bool,
}

impl InterfaceNode {
    pub fn new_child(kind: InterfaceNodeKind, parent: u32, part: TreePartId, generation: u32) -> InterfaceNode {
        InterfaceNode {
            parent,
            first_child: NO_NODE_INDEX,
            last_child: NO_NODE_INDEX,
            next_sibling: NO_NODE_INDEX,
            region_slot: NO_NODE_INDEX,
            instance_start: 0,
            generation,
            part,
            rect: TreeNodeRect::default(),
            revisions: NodeRevisions::default(),
            instance_count: 0,
            kind,
            needs_layout: true,
        }
    }
}
