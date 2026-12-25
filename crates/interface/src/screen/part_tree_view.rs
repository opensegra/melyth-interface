use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::layout::region_frame::RegionType;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::node_id::InterfaceNodeId;
use crate::tree::region_tree::RegionPiece;
use crate::tree::sectioned_part_tree::SectionedPartTree;

const NOT_MOVED: RegionPoint = RegionPoint { x: 0.0, y: 0.0 };

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawnSubtree {
    pub region: RegionType,
    pub node: InterfaceNodeId,
    pub moved_by: RegionPoint,
    pub clip: Option<PointRect>,
}

pub struct PartTreeView<'part> {
    pub tree: &'part InterfaceTree<RegionPiece>,
    pub drawn: Vec<DrawnSubtree>,
    pub background: Option<Rgba>,
    pub canvas: Option<InterfaceNodeId>,
}

impl PartTreeView<'_> {
    pub fn of_sections(sectioned: &SectionedPartTree, background: Option<Rgba>) -> PartTreeView<'_> {
        let drawn = sectioned
            .drawn_sections()
            .map(|(region, node)| DrawnSubtree { region, node, moved_by: NOT_MOVED, clip: None })
            .collect();

        PartTreeView { tree: sectioned.tree(), drawn, background, canvas: sectioned.canvas() }
    }
}
