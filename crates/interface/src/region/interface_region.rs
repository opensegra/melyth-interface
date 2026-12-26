use crate::region::panel_engine_reads::PanelEngineReads;
use std::collections::HashMap;
use std::sync::Arc;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitTarget, SearchedPanels, WidgetId, WidgetKind};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::property_standing::PropertyStanding;
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::{standings_by_widget, widget_id_of};
use crate::panel_column_drag::sorted_panels::sort_panels;
use crate::panel_column_drag::{PanelColumnDrag, PanelDragAnswer};
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::properties_content::PropertiesContent;
use crate::tree::kept_region::{ChangedValues, InputRevision, KeptRegion, RegionInputs};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;

use crate::panels::panel_row::RegionLayout;
use crate::region::active_stack_panels::ActiveStackPanels;
use crate::region::list_row_dragging::{ListRowDrag, RowDragStep, row_menu_at};
use crate::region::live_property::LiveProperty;
use crate::region::properties_search::{searched_panel, unmatched_panel_ids};
use crate::region::tab_layout::{panels_of_tab, property_paths_of, visible_region_layout_of};
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::names::wildcard_matches;

#[derive(Clone, Debug, PartialEq)]
enum UnplacedValues {
    Listed(Vec<String>),
    Every,
}

impl UnplacedValues {
    fn note(&mut self, path: &str) {
        if let UnplacedValues::Listed(paths) = self {
            paths.push(path.to_owned());
        }
    }
}

#[derive(Clone)]
pub struct InterfaceRegion {
    tab: String,
    content: Arc<PropertiesContent>,
    panels: Store<PanelDefinition>,
    paths: Vec<String>,
    opened: HashMap<String, bool>,
    live: HashMap<String, LiveProperty>,
    read_live: HashMap<String, LiveProperty>,
    values: HashMap<String, ShownValue>,
    read_revision: Option<u64>,
    engine_reads: PanelEngineReads,
    layout: RegionLayout,
    kept: KeptRegion,
    placed: Option<LaidOutRegion>,
    laid_out_is_stale: bool,
    behaviour: WidgetBehaviour,
    hovered_tooltip: Option<String>,
    hidden_panels: Vec<String>,
    search_query: String,
    panels_drag: PanelColumnDrag,
    rows_drag: ListRowDrag,
    view: RegionView,
    theme: DrawnTheme,
    painted: bool,
    layouts_built: u64,
    layout_revision: u64,
    values_revision: u64,
    unplaced_values: UnplacedValues,
    standings: HashMap<String, PropertyStanding>,
    in_preferences: bool,
    stack_panels: ActiveStackPanels,
    unmatched_choices: Vec<WidgetId>,
}

impl InterfaceRegion {
    pub fn kept_region(&self) -> &crate::tree::kept_region::KeptRegion {
        &self.kept
    }

    pub fn new(width_points: f32, height_points: f32) -> Self {
        Self {
            tab: String::new(),
            content: Arc::default(),
            panels: Store::new(),
            paths: Vec::new(),
            opened: HashMap::new(),
            live: HashMap::new(),
            read_live: HashMap::new(),
            values: HashMap::new(),
            read_revision: None,
            engine_reads: PanelEngineReads::default(),
            layout: RegionLayout::default(),
            kept: KeptRegion::default(),
            placed: None,
            laid_out_is_stale: true,
            behaviour: WidgetBehaviour::new(),
            panels_drag: PanelColumnDrag::default(),
            rows_drag: ListRowDrag::default(),
            hovered_tooltip: None,
            hidden_panels: Vec::new(),
            search_query: String::new(),
            view: RegionView { width_points, height_points, scroll_y_points: 0.0 },
            theme: default_theme(),
            painted: false,
            layouts_built: 0,
            layout_revision: 0,
            values_revision: 0,
            unplaced_values: UnplacedValues::Every,
            standings: HashMap::new(),
            in_preferences: false,
            stack_panels: ActiveStackPanels::default(),
            unmatched_choices: Vec::new(),
        }
    }

    pub fn new_for_preferences() -> Self {
        Self { in_preferences: true, ..Self::new(0.0, 0.0) }
    }

    pub fn adopt_unmatched_choices(&mut self, unmatched: Vec<WidgetId>) {
        if self.unmatched_choices == unmatched {
            return;
        }

        self.unmatched_choices = unmatched;
        self.note_searched_panels();
        self.forget_layout();
    }

    pub fn adopt_standings(&mut self, standings: HashMap<String, PropertyStanding>) -> bool {
        if self.standings == standings {
            return false;
        }

        self.behaviour.adopt_standings(standings_by_widget(&standings));
        self.standings = standings;
        self.forget_layout();

        true
    }

    fn note_searched_panels(&mut self) {
        let is_searching = !self.search_query.trim().is_empty();
        let matching = self.panels.iter().filter(|_| is_searching).map(|panel| widget_id_of(&panel.id)).collect();

        self.behaviour.note_searched_panels(SearchedPanels {
            matching,
            in_preferences: self.in_preferences,
            unmatched_choices: self.unmatched_choices.clone(),
        });
    }

    pub(super) fn new_for_tab(
        width_points: f32,
        height_points: f32,
        tab: &str,
        content: &Arc<PropertiesContent>,
        search_query: &str,
    ) -> Self {
        let mut region = Self::new(width_points, height_points);

        region.tab = tab.to_owned();
        region.content = Arc::clone(content);
        region.search_query = search_query.to_owned();
        region.merge_local_values();
        region.rebuild_panels();

        region
    }

    pub fn show_tab(&mut self, tab: &str) -> bool {
        if self.tab == tab {
            return false;
        }

        self.tab = tab.to_owned();
        self.view.scroll_y_points = 0.0;
        self.rebuild_panels();

        true
    }

    pub fn content(&self) -> &PropertiesContent {
        &self.content
    }

    pub fn adopt_content(&mut self, content: &PropertiesContent) -> bool {
        if self.content.as_ref() == content {
            return false;
        }

        self.set_content(Arc::new(content.clone()));

        true
    }

    pub(super) fn adopt_shared_content(&mut self, content: &Arc<PropertiesContent>) -> bool {
        if Arc::ptr_eq(&self.content, content) {
            return false;
        }

        if self.content == *content {
            self.content = Arc::clone(content);

            return false;
        }

        self.set_content(Arc::clone(content));

        true
    }

    fn set_content(&mut self, content: Arc<PropertiesContent>) {
        let locals_change = self.content.local_values != content.local_values;
        let panels_change = self.content.table_of(&self.tab) != content.table_of(&self.tab)
            || self.content.owner_roots != content.owner_roots
            || self.content.row_roots != content.row_roots
            || self.content.bare_paths != content.bare_paths
            || self.content.data_block_names != content.data_block_names
            || self.content.animated_owners != content.animated_owners
            || self.content.modifiers != content.modifiers
            || self.content.shader_effects != content.shader_effects
            || self.content.line_style_modifiers != content.line_style_modifiers
            || self.content.style_modules != content.style_modules
            || self.content.object_constraints != content.object_constraints
            || self.content.bone_constraints != content.bone_constraints
            || self.content.lists != content.lists
            || self.content.stroke_layers != content.stroke_layers
            || self.content.bone_collections != content.bone_collections
            || self.content.panel_roots != content.panel_roots
            || self.content.hidden_rows != content.hidden_rows
            || self.content.pictures != content.pictures
            || self.content.ramps != content.ramps
            || self.content.curves != content.curves
            || self.content.texture_users != content.texture_users
            || self.content.chosen_texture_user != content.chosen_texture_user
            || self.content.computed_texts != content.computed_texts
            || self.content.node_modifiers != content.node_modifiers
            || self.content.node_views != content.node_views
            || self.content.data_block_choices != content.data_block_choices
            || self.content.decorators != content.decorators
            || self.content.custom_properties != content.custom_properties
            || self.content.keymap != content.keymap
            || self.content.studio_lights != content.studio_lights
            || self.content.exporter_panels != content.exporter_panels
            || self.content.importer_panels != content.importer_panels
            || self.content.parent_inverse != content.parent_inverse
            || self.content.physics != content.physics
            || self.content.physics_buttons != content.physics_buttons;

        self.content = content;
        if locals_change {
            self.merge_local_values();
        }
        if panels_change {
            self.rebuild_panels();
        } else {
            self.forget_layout();
        }
    }

    pub fn hide_panels(&mut self, panel_ids: &[&str]) -> bool {
        let hidden: Vec<String> = panel_ids.iter().map(|id| (*id).to_owned()).collect();
        if hidden == self.hidden_panels {
            return false;
        }

        self.hidden_panels = hidden;
        self.rebuild_panels();

        true
    }

    pub fn set_search_query(&mut self, query: &str) -> bool {
        if self.search_query == query {
            return false;
        }

        query.clone_into(&mut self.search_query);
        self.rebuild_panels();

        true
    }

    fn is_panel_hidden(&self, panel_id: &str) -> bool {
        self.hidden_panels.iter().any(|hidden| wildcard_matches(hidden, panel_id))
    }

    fn rebuild_panels(&mut self) {
        let mut hidden_ids: Vec<String> = Vec::new();
        let mut kept = Vec::new();
        let panels = panels_of_tab(&self.tab, &self.content);
        let unmatched = unmatched_panel_ids(&panels, &self.search_query);

        for panel in panels {
            let parent_hidden = panel.parent.as_ref().is_some_and(|parent| hidden_ids.contains(parent));
            if parent_hidden || self.is_panel_hidden(&panel.id) || unmatched.contains(&panel.id) {
                hidden_ids.push(panel.id);
            } else {
                kept.push(searched_panel(panel, &self.search_query));
            }
        }

        self.panels = kept.into();
        self.note_searched_panels();
        self.stack_panels = ActiveStackPanels::of(&self.panels, &self.content);
        self.paths = property_paths_of(&self.panels);
        self.paths.extend(self.stack_panels.paths());
        self.paths.sort();
        self.paths.dedup();
        self.read_revision = None;
        self.engine_reads.forget();
        self.forget_layout();
    }

    pub fn panel_titles(&self) -> Vec<&str> {
        self.layout.panels.iter().map(|panel| panel.title.as_str()).collect()
    }

    pub fn shown_values(&self) -> &HashMap<String, ShownValue> {
        &self.values
    }

    pub fn region_layout(&self) -> &RegionLayout {
        &self.layout
    }

    pub fn layout_revision(&self) -> u64 {
        self.layout_revision
    }

    pub fn values_revision(&self) -> u64 {
        self.values_revision
    }

    pub fn property_paths(&self) -> &[String] {
        &self.paths
    }

    pub fn engine_reads(&self) -> &PanelEngineReads {
        &self.engine_reads
    }

    pub fn needs_values(&self, revision: u64) -> bool {
        self.read_revision != Some(revision)
    }

    pub fn adopt_changed_values(&mut self, revision: u64, changed: HashMap<String, LiveProperty>) -> bool {
        self.read_revision = Some(revision);

        let differs: Vec<(String, LiveProperty)> =
            changed.into_iter().filter(|(path, property)| self.read_live.get(path) != Some(property)).collect();
        if differs.is_empty() {
            return false;
        }

        for (path, property) in differs {
            self.unplaced_values.note(&path);
            self.values.insert(path.clone(), property.value.clone());
            self.read_live.insert(path.clone(), property.clone());
            self.live.insert(path, property);
        }

        self.values_revision += 1;
        self.merge_local_values();
        if matches!(&self.unplaced_values, UnplacedValues::Listed(paths) if paths.len() > self.values.len()) {
            self.unplaced_values = UnplacedValues::Every;
        }

        true
    }

    pub fn adopt_values(&mut self, revision: u64, live: HashMap<String, LiveProperty>) {
        self.read_revision = Some(revision);
        if live == self.read_live {
            return;
        }

        self.read_live.clone_from(&live);

        self.unplaced_values = UnplacedValues::Every;
        self.values = live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();
        self.live = live;
        self.values_revision += 1;
        self.merge_local_values();
        self.forget_layout();
    }

    fn merge_local_values(&mut self) {
        if self.content.local_values.is_empty() {
            self.forget_layout();

            return;
        }

        for (path, shown) in &self.content.local_values {
            self.unplaced_values.note(path);
            self.values.insert(path.clone(), shown.clone());
            self.live.insert(
                path.clone(),
                LiveProperty { value: shown.clone(), control: None, settable: true, arrives: None },
            );
        }

        self.values_revision += 1;
        self.forget_layout();
    }

    pub fn resize(&mut self, width_points: f32, height_points: f32) {
        self.view.width_points = width_points;
        self.view.height_points = height_points;
        self.forget_placement();
    }

    pub fn size_points(&self) -> (f32, f32) {
        (self.view.width_points, self.view.height_points)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn refreshed_layout(&mut self) -> &RegionLayout {
        self.behaviour.note_active_panels(self.stack_panels.active_among(&self.values));

        if self.laid_out_is_stale {
            let searching = !self.search_query.trim().is_empty();
            let opened = if searching { &HashMap::new() } else { &self.opened };
            let mut fresh = visible_region_layout_of(
                &self.panels,
                opened,
                &self.live,
                &self.values,
                (&self.content.states, &self.standings),
            );

            sort_panels(&mut fresh, &self.panels_drag);
            if fresh != self.layout {
                self.layout = fresh;
                self.layout_revision += 1;
            }

            self.laid_out_is_stale = false;
            self.layouts_built += 1;
        }

        &self.layout
    }

    pub fn placement_inputs(&self) -> RegionInputs<'_> {
        RegionInputs {
            layout: &self.layout,
            values: &self.values,
            states: self.behaviour.states(),
            theme: &self.theme,
            view: &self.view,
            reordering: PanelReordering::ByGrip,
        }
    }

    pub fn adopt_placed(&mut self, placed: LaidOutRegion) {
        self.placed = Some(placed);
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutRegion {
        self.refreshed_layout();

        let unplaced = std::mem::replace(&mut self.unplaced_values, UnplacedValues::Listed(Vec::new()));
        let changed_values = match &unplaced {
            UnplacedValues::Listed(paths) => ChangedValues::Listed(paths),
            UnplacedValues::Every => ChangedValues::Compared,
        };
        let revision = InputRevision { layout: self.layout_revision, changed_values };
        let inputs = RegionInputs {
            layout: &self.layout,
            values: &self.values,
            states: self.behaviour.states(),
            theme: &self.theme,
            view: &self.view,
            reordering: PanelReordering::ByGrip,
        };

        self.kept.laid_out_revised(inputs, revision, atlas)
    }

    fn laid_out_so_far(&self) -> Option<&LaidOutRegion> {
        self.placed.as_ref().or_else(|| self.kept.current())
    }

    pub fn panel_order(&self) -> &[String] {
        self.panels_drag.order()
    }

    pub fn restore_panel_order(&mut self, order: Vec<String>) {
        self.panels_drag.restore(order);
        sort_panels(&mut self.layout, &self.panels_drag);
        self.layout_revision += 1;
        self.forget_layout();
    }

    pub fn targets(&self) -> &[HitTarget] {
        self.laid_out_so_far().map_or(&[], |laid| &laid.hits.targets[..])
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.hovered_tooltip.as_deref()
    }

    fn tooltip_of_hovered(&self) -> Option<String> {
        let hovered = self.behaviour.states().hovered?;
        let hits = &self.laid_out_so_far()?.hits;

        hits.targets.iter().find(|target| target.widget == hovered)?.tooltip.clone()
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let RegionEvent::Resized { width_points, height_points, .. } = event {
            self.resize(*width_points, *height_points);

            return RegionReply { redraw: true, ..RegionReply::default() };
        }

        if let Some(picker) = self.colour_picker_at(event) {
            return RegionReply { redraw: true, commands: vec![picker], ..RegionReply::default() };
        }

        if let Some(reply) = self.drag_panel(event) {
            return reply;
        }

        if let Some(reply) = self.drag_row(event).or_else(|| self.open_row_menu(event)) {
            return reply;
        }

        let states_before = self.behaviour.states().clone();
        let Self { kept, placed, behaviour, stack_panels, values, .. } = self;
        let mut activation = None;

        if let (RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. }, Some(laid)) =
            (event, placed.as_ref().or_else(|| kept.current()))
        {
            activation = stack_panels.activation_at(*point, &laid.hits.targets, values);
        }

        let mut reply = match placed.as_ref().or_else(|| kept.current()) {
            Some(laid) => behaviour.respond(event, &laid.hits),
            None => RegionReply::default(),
        };
        if let Some(activation) = activation {
            reply.commands.insert(0, activation);
        }

        let scrolled = self.behaviour.take_scroll();

        self.hovered_tooltip = self.tooltip_of_hovered();

        if scrolled != 0.0 {
            self.scroll_by(scrolled);
            reply.redraw = true;
        }

        reply.commands.retain(|command| match command {
            RegionCommand::TogglePanel { id } => {
                self.toggle_panel(id);
                reply.redraw = true;

                false
            }
            _ => true,
        });
        if &states_before != self.behaviour.states() {
            self.painted = false;
            reply.redraw = true;
        }

        reply
    }

    fn drag_panel(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let Self { kept, placed, panels_drag, .. } = self;
        let answer = panels_drag.respond(event, &placed.as_ref().or_else(|| kept.current())?.hits)?;
        let cursor = PanelColumnDrag::cursor(answer);

        if answer == PanelDragAnswer::Moved {
            sort_panels(&mut self.layout, &self.panels_drag);
            self.layout_revision += 1;
            self.forget_layout();
        }

        Some(RegionReply { redraw: answer != PanelDragAnswer::Hovering, cursor, ..RegionReply::default() })
    }

    fn drag_row(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let Self { kept, placed, rows_drag, content, behaviour, .. } = self;
        let hits = &placed.as_ref().or_else(|| kept.current())?.hits;
        let step = rows_drag.respond(event, hits, content)?;
        let operation = match step {
            RowDragStep::Started(row) => {
                behaviour.forget_press();

                Some(PressedOperation::ListRow(row))
            }
            RowDragStep::Dropped(dropped) => dropped.map(PressedOperation::ListRowDrop),
            RowDragStep::Moved | RowDragStep::Cancelled => None,
        };

        behaviour.show_landing(rows_drag.landing());
        self.painted = false;

        Some(RegionReply {
            redraw: true,
            cursor: if self.rows_drag.is_moving() { CursorShape::Hand } else { CursorShape::Arrow },
            commands: operation.map(|operation| RegionCommand::RunOperator { operation }).into_iter().collect(),
            ..RegionReply::default()
        })
    }

    pub fn edits_a_field(&self) -> bool {
        self.behaviour.states().editing.widget.is_some()
    }

    fn open_row_menu(&self, event: &RegionEvent) -> Option<RegionReply> {
        let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, .. } = event else {
            return None;
        };

        if self.edits_a_field() {
            return None;
        }

        let (row, menu) = row_menu_at(&self.laid_out_so_far()?.hits, &self.content, *point)?;

        Some(RegionReply {
            redraw: true,
            commands: vec![
                RegionCommand::RunOperator { operation: PressedOperation::ListRow(row.clone()) },
                RegionCommand::OpenRecordedMenu {
                    menu: menu.to_owned(),
                    below: PointRect::new(point.x, point.y, 0.0, 0.0),
                },
            ],
            ..RegionReply::default()
        })
    }

    fn colour_picker_at(&self, event: &RegionEvent) -> Option<RegionCommand> {
        let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } = event else {
            return None;
        };

        let target = self.laid_out_so_far()?.hits.target_at(*point)?;
        let HitAction::SetProperty { current, .. } = &target.action else { return None };
        if target.kind != WidgetKind::Colour || !target.enabled {
            return None;
        }

        let channels = match current {
            ShownValue::Reals(channels) => channels.clone(),
            _ => Vec::new(),
        };
        let channel = |index: usize, fallback: f32| channels.get(index).map_or(fallback, |shown| *shown as f32);
        let colour =
            Rgba { red: channel(0, 0.0), green: channel(1, 0.0), blue: channel(2, 0.0), alpha: channel(3, 1.0) };

        Some(RegionCommand::OpenColourPicker {
            control_id: target.control_id.clone(),
            colour,
            has_alpha: target.picks_alpha(),
            below: target.rect,
        })
    }

    fn scroll_by(&mut self, delta_points: f32) {
        let content = self.laid_out_so_far().map_or(0.0, |laid| laid.content_height_points);
        let furthest = (content - self.view.height_points).max(0.0);

        self.view.scroll_y_points = (self.view.scroll_y_points - delta_points).clamp(0.0, furthest);
        self.forget_placement();
    }

    pub fn open_panel(&mut self, id: &str) {
        self.opened.insert(id.to_owned(), true);
        self.forget_layout();
    }

    pub fn edit_field_at(&mut self, path: &str) -> RegionReply {
        let Self { kept, placed, behaviour, .. } = self;
        let Some(laid) = placed.as_ref().or_else(|| kept.current()) else { return RegionReply::default() };
        let named = laid.hits.targets.iter().find_map(|target| match &target.action {
            HitAction::SetProperty { field, .. } if field.path() == path => Some(target.control_id.clone()),
            _ => None,
        });
        let Some(control_id) = named else { return RegionReply::default() };
        let reply = behaviour.edit_named_field(&control_id, &laid.hits);

        self.painted &= !reply.redraw;

        reply
    }

    fn toggle_panel(&mut self, id: &str) {
        let closed_at_first = self.panels.by_name(id).is_some_and(|panel| panel.closed_at_first);
        let open = self.opened.get(id).copied().unwrap_or(!closed_at_first);

        self.opened.insert(id.to_owned(), !open);
        self.forget_layout();
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.laid_out_is_stale = true;
        self.painted = false;
    }

    fn forget_placement(&mut self) {
        self.kept.forget();
        self.painted = false;
    }

    pub fn layouts_built(&self) -> u64 {
        self.layouts_built
    }
}

#[cfg(test)]
mod tests {
    use melyth_screen_values::panel_order::{PanelHeader, PanelOrder};

    #[test]
    fn a_panel_dropped_above_another_takes_its_place() {
        let headers = vec![
            PanelHeader { id: "transform".to_owned(), mid_y: 20.0 },
            PanelHeader { id: "relations".to_owned(), mid_y: 60.0 },
            PanelHeader { id: "collections".to_owned(), mid_y: 100.0 },
        ];
        let dropped = PanelOrder::dropping("collections", 10.0, &headers);

        assert_eq!(dropped, ["collections", "transform", "relations"]);
    }

    #[test]
    fn a_kept_order_survives_a_panel_arriving() {
        let kept = ["relations".to_owned(), "transform".to_owned()];
        let generated = ["transform".to_owned(), "delta".to_owned(), "relations".to_owned(), "collections".to_owned()];
        let arranged = PanelOrder::arranged(&generated, &kept);

        let place = |id: &str| arranged.iter().position(|found| found == id);

        assert_eq!(arranged[0], "relations");
        assert!(place("relations") < place("transform"));
        assert!(place("transform") < place("delta"));
        assert_eq!(arranged.len(), generated.len());
    }

    #[test]
    fn a_physics_card_arriving_rebuilds_the_tabs_panels() {
        use crate::panels::properties_content::{PhysicsCard, PropertiesContent};

        use crate::region::interface_region::InterfaceRegion;

        let card = PhysicsCard {
            kind: "RIGID_BODY".to_owned(),
            tab: "physics".to_owned(),
            struct_name: "RigidBodyObject".to_owned(),
            path: "objects[\"Cube\"].physics.rigid_body".to_owned(),
            object_path: "objects[\"Cube\"]".to_owned(),
            cache_slot: 0,
        };
        let mut region = InterfaceRegion::new(360.0, 4000.0);

        region.show_tab("physics");

        let before = region.property_paths().to_vec();

        region.adopt_content(&PropertiesContent { physics: vec![card], ..PropertiesContent::default() });

        let after = region.property_paths().to_vec();
        let mass = "objects[\"Cube\"].physics.rigid_body.mass".to_owned();

        assert!(!before.contains(&mass), "{before:?}");
        assert!(after.contains(&mass), "{after:?}");
    }
}
