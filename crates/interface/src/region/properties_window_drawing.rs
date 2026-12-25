use std::collections::{HashMap, HashSet};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::DrawList;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::fields::panel_field::known_field_key;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetStates};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::layout::region_frame::RegionType;
use crate::layout::widget_identity::widget_id_of;
use crate::region::interface_region::InterfaceRegion;
use crate::region::live_property::LiveProperty;
use crate::region::navigation_chrome::{RailShown, lay_out_rail};
use crate::region::properties_context_row::{ContextRowShown, lay_out_context_row};
use crate::region::properties_editor::{PropertiesEditor, fit_region_to};
use crate::region::properties_panel_records::{
    CachedTabPanels, PanelPlacementInputs, TabPanelCacheKey, kept_panel_plans, panel_plans,
};
use crate::region::properties_part_tree::{ChromeLaidOut, PanelPlan, PropertiesPartTree};
use crate::region::properties_reads::properties_structure_reads;
use crate::screen::part_tree_view::{DrawnSubtree, PartTreeView};
use crate::tree::blast_radius::BlastRadius;
use crate::tree::node_id::InterfaceNodeId;
use crate::tree::placed_tree::PlacedTree;
use crate::tree::read_keys::EDITOR_CHOICE_READS;

const NOT_MOVED: RegionPoint = RegionPoint { x: 0.0, y: 0.0 };

impl PropertiesEditor {
    pub fn last_placement_radius(&self) -> BlastRadius {
        self.last_placement_radius
    }

    pub fn part_tree(&self) -> &PropertiesPartTree {
        &self.part_tree
    }

    pub fn part_tree_view(&self) -> PartTreeView<'_> {
        let origin = RegionPoint { x: self.frames.content.x, y: self.frames.content.y };
        let tree = &self.part_tree;
        let drawn_at = |region: RegionType, node: InterfaceNodeId, moved_by: RegionPoint, clip: Option<PointRect>| {
            DrawnSubtree { region, node, moved_by, clip }
        };
        let mut drawn: Vec<DrawnSubtree> =
            tree.panels().iter().map(|panel| drawn_at(RegionType::Window, panel.node, origin, None)).collect();

        if let Some(header) = tree.region_node(RegionType::Header) {
            drawn.push(drawn_at(RegionType::Header, header, NOT_MOVED, None));
        }
        if let Some(context) = tree.context_panel() {
            drawn.push(drawn_at(RegionType::Window, context, origin, None));
        }
        if let Some(rail) = tree.region_node(RegionType::NavigationBar) {
            drawn.push(drawn_at(RegionType::NavigationBar, rail, NOT_MOVED, Some(self.frames.rail)));
        }

        PartTreeView { tree: tree.tree(), drawn, background: Some(self.theme.region_background), canvas: None }
    }

    pub fn header_trees(&self) -> Vec<&PlacedTree> {
        vec![self.header_strip.tree()]
    }

    pub fn control_reads(&self) -> HashMap<String, Vec<DataKey>> {
        let mut reads: HashMap<String, Vec<DataKey>> = HashMap::new();

        for widget in self.part_tree.widget_reads() {
            reads.entry(widget.control_id.clone()).or_default().extend_from_slice(&widget.reads);
        }

        for held in reads.values_mut() {
            held.sort_unstable();
            held.dedup();
        }

        reads
    }

    pub fn values_read_through(&self) -> Option<u64> {
        self.values_read_through
    }

    pub fn note_values_read_through(&mut self, revision: u64) {
        self.values_read_through = Some(revision);
    }

    pub fn paths_needing_reads(&self) -> Option<Vec<String>> {
        let paths = self.shown_region()?.property_paths();

        self.path_reads.needs_resolving_for(paths).then(|| paths.to_vec())
    }

    pub fn adopt_path_reads(&mut self, resolved: Vec<(String, Vec<FieldKey>)>) {
        self.path_reads.adopt(resolved);
    }

    pub fn paths_reached_by(&self, changed: &[FieldKey]) -> Vec<String> {
        self.path_reads.paths_reached_by(changed)
    }

    pub fn adopt_changed_values(&mut self, revision: u64, live: HashMap<String, LiveProperty>, changed: &[FieldKey]) {
        let Some(region) = self.shown_tab.and_then(|shown| self.regions.get_mut(&shown)) else { return };

        if region.adopt_changed_values(revision, live) {
            self.pending_changes.extend_from_slice(changed);
        }
    }

    pub fn elements(&self) -> Vec<HitTarget> {
        self.elements.clone()
    }

    pub fn draw_list(&mut self, atlas: &mut TextMeasure) -> &DrawList {
        let content_stale = self.shown_region().is_some_and(InterfaceRegion::needs_paint);
        if self.composed.is_some() && !content_stale {
            return self.composed.get_or_insert_with(DrawList::default);
        }

        self.last_placement_radius = self.place_window_panels(atlas);
        if std::mem::take(&mut self.header_stale) {
            self.lay_out_header_strip(atlas);
            self.place_header();
        }
        if std::mem::take(&mut self.tab_chrome_stale) {
            self.place_tab_chrome(atlas);
        }

        let origin = RegionPoint { x: self.frames.content.x, y: self.frames.content.y };
        let composed = self.part_tree.composed(origin, self.frames.rail);
        let content_height_points = self.part_tree.window_content_height_points();

        if let Some(region) = self.active_panels_mut() {
            region.adopt_placed(LaidOutRegion {
                draw: DrawList { background: None, items: composed.window_draws },
                hits: HitList { targets: composed.window_targets.into() },
                content_height_points,
            });
            region.note_painted();
        }

        self.elements = composed.targets;

        self.composed.insert(DrawList { background: Some(self.theme.region_background), items: composed.draws })
    }

    fn place_window_panels(&mut self, atlas: &mut TextMeasure) -> BlastRadius {
        let content = self.frames.content;
        let tab = self.shown_tab;
        let Some(region) = tab.and_then(|shown| self.regions.get_mut(&shown)) else {
            self.placed_with = None;
            self.pending_changes.clear();

            return self.part_tree.clear_panels();
        };

        fit_region_to(region, content);
        region.refreshed_layout();

        let inputs = region.placement_inputs();
        let wanted = PanelPlacementInputs::of(&inputs, tab, self.path_reads.revision());
        let replaces_every_panel = self.placed_with.as_ref() != Some(&wanted);
        let layout_revision = region.layout_revision();
        let values_revision = region.values_revision();
        let keeps_every_panel = !replaces_every_panel && self.placed_layout_revision == Some(layout_revision);
        let cache_key = TabPanelCacheKey::of(&inputs, layout_revision, values_revision);
        let plans = if keeps_every_panel {
            kept_panel_plans(self.part_tree.panels().len())
        } else if replaces_every_panel
            && let Some(cached) = tab.and_then(|shown| self.recorded_tabs.get(&shown))
            && cached.key == cache_key
        {
            cached.panels.iter().cloned().map(|recorded| PanelPlan::Recorded(Box::new(recorded))).collect()
        } else {
            let built = panel_plans(self.part_tree.panels(), &inputs, replaces_every_panel, atlas);

            if replaces_every_panel && let Some(shown) = tab {
                let panels = built
                    .iter()
                    .filter_map(|plan| match plan {
                        PanelPlan::Recorded(recorded) => Some((**recorded).clone()),
                        PanelPlan::Kept { .. } => None,
                    })
                    .collect();

                self.recorded_tabs.insert(shown, CachedTabPanels { key: cache_key, panels });
            }

            built
        };
        let path_reads = &self.path_reads;
        let mut radius = self.part_tree.adopt_panels(plans, &|path: &str| path_reads.keys_of(path));
        let mut changed = std::mem::take(&mut self.pending_changes);

        if !replaces_every_panel {
            let reached_by_engine: HashSet<&str> = changed
                .iter()
                .flat_map(|key| self.part_tree.widgets_reading(*key))
                .filter_map(|widget| self.part_tree.widget_path(widget))
                .collect();
            let path_keys: Vec<FieldKey> = changed_paths(&self.painted_values, inputs.values)
                .into_iter()
                .filter(|path| !reached_by_engine.contains(path))
                .filter_map(known_field_key)
                .map(FieldKey::whole)
                .collect();

            changed.extend(path_keys);

            let mut context = LeafPaintContext {
                values: inputs.values,
                states: inputs.states,
                theme: inputs.theme,
                atlas,
                property_split: inputs.layout.property_split,
                zoom: 1.0,
            };

            radius.add(self.part_tree.apply_changes(&changed, &mut context));
        }

        if self.painted_values != *inputs.values {
            self.painted_values.clone_from(inputs.values);
        }

        self.placed_with = Some(wanted);
        self.placed_layout_revision = Some(layout_revision);

        radius
    }

    fn place_header(&mut self) {
        let header_reads: Vec<FieldKey> = EDITOR_CHOICE_READS.iter().copied().map(FieldKey::whole).collect();
        let header_draws = if self.navigation.is_some() { self.header.draw.items.as_slice() } else { &[] };
        let header = ChromeLaidOut { draws: header_draws, targets: &self.header.targets, moved_by: NOT_MOVED };

        self.part_tree.replace_chrome(RegionType::Header, header, &|_: &HitTarget| header_reads.clone());
    }

    fn place_tab_chrome(&mut self, atlas: &mut TextMeasure) {
        let origin = RegionPoint { x: self.frames.content.x, y: self.frames.content.y };
        let structure_reads: Vec<FieldKey> = properties_structure_reads().into_iter().map(FieldKey::whole).collect();
        let Some(navigation) = &self.navigation else {
            self.context_row_targets.clear();
            self.part_tree.replace_chrome(RegionType::NavigationBar, ChromeLaidOut::EMPTY, &|_: &HitTarget| Vec::new());
            self.part_tree.replace_context_panel(ChromeLaidOut::EMPTY, &|_: &HitTarget| Vec::new());

            return;
        };

        let states =
            WidgetStates { hovered: self.hovered_header.as_deref().map(widget_id_of), ..WidgetStates::default() };
        let context_shown = ContextRowShown {
            shown_tab: self.shown_tab.map_or("", |tab| tab.id()),
            is_pinned: self.pinned_part.is_some(),
            states: &states,
            theme: &self.theme,
        };
        let context_row = lay_out_context_row(navigation, self.frames.context_row, &context_shown, atlas);
        let unmatched: Vec<String> = self.unmatched_tabs.iter().map(|tab| tab.id().to_owned()).collect();
        let rail_shown = RailShown {
            shown_tab: self.shown_tab.map_or("", |tab| tab.id()),
            hovered_tab: self.hovered_tab.map(|tab| tab.id()),
            unmatched_tabs: &unmatched,
            widget_unit_points: self.theme.widget_unit_points,
        };
        let rail = lay_out_rail(navigation, &self.placement, self.frames.rail, rail_shown, atlas);
        let back_to_content = RegionPoint { x: -origin.x, y: -origin.y };
        let context_laid = ChromeLaidOut {
            draws: &context_row.draw.items,
            targets: &context_row.hits.targets,
            moved_by: back_to_content,
        };
        let rail_laid = ChromeLaidOut { draws: &rail.draw.items, targets: &rail.hits.targets, moved_by: NOT_MOVED };

        self.part_tree.replace_context_panel(context_laid, &|_: &HitTarget| structure_reads.clone());
        self.part_tree.replace_chrome(RegionType::NavigationBar, rail_laid, &|_: &HitTarget| structure_reads.clone());
        self.context_row_targets = context_row.hits.targets.to_vec();
    }
}

fn changed_paths<'paths>(
    painted: &'paths HashMap<String, ShownValue>,
    current: &'paths HashMap<String, ShownValue>,
) -> Vec<&'paths str> {
    let changed =
        current.iter().filter(|(path, shown)| painted.get(*path) != Some(*shown)).map(|(path, _)| path.as_str());
    let removed = painted.keys().filter(|path| !current.contains_key(*path)).map(String::as_str);

    changed.chain(removed).collect()
}
