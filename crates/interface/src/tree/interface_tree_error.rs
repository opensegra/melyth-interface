use thiserror::Error;

use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::node_id::InterfaceNodeId;

#[derive(Debug, Error, PartialEq)]
pub enum InterfaceTreeError {
    #[error("node {0:?} was removed. Look the node up again from its owner instead of keeping its id")]
    StaleNode(InterfaceNodeId),
    #[error("a {child:?} cannot be placed under a {parent:?}. Widgets go in a panel or layout inside a region")]
    ChildNotAllowed { parent: InterfaceNodeKind, child: InterfaceNodeKind },
    #[error("node {0:?} is not a region. Pass the region that owns the instance buffer")]
    NotARegion(InterfaceNodeId),
}
