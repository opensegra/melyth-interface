use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{DrawItem, DrawList};
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_pass::LayoutPass;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::recorded_region::RecordedRegion;
use crate::layout::region_view::RegionView;
use crate::panels::panel_row::RegionLayout;
use crate::panels::row_look::RowLook;
use melyth_foundation::data_block_store::Store;

const EXPECTED_DRAW_ITEMS_PER_PANEL: usize = 48;
const EXPECTED_HITS_PER_PANEL: usize = 12;

pub fn lay_out_region(
    layout: &RegionLayout,
    values: &HashMap<String, ShownValue>,
    states: &WidgetStates,
    theme: &InterfaceTheme,
    view: &RegionView,
    atlas: &mut TextMeasure,
    reordering: PanelReordering,
) -> LaidOutRegion {
    run_region_pass((layout, values, states, theme, view), atlas, reordering, false).laid_out
}

pub fn record_region(
    layout: &RegionLayout,
    values: &HashMap<String, ShownValue>,
    states: &WidgetStates,
    theme: &InterfaceTheme,
    view: &RegionView,
    atlas: &mut TextMeasure,
    reordering: PanelReordering,
) -> RecordedRegion {
    run_region_pass((layout, values, states, theme, view), atlas, reordering, true)
}

fn run_region_pass(
    (layout, values, states, theme, view): (
        &RegionLayout,
        &HashMap<String, ShownValue>,
        &WidgetStates,
        &InterfaceTheme,
        &RegionView,
    ),
    atlas: &mut TextMeasure,
    reordering: PanelReordering,
    records: bool,
) -> RecordedRegion {
    let metrics = InterfaceMetrics::from_theme(theme);
    let line_metrics = atlas.line_metrics(metrics.text_size);
    let panel_count = layout.panels.len().max(1);
    let mut draw = DrawList { background: Some(theme.region_background), items: Vec::new() };

    draw.items.reserve(panel_count * EXPECTED_DRAW_ITEMS_PER_PANEL);
    draw.push(DrawItem::ClipPush(PointRect::new(0.0, 0.0, view.width_points, view.height_points)));

    let mut pass = LayoutPass {
        values,
        states,
        theme,
        atlas,
        metrics,
        property_split: layout.property_split,
        scroll_y_points: view.scroll_y_points,
        visible_height_points: view.height_points,
        text_ascent_points: line_metrics.ascent_points,
        text_descent_points: line_metrics.descent_points,
        draw,
        hits: HitList { targets: Store::with_capacity(panel_count * EXPECTED_HITS_PER_PANEL) },
        scratch_text: String::new(),
        tooltip_override: None,
        inactive: false,
        pulldown: false,
        reordering,
        recorded: records.then(Vec::new),
        presented: RowLook::PLAIN,
        heading: None,
    };

    let content_height_points = pass.place_panels(&layout.panels, view.width_points);

    pass.draw.push(DrawItem::ClipPop);

    RecordedRegion {
        laid_out: LaidOutRegion { draw: pass.draw, hits: pass.hits, content_height_points },
        leaves: pass.recorded.unwrap_or_default(),
    }
}
