use crate::hit_path::hit_list::HitList;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_pass::LayoutPass;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::node_size_estimate::estimate_height;
use crate::layout::panel_reordering::PanelReordering;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_theme::interface_scale::{InterfaceScaleRoots, reference_scale_roots};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeafNeighbours {
    pub left: bool,
    pub right: bool,
    pub above: bool,
    pub below: bool,
}

impl LeafNeighbours {
    pub fn in_row(index: usize, count: usize) -> LeafNeighbours {
        LeafNeighbours { left: index > 0, right: index + 1 < count, above: false, below: false }
    }

    pub fn in_column(index: usize, count: usize) -> LeafNeighbours {
        LeafNeighbours { left: false, right: false, above: index > 0, below: index + 1 < count }
    }
}

pub fn is_layout_leaf(node: &PanelRow) -> bool {
    matches!(
        node,
        PanelRow::Property { .. }
            | PanelRow::Operator { .. }
            | PanelRow::Label { .. }
            | PanelRow::StyledLabel { .. }
            | PanelRow::Separator
            | PanelRow::Picture { .. }
            | PanelRow::Scope { .. }
            | PanelRow::Progress { .. }
            | PanelRow::ColourRamp { .. }
            | PanelRow::CurveMapping { .. }
    )
}

pub fn measure_layout_leaf(leaf: &PanelRow, property_split: bool, theme: &InterfaceTheme) -> f32 {
    let metrics = InterfaceMetrics::from_theme(theme);

    estimate_height(leaf, property_split, property_split, &metrics)
}

pub fn paint_layout_leaf_into(
    leaf: &PanelRow,
    rect: PointRect,
    neighbours: LeafNeighbours,
    context: &mut LeafPaintContext<'_>,
    draw: &mut DrawList,
    hits: &mut HitList,
) {
    let roots = reference_scale_roots();
    let zoomed_roots = InterfaceScaleRoots { ui_scale_factor: roots.ui_scale_factor * context.zoom, ..roots };
    let metrics = InterfaceMetrics::from_scale_roots(zoomed_roots, context.theme.text_size_points * context.zoom);
    let line_metrics = context.atlas.line_metrics(metrics.text_size);
    let mut pass = LayoutPass {
        values: context.values,
        states: context.states,
        theme: context.theme,
        atlas: context.atlas,
        metrics,
        property_split: context.property_split,
        scroll_y_points: 0.0,
        visible_height_points: f32::MAX,
        text_ascent_points: line_metrics.ascent_points,
        text_descent_points: line_metrics.descent_points,
        draw: std::mem::take(draw),
        hits: std::mem::take(hits),
        scratch_text: String::new(),
        tooltip_override: None,
        inactive: false,
        pulldown: false,
        reordering: PanelReordering::Fixed,
        recorded: None,
        presented: RowLook::PLAIN,
        heading: None,
    };
    let aligned = AlignedNeighbours {
        left: neighbours.left,
        right: neighbours.right,
        above: neighbours.above,
        below: neighbours.below,
    };

    pass.place_node(leaf, rect, context.property_split, aligned);
    *draw = pass.draw;
    *hits = pass.hits;
}

pub fn paint_layout_leaf(
    leaf: &PanelRow,
    rect: PointRect,
    neighbours: LeafNeighbours,
    context: &mut LeafPaintContext<'_>,
) -> LaidOutRegion {
    let mut draw = DrawList { background: None, items: Vec::new() };
    let mut hits = HitList { targets: Store::new() };

    paint_layout_leaf_into(leaf, rect, neighbours, context, &mut draw, &mut hits);

    LaidOutRegion { draw, hits, content_height_points: rect.height }
}
