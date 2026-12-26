use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock, PoisonError};

use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::enum_choices::enum_options_of;
use crate::panels::list_site::ListSite;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelRow;
use crate::panels::preset_lists::preset_list_of;
use crate::panels::property_definitions::{block_definition_key, property_definition};
use crate::panels::render_state_conditions::{RenderStateConditions, StateDomain};
use crate::panels::row_availability::arriving_tooltip;
use crate::panels::row_look::RowLook;
use crate::panels::shown_condition::Condition;
use crate::panels::template_widgets::header_preset_nodes;

#[cfg(test)]
#[path = "panel_tables_tests.rs"]
mod panel_tables_tests;

const STATE_CONDITION_PREFIX: &str = "state ";
const EXPANDED_CHOICE: &str = "expanded";
const SEARCH_CONTROL: &str = "search";
const WHEEL_CONTROL: &str = "wheel";
const GRID_CHOICE_PREFIX: &str = "grid:";
const NEVER_SHOWN_CONDITION: &str = "never";
const DRAWN_WHEN: &str = "when";
const REGION_SCALE: &str = "region";
const VIEWPORT_HEADER_TAB_PREFIX: &str = "header.";
const PANEL_FAMILIES: [(&str, &[&str]); 29] = [
    ("bar", &[include_str!("../../data/interface/panels/panels_header_bars.tsv")]),
    ("bone", &[include_str!("../../data/interface/panels/panels_bone.tsv")]),
    ("bone_constraint", &[include_str!("../../data/interface/panels/panels_bone_constraint.tsv")]),
    ("bone_constraints", &[include_str!("../../data/interface/panels/panels_bone_constraints.tsv")]),
    ("collection", &[include_str!("../../data/interface/panels/panels_collection.tsv")]),
    ("constraint", &[include_str!("../../data/interface/panels/panels_constraint.tsv")]),
    ("constraints", &[include_str!("../../data/interface/panels/panels_constraints.tsv")]),
    ("context", &[include_str!("../../data/interface/panels/panels_context.tsv")]),
    ("data", &[include_str!("../../data/interface/panels/panels_data.tsv")]),
    (
        "header",
        &[
            include_str!("../../data/interface/panels/panels_header.tsv"),
            include_str!("../../data/interface/panels/panels_header_properties.tsv"),
        ],
    ),
    ("form", &[include_str!("../../data/interface/panels/panels_template_forms.tsv")]),
    ("material", &[include_str!("../../data/interface/panels/panels_material.tsv")]),
    ("modifiers", &[include_str!("../../data/interface/panels/panels_modifiers.tsv")]),
    ("object", &[include_str!("../../data/interface/panels/panels_object.tsv")]),
    ("output", &[include_str!("../../data/interface/panels/panels_output.tsv")]),
    ("particles", &[include_str!("../../data/interface/panels/panels_particles.tsv")]),
    ("physics", &[include_str!("../../data/interface/panels/panels_physics.tsv")]),
    (
        "preferences",
        &[
            include_str!("../../data/interface/panels/panels_preferences.tsv"),
            include_str!("../../data/interface/panels/panels_preferences_themes.tsv"),
            include_str!("../../data/interface/panels/panels_preferences_theme_editors.tsv"),
            include_str!("../../data/interface/panels/panels_preferences_lights.tsv"),
        ],
    ),
    ("render", &[include_str!("../../data/interface/panels/panels_render.tsv")]),
    ("scene", &[include_str!("../../data/interface/panels/panels_scene.tsv")]),
    ("shaderfx", &[include_str!("../../data/interface/panels/panels_shaderfx.tsv")]),
    ("sidebar", &[include_str!("../../data/interface/panels/panels_sidebar.tsv")]),
    ("strip", &[include_str!("../../data/interface/panels/panels_strip.tsv")]),
    ("stripModifier", &[include_str!("../../data/interface/panels/panels_strip_modifier.tsv")]),
    ("texture", &[include_str!("../../data/interface/panels/panels_texture.tsv")]),
    (
        "tool",
        &[
            include_str!("../../data/interface/panels/panels_tool.tsv"),
            include_str!("../../data/interface/panels/panels_tool_2.tsv"),
        ],
    ),
    ("toolbar", &[include_str!("../../data/interface/panels/panels_toolbar.tsv")]),
    ("viewLayer", &[include_str!("../../data/interface/panels/panels_viewlayer.tsv")]),
    ("world", &[include_str!("../../data/interface/panels/panels_world.tsv")]),
];

struct PanelTables {
    panels_by_tab: HashMap<String, Vec<PanelDefinition>>,
}

struct LoadedTab {
    panels: Vec<PanelDefinition>,
    positions_by_id: HashMap<String, usize>,
}

impl LoadedTab {
    fn of(panels: Vec<PanelDefinition>) -> LoadedTab {
        let mut positions_by_id = HashMap::with_capacity(panels.len());

        for (position, panel) in panels.iter().enumerate() {
            positions_by_id.entry(panel.id.clone()).or_insert(position);
        }

        LoadedTab { panels, positions_by_id }
    }
}

static LOADED_TABS: OnceLock<Mutex<HashMap<String, &'static LoadedTab>>> = OnceLock::new();

pub fn prepare_panel_tables() {
    panel_family_sources();
    panel_tabs_by_id();
    lines_by_tab();

    for line in &panel_state_tables().subject_conditions {
        line.condition();
    }

    panels_of_tab("render");
}

pub fn panel_table_sources() -> impl Iterator<Item = &'static str> {
    PANEL_FAMILIES.iter().flat_map(|(_, sources)| sources.iter().copied())
}

fn panel_family_sources() -> &'static HashMap<&'static str, &'static [&'static str]> {
    static MAP: OnceLock<HashMap<&'static str, &'static [&'static str]>> = OnceLock::new();

    MAP.get_or_init(|| PANEL_FAMILIES.iter().copied().collect())
}

fn panel_tabs_by_id() -> &'static HashMap<&'static str, &'static str> {
    static MAP: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();

    MAP.get_or_init(|| {
        let mut map = HashMap::new();

        for line in PANEL_FAMILIES.iter().flat_map(|(_, sources)| panel_lines(sources)) {
            let Some(rest) = line.strip_prefix("panel\t") else { continue };

            let mut fields = rest.split('\t');
            let (Some(tab), Some(id)) = (fields.next(), fields.next()) else { continue };

            map.entry(id).or_insert(tab);
        }

        map
    })
}

fn lines_by_tab() -> &'static HashMap<&'static str, Vec<&'static str>> {
    static MAP: OnceLock<HashMap<&'static str, Vec<&'static str>>> = OnceLock::new();

    MAP.get_or_init(|| {
        let mut map: HashMap<&'static str, Vec<&'static str>> = HashMap::new();
        let mut current_tab: Option<&'static str> = None;

        for line in PANEL_FAMILIES.iter().flat_map(|(_, sources)| panel_lines(sources)) {
            if let Some(rest) = line.strip_prefix("panel\t") {
                current_tab = rest.split('\t').next();
            }
            if let Some(tab) = current_tab {
                map.entry(tab).or_default().push(line);
            }
        }

        map
    })
}

const WORKSPACE_PANEL_PREFIX: &str = "WORKSPACE_PT";

fn parse_workspace_panel_ids() -> HashSet<&'static str> {
    panel_tabs_by_id().keys().copied().filter(|id| id.starts_with(WORKSPACE_PANEL_PREFIX)).collect()
}

pub fn is_workspace_panel(id: &str) -> bool {
    static IDS: OnceLock<HashSet<&'static str>> = OnceLock::new();

    IDS.get_or_init(parse_workspace_panel_ids).contains(id)
}

fn loaded_tab(tab: &str) -> Option<&'static LoadedTab> {
    let family = tab.split('.').next().unwrap_or(tab);
    if !panel_family_sources().contains_key(family) {
        return None;
    }

    let mut loaded = LOADED_TABS.get_or_init(Mutex::default).lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(kept) = loaded.get(tab).copied() {
        return Some(kept);
    }

    let built: &'static LoadedTab = Box::leak(Box::new(LoadedTab::of(built_tab_panels(tab))));

    loaded.insert(tab.to_owned(), built);

    Some(built)
}

pub fn panels_of_tab(tab: &str) -> &'static [PanelDefinition] {
    let Some(loaded) = loaded_tab(tab) else { return &[] };

    &loaded.panels
}

pub fn panel_of_tab(tab: &str, id: &str) -> Option<&'static PanelDefinition> {
    let loaded = loaded_tab(tab)?;

    loaded.positions_by_id.get(id).and_then(|position| loaded.panels.get(*position))
}

pub fn tab_of_panel(id: &str) -> Option<&'static str> {
    panel_tabs_by_id().get(id).copied()
}

fn built_tab_panels(tab: &str) -> Vec<PanelDefinition> {
    let Some(tab_lines) = lines_by_tab().get(tab) else {
        return Vec::new();
    };

    built_panel_tables(tab_lines.iter().copied()).panels_by_tab.remove(tab).unwrap_or_default()
}

fn panel_lines(sources: &'static [&'static str]) -> impl Iterator<Item = &'static str> {
    sources.iter().flat_map(|source| source.lines()).filter(|line| !line.is_empty())
}

#[derive(Clone, Copy, PartialEq)]
enum PanelSection {
    Header,
    Body,
}

struct PlacedNode {
    section: PanelSection,
    depth: usize,
    node: PanelRow,
    shown_when: Option<Condition>,
}

struct OpenPanel {
    panel: PanelDefinition,
    placed_nodes: Vec<PlacedNode>,
}

enum PanelLine {
    Panel(PanelDefinition),
    Node(PlacedNode),
}

fn built_panel_tables(lines: impl Iterator<Item = &'static str>) -> PanelTables {
    let mut tables = PanelTables { panels_by_tab: HashMap::new() };
    let mut line_reader = PanelLineReader::new();
    let mut open_panel: Option<OpenPanel> = None;

    for line in lines {
        match parsed_panel_line(line, &mut line_reader) {
            Some(PanelLine::Panel(panel)) => {
                if let Some(finished) = open_panel.take() {
                    store_panel(&mut tables, finished);
                }

                open_panel = Some(OpenPanel { panel, placed_nodes: Vec::new() });
            }
            Some(PanelLine::Node(placed)) => {
                if let Some(open) = open_panel.as_mut() {
                    open.placed_nodes.push(placed);
                }
            }
            None => {}
        }
    }

    if let Some(finished) = open_panel.take() {
        store_panel(&mut tables, finished);
    }

    tables
}

fn store_panel(tables: &mut PanelTables, open: OpenPanel) {
    let OpenPanel { mut panel, placed_nodes } = open;
    let (header_nodes, body_nodes): (Vec<PlacedNode>, Vec<PlacedNode>) =
        placed_nodes.into_iter().partition(|placed| placed.section == PanelSection::Header);

    panel.header = with_preset_popovers(nested_nodes(header_nodes));
    panel.body = nested_nodes(body_nodes);
    for node in &mut panel.header {
        if let PanelRow::Property { label, .. } = node
            && *label == panel.title
        {
            label.clear();
        }
    }

    let panels = tables.panels_by_tab.entry(panel.tab.clone()).or_default();

    panels.push(panel);
}

fn preset_panel_of(node: &PanelRow) -> Option<(PressedOperation, String)> {
    let PanelRow::Operator { operation, label, icon, .. } = node else { return None };
    let PressedOperation::Popover { panel } = operation else { return None };

    (icon.as_deref() == Some(PRESET_LIST_ICON) && preset_list_of(panel).is_some())
        .then(|| (operation.clone(), label.clone()))
}

fn with_preset_popovers(header: Vec<PanelRow>) -> Vec<PanelRow> {
    let (presets, kept): (Vec<PanelRow>, Vec<PanelRow>) =
        header.into_iter().partition(|node| preset_panel_of(node).is_some());
    let mut arranged = kept;

    for (popover, title) in presets.iter().filter_map(preset_panel_of) {
        arranged.extend(header_preset_nodes(popover, &title));
    }

    arranged
}

struct OpenLevel {
    depth: usize,
    node: PanelRow,
    shown_when: Option<Condition>,
    inherited_condition: Option<Condition>,
}

fn nested_nodes(placed_nodes: Vec<PlacedNode>) -> Vec<PanelRow> {
    let mut open_levels: Vec<OpenLevel> = Vec::new();
    let mut top_nodes = Vec::new();

    for placed in placed_nodes {
        close_levels_from(&mut open_levels, &mut top_nodes, placed.depth);

        let enclosing_condition = open_levels.last().and_then(|level| level.inherited_condition.clone());
        let shown_when = placed.shown_when.filter(|condition| enclosing_condition.as_ref() != Some(condition));
        let inherited_condition = shown_when.clone().or(enclosing_condition);

        open_levels.push(OpenLevel { depth: placed.depth, node: placed.node, shown_when, inherited_condition });
    }

    close_levels_from(&mut open_levels, &mut top_nodes, 0);

    top_nodes
}

fn close_levels_from(open_levels: &mut Vec<OpenLevel>, top_nodes: &mut Vec<PanelRow>, depth: usize) {
    while open_levels.last().is_some_and(|level| level.depth >= depth) {
        let Some(closed) = open_levels.pop() else {
            break;
        };

        let closed_node = match closed.shown_when {
            Some(condition) => PanelRow::Shown { condition, children: vec![closed.node] },
            None => closed.node,
        };

        match open_levels.last_mut() {
            Some(parent) => push_child(&mut parent.node, closed_node),
            None => top_nodes.push(closed_node),
        }
    }
}

fn push_child(parent: &mut PanelRow, child: PanelRow) {
    match parent {
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Presented { children, .. } => children.push(child),
        _ => {}
    }
}

const PRESET_LIST_ICON: &str = "PRESET";
const PRESET_PREFIX: &str = "preset.";
const PRESET_MENU_MARK: &str = "_MT_";

const PANEL_STATE_NAMES: &str = include_str!("../../data/interface/panels/panel_states.tsv");

const PANEL_SUBJECT_CONDITIONS: &str = include_str!("../../data/interface/panels/panel_subject_conditions.tsv");

struct SubjectLine {
    text: &'static str,
    condition: OnceLock<Condition>,
}

impl SubjectLine {
    fn new(text: &'static str) -> SubjectLine {
        SubjectLine { text, condition: OnceLock::new() }
    }

    fn condition(&self) -> &Condition {
        self.condition.get_or_init(|| Condition::from(format!("subject {}", self.text)))
    }
}

struct PanelStateTables {
    state_names: Vec<&'static str>,
    subject_conditions: Vec<SubjectLine>,
    render_state_conditions: RenderStateConditions,
}

static PANEL_STATE_TABLES: OnceLock<PanelStateTables> = OnceLock::new();

pub fn panel_subject_condition(line_number: usize) -> Option<&'static str> {
    panel_state_tables().subject_conditions.get(line_number.checked_sub(1)?).map(|line| line.text)
}

fn panel_state_tables() -> &'static PanelStateTables {
    PANEL_STATE_TABLES.get_or_init(|| {
        let state_names: Vec<&'static str> = PANEL_STATE_NAMES.lines().collect();

        PanelStateTables {
            render_state_conditions: RenderStateConditions::new(&state_names),
            state_names,
            subject_conditions: PANEL_SUBJECT_CONDITIONS.lines().map(SubjectLine::new).collect(),
        }
    })
}

struct PanelLineReader {
    line_fields: Vec<&'static str>,
    state_tables: &'static PanelStateTables,
    condition_by_states: HashMap<&'static str, Condition>,
    panel_shown_in_hex: &'static str,
    domain: StateDomain,
    item_condition_by_states: HashMap<(StateDomain, &'static str, &'static str), Option<Condition>>,
    placed_condition_by_fields: HashMap<PlacedConditionFields, Option<Condition>>,
}

type PlacedConditionFields = (StateDomain, &'static str, &'static str, &'static str);

impl PanelLineReader {
    fn new() -> Self {
        Self {
            line_fields: Vec::with_capacity(64),
            state_tables: panel_state_tables(),
            condition_by_states: HashMap::new(),
            panel_shown_in_hex: "",
            domain: StateDomain::Properties,
            item_condition_by_states: HashMap::new(),
            placed_condition_by_fields: HashMap::new(),
        }
    }

    fn prepared_placed_condition(
        &mut self,
        item_shown_in_hex: &'static str,
        subject_index: &'static str,
    ) -> Option<Condition> {
        let fields = (self.domain, self.panel_shown_in_hex, item_shown_in_hex, subject_index);
        if let Some(known) = self.placed_condition_by_fields.get(&fields) {
            return known.clone();
        }

        let condition = self.placed_condition(item_shown_in_hex, subject_index);

        self.placed_condition_by_fields.insert(fields, condition.clone());

        condition
    }

    fn item_condition(&mut self, item_shown_in_hex: &'static str) -> Option<Condition> {
        if let Some(drawn) = drawn_condition(item_shown_in_hex) {
            return drawn.map(Condition::from);
        }
        if is_condition_text(item_shown_in_hex) {
            return Some(Condition::from(item_shown_in_hex));
        }

        let states = (self.domain, self.panel_shown_in_hex, item_shown_in_hex);
        if let Some(known) = self.item_condition_by_states.get(&states) {
            return known.clone();
        }

        let conditions = &self.state_tables.render_state_conditions;
        let condition = match conditions.item_condition(self.panel_shown_in_hex, item_shown_in_hex, self.domain) {
            Some(text) => Some(Condition::from(text)),
            None if conditions.restricts(self.panel_shown_in_hex, item_shown_in_hex, self.domain) => {
                self.state_condition(item_shown_in_hex)
            }
            None => None,
        };

        self.item_condition_by_states.insert(states, condition.clone());

        condition
    }

    fn placed_condition(&mut self, item_shown_in_hex: &'static str, subject_index: &'static str) -> Option<Condition> {
        let state_condition = self.item_condition(item_shown_in_hex);
        let subject_condition = if subject_index.is_empty() { None } else { self.subject_condition(subject_index) };

        match (state_condition, subject_condition) {
            (Some(state), Some(subject)) => Some(Condition::joined(&state, &subject)),
            (state, subject) => state.or(subject),
        }
    }

    fn panel_condition(
        &mut self,
        shown_in_hex: &'static str,
        subject_index: &'static str,
    ) -> Option<Option<Condition>> {
        let states = if is_condition_text(shown_in_hex) {
            let text = condition_text_of(shown_in_hex);
            let is_drawn = drawn_condition(shown_in_hex).is_some();

            Some(if is_drawn { Condition::polled(text) } else { Condition::from(text) })
        } else if shown_in_hex.is_empty() {
            None
        } else {
            Some(self.state_condition(shown_in_hex)?)
        };
        let subject = if subject_index.is_empty() { None } else { Some(self.subject_condition(subject_index)?) };

        Some(match (states, subject) {
            (Some(states), Some(subject)) => Some(Condition::joined(&states, &subject)),
            (states, subject) => states.or(subject),
        })
    }

    fn state_condition(&mut self, shown_in_hex: &'static str) -> Option<Condition> {
        if let Some(known) = self.condition_by_states.get(shown_in_hex) {
            return Some(known.clone());
        }

        let condition = Condition::from(self.state_condition_text(shown_in_hex)?);

        self.condition_by_states.insert(shown_in_hex, condition.clone());

        Some(condition)
    }

    fn subject_condition(&self, subject_index: &str) -> Option<Condition> {
        let index = subject_index.parse::<usize>().ok()?;
        let line = self.state_tables.subject_conditions.get(index.checked_sub(1)?)?;

        Some(line.condition().clone())
    }

    fn state_condition_text(&self, shown_in_hex: &str) -> Option<String> {
        let hex_digits = shown_in_hex.as_bytes();
        let mut shown_states = Vec::new();
        let mut hidden_states = Vec::new();

        for (state_index, state_name) in self.state_tables.state_names.iter().enumerate() {
            let digit = match hex_digits.len().checked_sub(state_index / 4 + 1) {
                Some(position) => char::from(hex_digits[position]).to_digit(16)?,
                None => 0,
            };
            if digit >> (state_index % 4) & 1 == 1 {
                shown_states.push(*state_name);
            } else {
                hidden_states.push(*state_name);
            }
        }

        let text = if shown_states.is_empty() {
            "never".to_owned()
        } else if shown_states.len() <= hidden_states.len() {
            format!("state in {}", shown_states.join("|"))
        } else {
            format!("state not in {}", hidden_states.join("|"))
        };

        Some(text)
    }
}

fn drawn_condition(field: &str) -> Option<Option<&str>> {
    let rest = field.strip_prefix(DRAWN_WHEN)?;

    if rest.is_empty() {
        return Some(None);
    }

    rest.strip_prefix(' ').map(Some)
}

fn is_condition_text(field: &str) -> bool {
    drawn_condition(field).flatten().is_some()
        || field.starts_with(STATE_CONDITION_PREFIX)
        || field == NEVER_SHOWN_CONDITION
}

fn condition_text_of(field: &str) -> &str {
    drawn_condition(field).flatten().unwrap_or(field)
}

fn parsed_panel_line(line: &'static str, line_reader: &mut PanelLineReader) -> Option<PanelLine> {
    let mut fields = std::mem::take(&mut line_reader.line_fields);

    fields.clear();
    fields.extend(line.split('\t'));

    let parsed = match fields.first().copied() {
        Some("panel") => parsed_panel(&fields, line_reader).map(PanelLine::Panel),
        Some("node") => parsed_placed_node(&fields, line_reader).map(PanelLine::Node),
        _ => None,
    };

    line_reader.line_fields = fields;

    parsed
}

fn parsed_panel(fields: &[&'static str], line_reader: &mut PanelLineReader) -> Option<PanelDefinition> {
    if fields.len() != 9 {
        return None;
    }

    let shown_when = line_reader.panel_condition(fields[7], fields[8])?;

    line_reader.panel_shown_in_hex = fields[7];
    line_reader.domain = if fields[1].starts_with(VIEWPORT_HEADER_TAB_PREFIX) {
        StateDomain::ViewportHeader
    } else {
        StateDomain::Properties
    };

    Some(PanelDefinition {
        id: unescaped_field(fields[2]),
        tab: unescaped_field(fields[1]),
        title: unescaped_field(fields[3]),
        parent: optional_text(fields[4]),
        closed_at_first: fields[5] == "1",
        hides_header: fields[6] == "1",
        shown_when,
        header: Vec::new(),
        body: Vec::new(),
    })
}

fn parsed_placed_node(fields: &[&'static str], line_reader: &mut PanelLineReader) -> Option<PlacedNode> {
    let section = match fields.get(1).copied() {
        Some("header") => PanelSection::Header,
        Some("body") => PanelSection::Body,
        _ => return None,
    };
    let depth = fields.get(2)?.parse::<usize>().ok()?;

    let node = parsed_node(fields.get(5)?, fields.get(6..)?)?;
    let shown_when = line_reader.prepared_placed_condition(fields.get(3)?, fields.get(4)?);

    Some(PlacedNode { section, depth, node, shown_when })
}

pub fn optional_text(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| unescaped_field(text))
}

fn parsed_node(kind: &str, columns: &[&str]) -> Option<PanelRow> {
    let column = |index: usize| columns.get(index).copied().unwrap_or("");

    let node = match kind {
        "property" if columns.len() == 6 || columns.len() == 7 => property_node(columns),
        "operator" if columns.len() == 4 => operator_node(
            PressedOperation::parsed(&unescaped_field(column(0)))?,
            &unescaped_field(column(1)),
            optional_text(column(2)),
            column(3),
        ),
        "submenu" if columns.len() == 3 => operator_node(
            PressedOperation::Menu { menu: unescaped_field(column(0)) },
            &unescaped_field(column(1)),
            optional_text(column(2)),
            "",
        ),
        "submenu" if columns.len() == 4 => operator_node(
            PressedOperation::Menu { menu: unescaped_field(column(0)) },
            &unescaped_field(column(1)),
            optional_text(column(2)),
            column(3),
        ),
        "choices" if columns.len() >= 3 && columns.len() % 2 == 1 => choices_node(columns),
        "list" if columns.len() == 3 => {
            operator_node(list_site_operation(column(0), column(2)), &unescaped_field(column(1)), None, "")
        }
        "list" if columns.len() == 4 => {
            operator_node(list_site_operation(column(0), column(2)), &unescaped_field(column(1)), None, column(3))
        }
        "contents" if columns.len() == 1 => PanelRow::Operator {
            operation: PressedOperation::MenuContents { menu: unescaped_field(column(0)) },
            label: String::new(),
            icon: None,
            enabled: true,
        },
        "separator" => PanelRow::Separator,
        "label" if columns.len() == 1 || columns.len() == 2 => {
            PanelRow::Label { text: unescaped_field(column(0)), icon: optional_text(column(1)) }
        }
        "row" if columns.len() == 1 => PanelRow::Row { children: Vec::new(), aligned: column(0) == "1" },
        "column" if columns.len() == 1 || columns.len() == 2 => {
            PanelRow::Column { children: Vec::new(), aligned: column(0) == "1", heading: optional_text(column(1)) }
        }
        "boxed" => PanelRow::Boxed { children: Vec::new() },
        "alert" if columns.is_empty() => PanelRow::Presented { look: RowLook::PLAIN.alert(true), children: Vec::new() },
        "spacer" if columns.is_empty() => PanelRow::FlexibleSpace,
        "width" if columns.len() == 1 => {
            PanelRow::Presented { look: RowLook::units(column(0).parse().ok()?), children: Vec::new() }
        }
        "scale" if columns.len() == 1 => {
            PanelRow::Presented { look: RowLook::PLAIN.scaled_x(column(0).parse().ok()?), children: Vec::new() }
        }
        "scale" if columns.len() == 2 && column(0) == REGION_SCALE => {
            PanelRow::Presented { look: RowLook::PLAIN.region_scaled(column(1).parse().ok()?), children: Vec::new() }
        }
        "active" if columns.len() == 1 => {
            PanelRow::ActiveWhen { condition: unescaped_field(column(0)).into(), children: Vec::new() }
        }
        "enabled" if columns.len() == 1 => {
            PanelRow::EnabledWhen { condition: unescaped_field(column(0)).into(), children: Vec::new() }
        }
        _ => return None,
    };

    Some(node)
}

fn list_site_operation(list_field: &str, rows_field: &str) -> PressedOperation {
    PressedOperation::List(ListSite {
        list: unescaped_field(list_field),
        card: None,
        rows: rows_field.parse().unwrap_or_default(),
    })
}

fn operator_node(operation: PressedOperation, label: &str, icon: Option<String>, listed_arrival: &str) -> PanelRow {
    let template_arrival = operation.template().and_then(PanelTemplate::arrival).unwrap_or_default();
    let arrival = if listed_arrival.is_empty() { template_arrival } else { listed_arrival };
    let operator = PanelRow::Operator { operation, label: label.to_owned(), icon, enabled: arrival.is_empty() };

    if arrival.is_empty() {
        return operator;
    }

    PanelRow::Tooltip { text: arriving_tooltip(label, arrival), children: vec![operator] }
}

fn reads_through_a_pointer(owner_property: &str) -> bool {
    owner_property.split('.').count() > 2
}

fn property_node(columns: &[&str]) -> PanelRow {
    let key = columns[0];
    let definition = property_definition(columns[1]);

    let path = match definition {
        Some(_) if block_definition_key(columns[1]).is_some() => unescaped_field(columns[1]),
        Some(found) => found.path.clone(),
        None if reads_through_a_pointer(columns[1]) => unescaped_field(columns[1]),
        None => unescaped_field(key.strip_prefix("property.").unwrap_or(key)),
    };
    let control = match definition {
        Some(found) => shaped_choice(found.control.clone(), columns[3]),
        None => shaped_choice(control_of_swift_control(columns[3], columns[4]), columns[3]),
    };
    let control = with_recorded_options(control, columns[1]);

    let label = unescaped_field(columns[2]);
    let arrival = columns[5];
    let icon = columns.get(6).and_then(|icon| optional_text(icon));

    if arrival.is_empty() {
        return PanelRow::Property { field: PanelField::of(path), label, control, icon, enabled: true };
    }

    PanelRow::Tooltip {
        text: arriving_tooltip(&label, arrival),
        children: vec![PanelRow::Property { field: PanelField::of(path), label, control, icon, enabled: false }],
    }
}

fn with_recorded_options(control: PropertyControl, owner_property: &str) -> PropertyControl {
    match control {
        PropertyControl::Choice { options, expanded } if options.is_empty() => {
            PropertyControl::Choice { options: enum_options_of(owner_property), expanded }
        }
        PropertyControl::ChoiceGrid { options, columns } if options.is_empty() => {
            PropertyControl::ChoiceGrid { options: enum_options_of(owner_property), columns }
        }
        other => other,
    }
}

fn shaped_choice(control: PropertyControl, control_kind: &str) -> PropertyControl {
    if control_kind == SEARCH_CONTROL {
        return PropertyControl::Search { options: Vec::new() };
    }
    if control_kind == WHEEL_CONTROL {
        return PropertyControl::ColourWheel;
    }

    let options = match control {
        PropertyControl::Choice { options, .. } | PropertyControl::ChoiceGrid { options, .. } => options,
        other => return other,
    };

    if control_kind == EXPANDED_CHOICE {
        return PropertyControl::Choice { options, expanded: true };
    }
    if let Some(columns) = control_kind.strip_prefix(GRID_CHOICE_PREFIX).and_then(|columns| columns.parse().ok()) {
        return PropertyControl::ChoiceGrid { options, columns };
    }

    PropertyControl::Choice { options, expanded: false }
}

fn control_of_swift_control(control_kind: &str, shown_text: &str) -> PropertyControl {
    let shown_numbers: Vec<&str> = shown_text.split('|').collect();
    let precision = shown_numbers.first().map_or(0, |number| decimal_places_of(number));

    match control_kind {
        "toggle" => PropertyControl::Toggle,
        SEARCH_CONTROL => PropertyControl::Search { options: Vec::new() },
        "choice" | "reference" => PropertyControl::Choice { options: Vec::new(), expanded: false },
        kind if kind == EXPANDED_CHOICE || kind.starts_with(GRID_CHOICE_PREFIX) => {
            PropertyControl::Choice { options: Vec::new(), expanded: false }
        }
        "number" if shown_numbers.len() > 1 => PropertyControl::Vector {
            length: u8::try_from(shown_numbers.len()).unwrap_or(u8::MAX),
            minimum: f64::NEG_INFINITY,
            maximum: f64::INFINITY,
            precision,
            unit: None,
        },
        "number" => PropertyControl::Number {
            minimum: f64::NEG_INFINITY,
            maximum: f64::INFINITY,
            step: 1.0,
            precision,
            unit: None,
            soft_range: None,
        },
        _ => PropertyControl::Text,
    }
}

fn decimal_places_of(number_text: &str) -> u8 {
    let decimals = number_text
        .split_once('.')
        .map_or(0, |(_, fraction)| fraction.chars().take_while(char::is_ascii_digit).count());

    u8::try_from(decimals).unwrap_or(u8::MAX)
}

fn preset_list_operation(options: &[ChoiceOption]) -> Option<PressedOperation> {
    let listed = options.first()?.identifier.strip_prefix(PRESET_PREFIX)?.split('.').next()?;

    preset_list_of(listed)?;

    Some(match listed.contains(PRESET_MENU_MARK) {
        true => PressedOperation::Menu { menu: listed.to_owned() },
        false => PressedOperation::Popover { panel: listed.to_owned() },
    })
}

fn choices_node(columns: &[&str]) -> PanelRow {
    let options: Vec<ChoiceOption> = columns[3..]
        .chunks(2)
        .map(|pair| ChoiceOption {
            identifier: unescaped_field(pair[0]),
            label: unescaped_field(pair[1]),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();

    let label = unescaped_field(columns[0]);
    let arrival = columns[2];

    if let Some(opens) = preset_list_operation(&options) {
        return operator_node(opens, &label, optional_text(columns[1]), arrival);
    }

    let menu = PanelRow::Property {
        field: PanelField::of(String::new()),
        label: label.clone(),
        control: PropertyControl::Choice { options, expanded: false },
        icon: optional_text(columns[1]),
        enabled: arrival.is_empty(),
    };

    if arrival.is_empty() {
        return menu;
    }

    PanelRow::Tooltip { text: arriving_tooltip(&label, arrival), children: vec![menu] }
}

pub fn unescaped_field(field: &str) -> String {
    if !field.contains('\\') {
        return field.to_owned();
    }

    let mut text = String::with_capacity(field.len());
    let mut characters = field.chars();

    while let Some(character) = characters.next() {
        if character != '\\' {
            text.push(character);
            continue;
        }

        match characters.next() {
            Some('n') => text.push('\n'),
            Some('t') => text.push('\t'),
            Some(other) => text.push(other),
            None => text.push('\\'),
        }
    }

    text
}
