use std::collections::HashMap;

use crate::hit_path::hit_list::WidgetStates;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::recorded_region::RecordedRegion;
use crate::layout::region_layout::record_region;
use crate::layout::region_view::RegionView;
use crate::panels::panel_row::RegionLayout;
use crate::tree::blast_radius::BlastRadius;
use crate::tree::region_tree::RegionTree;
use crate::tree::widget_reads::WidgetReads;

static EMPTY_REGION: std::sync::LazyLock<LaidOutRegion> = std::sync::LazyLock::new(LaidOutRegion::default);

pub struct RegionInputs<'frame> {
    pub layout: &'frame RegionLayout,
    pub values: &'frame HashMap<String, ShownValue>,
    pub states: &'frame WidgetStates,
    pub theme: &'frame InterfaceTheme,
    pub view: &'frame RegionView,
    pub reordering: PanelReordering,
}

#[derive(Clone, Copy, Debug)]
pub enum ChangedValues<'frame> {
    Listed(&'frame [String]),
    Compared,
}

#[derive(Clone, Copy, Debug)]
pub struct InputRevision<'frame> {
    pub layout: u64,
    pub changed_values: ChangedValues<'frame>,
}

#[derive(Clone, PartialEq)]
enum PlacedLayout {
    Copied(RegionLayout),
    Revision(u64),
}

impl Default for PlacedLayout {
    fn default() -> Self {
        PlacedLayout::Copied(RegionLayout::default())
    }
}

#[derive(Clone, PartialEq)]
struct PlacementInputs {
    layout: PlacedLayout,
    states: WidgetStates,
    theme: InterfaceTheme,
    view: RegionView,
    reordering: PanelReordering,
}

#[derive(Clone, Default)]
pub struct KeptRegion {
    layout: PlacedLayout,
    values: HashMap<String, ShownValue>,
    states: WidgetStates,
    theme: Option<InterfaceTheme>,
    view: RegionView,
    reordering: PanelReordering,
    tree: Option<RegionTree>,
    last_radius: BlastRadius,
    rebuilds: u64,
}

impl KeptRegion {
    pub fn laid_out(&mut self, inputs: RegionInputs<'_>, atlas: &mut TextMeasure) -> &LaidOutRegion {
        self.lay_out(inputs, None, atlas)
    }

    pub fn laid_out_revised(
        &mut self,
        inputs: RegionInputs<'_>,
        revision: InputRevision<'_>,
        atlas: &mut TextMeasure,
    ) -> &LaidOutRegion {
        self.lay_out(inputs, Some(revision), atlas)
    }

    fn lay_out(
        &mut self,
        inputs: RegionInputs<'_>,
        revision: Option<InputRevision<'_>>,
        atlas: &mut TextMeasure,
    ) -> &LaidOutRegion {
        let layout_revision = revision.map(|known| known.layout);
        let keeps_its_placement =
            self.tree.as_ref().is_some_and(RegionTree::tracks_values) && self.placed_with(&inputs, layout_revision);

        if !keeps_its_placement {
            let layout = match layout_revision {
                Some(known) => PlacedLayout::Revision(known),
                None => PlacedLayout::Copied(inputs.layout.clone()),
            };
            let wanted = PlacementInputs {
                layout,
                states: inputs.states.clone(),
                theme: *inputs.theme,
                view: *inputs.view,
                reordering: inputs.reordering,
            };

            self.place_now(wanted, inputs.layout, inputs.values, atlas);
        }

        if let Some(kept) = self.tree.as_mut().filter(|_| keeps_its_placement) {
            let mut context = LeafPaintContext {
                values: inputs.values,
                states: inputs.states,
                theme: inputs.theme,
                atlas,
                property_split: inputs.layout.property_split,
                zoom: 1.0,
            };
            let compared;
            let changed = match revision.map_or(ChangedValues::Compared, |known| known.changed_values) {
                ChangedValues::Listed(listed) => listed,
                ChangedValues::Compared => {
                    compared = changed_paths(&self.values, inputs.values);

                    compared.as_slice()
                }
            };
            let changed_paths: Vec<&str> = changed.iter().map(String::as_str).collect();

            self.last_radius = kept.repaint_paths(&changed_paths, &mut context);
            adopt_changed_values(&mut self.values, inputs.values, changed);
        }

        match &self.tree {
            Some(tree) => tree.laid_out(),
            None => &EMPTY_REGION,
        }
    }

    fn placed_with(&self, inputs: &RegionInputs<'_>, layout_revision: Option<u64>) -> bool {
        let same_layout = match (&self.layout, layout_revision) {
            (PlacedLayout::Revision(held), Some(wanted)) => *held == wanted,
            (PlacedLayout::Copied(held), None) => held == inputs.layout,
            _ => false,
        };

        same_layout
            && *inputs.states == self.states
            && Some(*inputs.theme) == self.theme
            && *inputs.view == self.view
            && inputs.reordering == self.reordering
    }

    fn place_now(
        &mut self,
        wanted: PlacementInputs,
        layout: &RegionLayout,
        values: &HashMap<String, ShownValue>,
        atlas: &mut TextMeasure,
    ) {
        let recorded =
            record_region(layout, values, &wanted.states, &wanted.theme, &wanted.view, atlas, wanted.reordering);

        self.adopt_recorded(wanted, recorded);
        self.values.clone_from(values);
    }

    fn adopt_recorded(&mut self, placed: PlacementInputs, recorded: RecordedRegion) {
        self.layout = placed.layout;
        self.states = placed.states;
        self.theme = Some(placed.theme);
        self.view = placed.view;
        self.reordering = placed.reordering;
        self.last_radius = BlastRadius::default();
        self.rebuilds += 1;
        self.values.clear();
        self.tree = Some(RegionTree::build(recorded));
    }

    pub fn widget_reads(&self) -> &[WidgetReads] {
        self.tree.as_ref().map_or(&[], RegionTree::widget_reads)
    }

    pub fn current(&self) -> Option<&LaidOutRegion> {
        self.tree.as_ref().map(RegionTree::laid_out)
    }

    pub fn forget(&mut self) {
        self.tree = None;
    }

    pub fn last_radius(&self) -> BlastRadius {
        self.last_radius
    }

    pub fn rebuilds(&self) -> u64 {
        self.rebuilds
    }
}

fn changed_paths(painted: &HashMap<String, ShownValue>, current: &HashMap<String, ShownValue>) -> Vec<String> {
    let changed = current.iter().filter(|(path, shown)| painted.get(*path) != Some(*shown)).map(|(path, _)| path);
    let removed = painted.keys().filter(|path| !current.contains_key(*path));

    changed.chain(removed).cloned().collect()
}

fn adopt_changed_values(
    painted: &mut HashMap<String, ShownValue>,
    current: &HashMap<String, ShownValue>,
    changed: &[String],
) {
    for path in changed {
        match current.get(path) {
            Some(shown) => {
                painted.insert(path.clone(), shown.clone());
            }
            None => {
                painted.remove(path);
            }
        }
    }
}

impl std::fmt::Debug for KeptRegion {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("KeptRegion").field("rebuilds", &self.rebuilds).finish()
    }
}

impl PartialEq for KeptRegion {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
