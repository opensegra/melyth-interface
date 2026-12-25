use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetStates;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_layout::record_region;
use crate::layout::region_view::RegionView;
use crate::panels::panel_row::{PanelLayout, RegionLayout};
use crate::region::properties_part_tree::{PanelPlan, PlacedPanel, RecordedPanel};
use crate::tree::kept_region::RegionInputs;

#[derive(Clone, PartialEq)]
pub(super) struct TabPanelCacheKey {
    states: WidgetStates,
    theme: InterfaceTheme,
    view: RegionView,
    reordering: PanelReordering,
    property_split: bool,
    layout_revision: u64,
    values_revision: u64,
}

impl TabPanelCacheKey {
    pub fn of(inputs: &RegionInputs<'_>, layout_revision: u64, values_revision: u64) -> Self {
        Self {
            states: inputs.states.clone(),
            theme: *inputs.theme,
            view: *inputs.view,
            reordering: inputs.reordering,
            property_split: inputs.layout.property_split,
            layout_revision,
            values_revision,
        }
    }
}

#[derive(Clone)]
pub(super) struct CachedTabPanels {
    pub key: TabPanelCacheKey,
    pub panels: Vec<RecordedPanel>,
}

#[derive(Clone, PartialEq)]
pub struct PanelPlacementInputs {
    states: WidgetStates,
    theme: InterfaceTheme,
    view: RegionView,
    reordering: PanelReordering,
    property_split: bool,
    tab: Option<PropertiesTab>,
    reads_revision: u64,
}

impl PanelPlacementInputs {
    pub fn of(inputs: &RegionInputs<'_>, tab: Option<PropertiesTab>, reads_revision: u64) -> PanelPlacementInputs {
        PanelPlacementInputs {
            states: inputs.states.clone(),
            theme: *inputs.theme,
            view: *inputs.view,
            reordering: inputs.reordering,
            property_split: inputs.layout.property_split,
            tab,
            reads_revision,
        }
    }
}

pub fn kept_panel_plans(held_count: usize) -> Vec<PanelPlan> {
    (0..held_count).map(|position| PanelPlan::Kept { position }).collect()
}

pub fn panel_plans(
    held: &[PlacedPanel],
    inputs: &RegionInputs<'_>,
    replaces_every_panel: bool,
    atlas: &mut TextMeasure,
) -> Vec<PanelPlan> {
    let mut plans = Vec::with_capacity(inputs.layout.panels.len());
    let mut top_points = 0.0;

    for (position, layout) in inputs.layout.panels.iter().enumerate() {
        let kept = held
            .get(position)
            .filter(|panel| !replaces_every_panel && panel.layout == *layout && panel.top_points == top_points);

        if let Some(panel) = kept {
            top_points += panel.height_points;
            plans.push(PanelPlan::Kept { position });
            continue;
        }

        let recorded = record_panel(layout, top_points, inputs, atlas);

        top_points += recorded.recorded.laid_out.content_height_points;
        plans.push(PanelPlan::Recorded(Box::new(recorded)));
    }

    plans
}

fn record_panel(
    layout: &PanelLayout,
    top_points: f32,
    inputs: &RegionInputs<'_>,
    atlas: &mut TextMeasure,
) -> RecordedPanel {
    let alone = RegionLayout { panels: vec![layout.clone()].into(), property_split: inputs.layout.property_split };
    let view = RegionView { scroll_y_points: inputs.view.scroll_y_points - top_points, ..*inputs.view };
    let recorded = record_region(&alone, inputs.values, inputs.states, inputs.theme, &view, atlas, inputs.reordering);
    let layout = alone.panels.into_vec().pop().unwrap_or_else(|| layout.clone());

    RecordedPanel { layout, top_points, recorded }
}
