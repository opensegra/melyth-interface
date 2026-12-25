use crate::hit_path::hit_list::HitList;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_pass::LayoutPass;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::recorded_leaf::RecordedLeaf;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use melyth_foundation::data_block_store::Store;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RecordedRegion {
    pub laid_out: LaidOutRegion,
    pub leaves: Vec<RecordedLeaf>,
}

impl LayoutPass<'_> {
    pub fn record_leaf(
        &mut self,
        node: &PanelRow,
        rect: PointRect,
        (split_here, neighbours): (bool, AlignedNeighbours),
        (draw_start, hit_start): (usize, usize),
    ) {
        let leaf = RecordedLeaf {
            leaf: node.clone(),
            rect,
            split_here,
            neighbours,
            inactive: self.inactive,
            pulldown: self.pulldown,
            tooltip_override: self.tooltip_override.clone(),
            scroll_y_points: self.scroll_y_points,
            draw_range: draw_start..self.draw.items.len(),
            hit_range: hit_start..self.hits.targets.len(),
        };

        if let Some(recorded) = self.recorded.as_mut() {
            recorded.push(leaf);
        }
    }
}

pub fn repaint_recorded_leaf(recorded: &RecordedLeaf, context: &mut LeafPaintContext<'_>) -> LaidOutRegion {
    let metrics = InterfaceMetrics::from_theme(context.theme);
    let line_metrics = context.atlas.line_metrics(metrics.text_size);
    let mut pass = LayoutPass {
        values: context.values,
        states: context.states,
        theme: context.theme,
        atlas: context.atlas,
        metrics,
        property_split: context.property_split,
        scroll_y_points: recorded.scroll_y_points,
        visible_height_points: f32::MAX,
        text_ascent_points: line_metrics.ascent_points,
        text_descent_points: line_metrics.descent_points,
        draw: DrawList { background: None, items: Vec::new() },
        hits: HitList { targets: Store::new() },
        scratch_text: String::new(),
        tooltip_override: recorded.tooltip_override.clone(),
        inactive: recorded.inactive,
        pulldown: recorded.pulldown,
        reordering: PanelReordering::Fixed,
        recorded: None,
        presented: RowLook::PLAIN,
        heading: None,
    };

    pass.place_node(&recorded.leaf, recorded.rect, recorded.split_here, recorded.neighbours);

    LaidOutRegion { draw: pass.draw, hits: pass.hits, content_height_points: recorded.rect.height }
}
