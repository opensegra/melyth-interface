use crate::tree::interface_tree::NO_READ_KEYS;
use std::collections::HashMap;

use crate::hit_path::hit_list::HitTarget;
use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;

use crate::components::widget_mark::WidgetMark;
use crate::fields::panel_field::{PanelField, known_field_key};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::recorded_leaf::RecordedLeaf;
use crate::layout::recorded_region::{RecordedRegion, repaint_recorded_leaf};
use crate::tree::blast_radius::BlastRadius;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::widget_content::WidgetContent;
use crate::tree::widget_reads::WidgetReads;

#[derive(Clone, Debug, PartialEq)]
pub enum RegionPiece {
    Decoration { marks: Vec<WidgetMark> },
    Leaf { recorded: Box<RecordedLeaf> },
}

impl WidgetContent for RegionPiece {
    type Item = WidgetMark;
    type PaintContext<'frame> = LeafPaintContext<'frame>;

    fn measure_height(&self, _width: f32, _context: &mut LeafPaintContext<'_>) -> f32 {
        match self {
            RegionPiece::Decoration { .. } => 0.0,
            RegionPiece::Leaf { recorded } => recorded.rect.height,
        }
    }

    fn paint_items(&self, _rect: TreeNodeRect, context: &mut LeafPaintContext<'_>, items: &mut Vec<WidgetMark>) {
        match self {
            RegionPiece::Decoration { marks } => items.extend(marks.iter().cloned()),
            RegionPiece::Leaf { recorded } => {
                let painted = repaint_recorded_leaf(recorded, context);

                items.extend(painted.draw.items.into_iter().map(WidgetMark::Draw));
                items.extend(painted.hits.targets.into_iter().map(|target| WidgetMark::Hit(Box::new(target))));
            }
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct PieceSlices {
    draw_start: usize,
    draw_count: usize,
    hit_start: usize,
    hit_count: usize,
}

#[derive(Clone)]
pub struct RegionTree {
    tree: InterfaceTree<RegionPiece>,
    pieces: Vec<InterfaceNodeId>,
    slices: Vec<PieceSlices>,
    piece_of_node: HashMap<u32, usize>,
    piece_reads: Vec<WidgetReads>,
    laid_out: LaidOutRegion,
    tracks_values: bool,
}

impl RegionTree {
    pub fn build(recorded: RecordedRegion) -> RegionTree {
        let RecordedRegion { laid_out, leaves } = recorded;
        let mut built = RegionTree {
            tree: InterfaceTree::with_capacity(leaves.len() * 2 + 8),
            pieces: Vec::new(),
            slices: Vec::new(),
            piece_of_node: HashMap::new(),
            piece_reads: Vec::new(),
            laid_out,
            tracks_values: true,
        };

        if built.add_pieces(leaves).is_err() {
            built.tree = InterfaceTree::default();
            built.pieces.clear();
            built.slices.clear();
            built.piece_of_node.clear();
            built.piece_reads.clear();
            built.tracks_values = false;
        }

        built
    }

    fn add_pieces(&mut self, leaves: Vec<RecordedLeaf>) -> Result<(), InterfaceTreeError> {
        let window = self.tree.add_window(TreePartId::REGION);
        let workspace = self.tree.add_container(window, InterfaceNodeKind::Workspace, TreePartId::REGION)?;
        let area = self.tree.add_container(workspace, InterfaceNodeKind::Area, TreePartId::REGION)?;
        let region = self.tree.add_container(area, InterfaceNodeKind::Region, TreePartId::REGION)?;
        let mut cursor = (0, 0);

        for leaf in leaves {
            let gap = (cursor.0..leaf.draw_range.start, cursor.1..leaf.hit_range.start);

            self.add_decoration(region, gap)?;
            cursor = (leaf.draw_range.end, leaf.hit_range.end);
            self.add_leaf(region, leaf)?;
        }

        let tail = (cursor.0..self.laid_out.draw.items.len(), cursor.1..self.laid_out.hits.targets.len());

        self.add_decoration(region, tail)
    }

    pub fn tracks_values(&self) -> bool {
        self.tracks_values
    }

    fn add_decoration(
        &mut self,
        region: InterfaceNodeId,
        (draws, hits): (std::ops::Range<usize>, std::ops::Range<usize>),
    ) -> Result<(), InterfaceTreeError> {
        if draws.is_empty() && hits.is_empty() {
            return Ok(());
        }

        let slices = PieceSlices {
            draw_start: draws.start,
            draw_count: draws.len(),
            hit_start: hits.start,
            hit_count: hits.len(),
        };
        let marks: Vec<WidgetMark> = self.laid_out.draw.items[draws]
            .iter()
            .cloned()
            .map(WidgetMark::Draw)
            .chain(self.laid_out.hits.targets[hits].iter().map(|target| WidgetMark::Hit(Box::new(target.clone()))))
            .collect();
        let widget = self.tree.add_widget(
            region,
            TreePartId::REGION,
            RegionPiece::Decoration { marks: marks.clone() },
            NO_READ_KEYS,
        )?;

        self.tree.seat_painted(widget, TreeNodeRect::default(), &marks);
        self.push_piece(widget, slices);

        Ok(())
    }

    fn add_leaf(&mut self, region: InterfaceNodeId, leaf: RecordedLeaf) -> Result<(), InterfaceTreeError> {
        let slices = PieceSlices {
            draw_start: leaf.draw_range.start,
            draw_count: leaf.draw_range.len(),
            hit_start: leaf.hit_range.start,
            hit_count: leaf.hit_range.len(),
        };
        let marks: Vec<WidgetMark> = self.laid_out.draw.items[leaf.draw_range.clone()]
            .iter()
            .cloned()
            .map(WidgetMark::Draw)
            .chain(self.laid_out.hits.targets[leaf.hit_range.clone()].iter().map(|target| WidgetMark::Hit(Box::new(target.clone()))))
            .collect();
        let keys: Vec<DataKey> = leaf.leaf.property_field().map(PanelField::key).into_iter().collect();
        let rect = TreeNodeRect { x: leaf.rect.x, y: leaf.rect.y, width: leaf.rect.width, height: leaf.rect.height };
        let control_id = self.laid_out.hits.targets[leaf.hit_range.clone()]
            .first()
            .map(|target| target.control_id.clone())
            .unwrap_or_default();
        let widget =
            self.tree.add_widget(region, TreePartId::REGION, RegionPiece::Leaf { recorded: Box::new(leaf) }, &keys)?;

        self.piece_reads.push(WidgetReads { control_id, reads: keys });

        self.tree.seat_painted(widget, rect, &marks);
        self.push_piece(widget, slices);

        Ok(())
    }

    fn push_piece(&mut self, widget: InterfaceNodeId, slices: PieceSlices) {
        self.piece_of_node.insert(widget.index, self.pieces.len());
        self.pieces.push(widget);
        self.slices.push(slices);
    }

    pub fn repaint_paths(&mut self, changed_paths: &[&str], context: &mut LeafPaintContext<'_>) -> BlastRadius {
        let changed: Vec<DataKey> = changed_paths.iter().filter_map(|path| known_field_key(path)).collect();
        if changed.is_empty() {
            return BlastRadius::default();
        }

        let mut readers: Vec<u32> = changed
            .iter()
            .filter_map(|key| self.tree.readers_of_key.get(key))
            .flatten()
            .map(|reader| reader.node.index)
            .collect();
        let radius = self.tree.apply_change_set(&changed, |_, _, _| {}, context);

        readers.sort_unstable();
        readers.dedup();
        for reader in readers {
            if let Some(piece) = self.piece_of_node.get(&reader).copied() {
                self.replace_piece_output(piece);
            }
        }

        radius
    }

    fn replace_piece_output(&mut self, piece: usize) {
        let marks = self.tree.instances_of(self.pieces[piece].index);
        let draws: Vec<DrawItem> = marks
            .iter()
            .filter_map(|mark| if let WidgetMark::Draw(draw_item) = mark { Some(draw_item.clone()) } else { None })
            .collect();
        let hits: Vec<HitTarget> = marks
            .iter()
            .filter_map(|mark| if let WidgetMark::Hit(target) = mark { Some(target.as_ref().clone()) } else { None })
            .collect();
        let slices = self.slices[piece];
        let (draw_count, hit_count) = (draws.len(), hits.len());

        self.laid_out.draw.items.splice(slices.draw_start..slices.draw_start + slices.draw_count, draws);
        self.laid_out.hits.targets.splice(slices.hit_start..slices.hit_start + slices.hit_count, hits);
        self.slices[piece].draw_count = draw_count;
        self.slices[piece].hit_count = hit_count;

        if draw_count == slices.draw_count && hit_count == slices.hit_count {
            return;
        }

        for later in &mut self.slices[piece + 1..] {
            later.draw_start = later.draw_start + draw_count - slices.draw_count;
            later.hit_start = later.hit_start + hit_count - slices.hit_count;
        }
    }

    pub fn laid_out(&self) -> &LaidOutRegion {
        &self.laid_out
    }

    pub fn widget_reads(&self) -> &[WidgetReads] {
        &self.piece_reads
    }

    pub fn pieces(&self) -> usize {
        self.pieces.len()
    }
}
