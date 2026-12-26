use std::collections::HashMap;
use std::sync::OnceLock;

use crate::panels::panel_tables::{optional_text, panel_subject_condition, unescaped_field};
use crate::panels::shown_condition::Condition;
use crate::panels::shown_rows::ShownRowRule;
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::names::name_words::words_after;

static RECORDED_PANEL_SOURCES: [&str; 4] = [
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_panels_properties.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_panels_viewport.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_panels_editors.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_panels_preferences.tsv"),
];

static RECORDED_MENU_SOURCES: [&str; 5] = [
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_menus_editors.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_menus_outliner.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_menus_timeline.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_menus_topbar.tsv"),
    include_str!("../../../../../melyth-engine/crates/engine/reference-record/panels/recorded_menus_viewport.tsv"),
];

const FIRST_CHOICE_COLUMN: usize = 9;
const CHOICE_COLUMNS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecordedRowKind {
    Operation,
    Submenu,
    Property,
    Choices,
    List,
    Contents,
    Label,
    Separator,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedRowRule {
    pub kind: RecordedRowKind,
    pub key: String,
    pub operator: Option<OperatorId>,
    pub title: String,
    pub arrives: Option<String>,
    pub icon: Option<String>,
    pub shown_when: Option<String>,
    pub choices: Vec<RecordedRowRule>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedPanel {
    pub id: String,
    pub tab: String,
    pub title: String,
    pub parent: Option<String>,
    pub closed_at_first: bool,
    pub hides_header: bool,
    pub shown_when: Option<String>,
    pub header: Vec<RecordedRowRule>,
    pub preset: Vec<RecordedRowRule>,
    pub body: Vec<RecordedRowRule>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedInterfaceMenu {
    pub id: String,
    pub title: String,
    pub searches_on_key_press: bool,
    pub rows: Vec<RecordedRowRule>,
}

struct RecordedTab {
    panels: OnceLock<RecordedTabPanels>,
}

struct RecordedTabPanels {
    panels: Vec<RecordedPanel>,
    by_id: HashMap<String, usize>,
}

static RECORDED_TABS: OnceLock<HashMap<&'static str, RecordedTab>> = OnceLock::new();
static RECORDED_PANEL_TABS: OnceLock<HashMap<&'static str, &'static str>> = OnceLock::new();
static RECORDED_MENUS: OnceLock<HashMap<&'static str, OnceLock<Option<RecordedInterfaceMenu>>>> = OnceLock::new();

pub fn prepare_recorded_tables() {
    RECORDED_TABS.get_or_init(recorded_tabs);
    RECORDED_PANEL_TABS.get_or_init(recorded_panel_tabs);
    RECORDED_MENUS.get_or_init(recorded_menu_ids);
    recorded_panels_of_tab("render");
}

pub fn recorded_table_sources() -> impl Iterator<Item = &'static str> {
    RECORDED_PANEL_SOURCES.iter().chain(RECORDED_MENU_SOURCES.iter()).copied()
}

fn loaded_tab(tab: &str) -> Option<&'static RecordedTabPanels> {
    let recorded = RECORDED_TABS.get_or_init(recorded_tabs).get(tab)?;

    Some(recorded.panels.get_or_init(|| indexed_tab_panels(built_recorded_panels(tab))))
}

pub fn recorded_panels_of_tab(tab: &str) -> &'static [RecordedPanel] {
    loaded_tab(tab).map_or(&[], |loaded| loaded.panels.as_slice())
}

pub fn recorded_panel(id: &str) -> Option<&'static RecordedPanel> {
    let tab = RECORDED_PANEL_TABS.get_or_init(recorded_panel_tabs).get(id).copied()?;
    let loaded = loaded_tab(tab)?;

    loaded.by_id.get(id).map(|index| &loaded.panels[*index])
}

fn indexed_tab_panels(panels: Vec<RecordedPanel>) -> RecordedTabPanels {
    let mut by_id = HashMap::with_capacity(panels.len());

    for (index, panel) in panels.iter().enumerate() {
        by_id.entry(panel.id.clone()).or_insert(index);
    }

    RecordedTabPanels { panels, by_id }
}

fn recorded_tabs() -> HashMap<&'static str, RecordedTab> {
    RECORDED_PANEL_TABS
        .get_or_init(recorded_panel_tabs)
        .values()
        .map(|tab| (*tab, RecordedTab { panels: OnceLock::new() }))
        .collect()
}

fn recorded_panel_tabs() -> HashMap<&'static str, &'static str> {
    let mut tabs = HashMap::new();

    for line in recorded_lines(&RECORDED_PANEL_SOURCES) {
        let Some(mut fields) = words_after(line, &["panel"], '\t').map(|fields| fields.split('\t')) else {
            continue;
        };
        let (Some(tab), Some(id)) = (fields.next(), fields.next()) else { continue };

        tabs.entry(id).or_insert(tab);
    }

    tabs
}

fn recorded_menu_ids() -> HashMap<&'static str, OnceLock<Option<RecordedInterfaceMenu>>> {
    let mut menus = HashMap::new();

    for line in recorded_lines(&RECORDED_MENU_SOURCES) {
        let mut fields = line.split('\t');
        if fields.next() != Some("menu") {
            continue;
        }

        if let Some(id) = fields.next() {
            menus.entry(id).or_insert_with(OnceLock::new);
        }
    }

    menus
}

pub fn recorded_menu(id: &str) -> Option<&'static RecordedInterfaceMenu> {
    let recorded = RECORDED_MENUS.get_or_init(recorded_menu_ids).get(id)?;

    recorded.get_or_init(|| built_recorded_menu(id)).as_ref()
}

pub fn operation_of_recorded_row(row: &RecordedRowRule) -> Option<OperatorId> {
    row.operator.filter(|_| row.kind == RecordedRowKind::Operation)
}

pub fn operation_key_of_recorded_row(row: &RecordedRowRule) -> Option<&str> {
    (row.kind == RecordedRowKind::Operation).then_some(row.key.as_str())
}

pub fn row_rules_of_recorded_rows(rows: &[RecordedRowRule]) -> Vec<ShownRowRule> {
    rows.iter()
        .map(|row| ShownRowRule {
            shown_when: row.shown_when.as_deref().map(Condition::from),
            operation: operation_key_of_recorded_row(row).map(str::to_owned),
            is_separator: row.kind == RecordedRowKind::Separator,
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RecordedSection {
    Header,
    Preset,
    Body,
}

fn recorded_lines(sources: &'static [&'static str]) -> impl Iterator<Item = &'static str> {
    sources.iter().flat_map(|source| source.lines()).filter(|line| !line.is_empty())
}

fn built_recorded_panels(tab: &str) -> Vec<RecordedPanel> {
    let mut panels: Vec<RecordedPanel> = Vec::new();
    let mut fields: Vec<&'static str> = Vec::with_capacity(32);
    let mut in_tab = false;

    for line in recorded_lines(&RECORDED_PANEL_SOURCES) {
        fields.clear();
        fields.extend(line.split('\t'));

        match fields.first().copied() {
            Some("panel") => {
                in_tab = fields.get(1).copied() == Some(tab);
                if !in_tab {
                    continue;
                }

                match parsed_recorded_panel(&fields) {
                    Some(panel) => panels.push(panel),
                    None => in_tab = false,
                }
            }
            Some("row") if in_tab => {
                if let (Some((section, row)), Some(panel)) = (parsed_recorded_row(&fields), panels.last_mut()) {
                    match section {
                        RecordedSection::Header => panel.header.push(row),
                        RecordedSection::Preset => panel.preset.push(row),
                        RecordedSection::Body => panel.body.push(row),
                    }
                }
            }
            _ => {}
        }
    }

    panels
}

fn built_recorded_menu(id: &str) -> Option<RecordedInterfaceMenu> {
    let mut found: Option<RecordedInterfaceMenu> = None;

    for line in recorded_lines(&RECORDED_MENU_SOURCES) {
        let fields: Vec<&'static str> = line.split('\t').collect();

        match (fields.first().copied(), &mut found) {
            (Some("menu"), Some(_)) => break,
            (Some("menu"), None) if fields.get(1).copied() == Some(id) => {
                found = Some(RecordedInterfaceMenu {
                    id: id.to_owned(),
                    title: unescaped_field(fields.get(2).copied().unwrap_or_default()),
                    searches_on_key_press: fields.get(3).copied() == Some("1"),
                    rows: Vec::new(),
                });
            }
            (Some("row"), Some(menu)) => {
                if let Some((_, row)) = parsed_recorded_row(&fields) {
                    menu.rows.push(row);
                }
            }
            _ => {}
        }
    }

    found
}

fn parsed_recorded_panel(fields: &[&'static str]) -> Option<RecordedPanel> {
    if fields.len() != 9 {
        return None;
    }

    let shown_when = condition_with_subject(fields[6], fields[7]);

    Some(RecordedPanel {
        id: unescaped_field(fields[2]),
        tab: unescaped_field(fields[1]),
        title: unescaped_field(fields[3]),
        parent: optional_text(fields[8]),
        closed_at_first: fields[4] == "1",
        hides_header: fields[5] == "1",
        shown_when,
        header: Vec::new(),
        preset: Vec::new(),
        body: Vec::new(),
    })
}

fn parsed_recorded_row(fields: &[&'static str]) -> Option<(RecordedSection, RecordedRowRule)> {
    let column = |index: usize| fields.get(index).copied().unwrap_or_default();
    let section = recorded_section(column(1))?;
    let kind = recorded_row_kind(column(2))?;

    let key = unescaped_field(column(3));
    let operator =
        (kind == RecordedRowKind::Operation).then(|| OperatorId::split_call(&key)).flatten().map(|(id, _)| id);
    let row = RecordedRowRule {
        kind,
        key,
        operator,
        title: unescaped_field(column(4)),
        arrives: optional_text(column(5)),
        icon: optional_text(column(6)),
        shown_when: condition_with_subject(column(7), column(8)),
        choices: match kind {
            RecordedRowKind::Choices => fields.get(FIRST_CHOICE_COLUMN..).map(recorded_choices).unwrap_or_default(),
            _ => Vec::new(),
        },
    };

    Some((section, row))
}

fn recorded_choices(columns: &[&'static str]) -> Vec<RecordedRowRule> {
    columns
        .chunks(CHOICE_COLUMNS)
        .filter(|choice| choice.first().is_some_and(|key| !key.is_empty()))
        .map(|choice| {
            let column = |index: usize| choice.get(index).copied().unwrap_or_default();
            let key = unescaped_field(column(0));

            RecordedRowRule {
                kind: RecordedRowKind::Operation,
                operator: OperatorId::split_call(&key).map(|(id, _)| id),
                key,
                title: unescaped_field(column(1)),
                arrives: optional_text(column(2)),
                icon: optional_text(column(3)),
                shown_when: None,
                choices: Vec::new(),
            }
        })
        .collect()
}

fn recorded_section(name: &str) -> Option<RecordedSection> {
    match name {
        "header" => Some(RecordedSection::Header),
        "preset" => Some(RecordedSection::Preset),
        "body" => Some(RecordedSection::Body),
        _ => None,
    }
}

fn recorded_row_kind(name: &str) -> Option<RecordedRowKind> {
    match name {
        "operation" => Some(RecordedRowKind::Operation),
        "submenu" => Some(RecordedRowKind::Submenu),
        "property" => Some(RecordedRowKind::Property),
        "choices" => Some(RecordedRowKind::Choices),
        "list" => Some(RecordedRowKind::List),
        "contents" => Some(RecordedRowKind::Contents),
        "label" => Some(RecordedRowKind::Label),
        "separator" => Some(RecordedRowKind::Separator),
        _ => None,
    }
}

fn condition_with_subject(state_condition: &str, subject_line_number: &str) -> Option<String> {
    let state = optional_text(state_condition);
    let subject = subject_clause_of(subject_line_number);

    match (state, subject) {
        (Some(state), Some(subject)) => Some(format!("{state} && {subject}")),
        (state, subject) => state.or(subject),
    }
}

fn subject_clause_of(subject_line_number: &str) -> Option<String> {
    let line_number = subject_line_number.parse::<usize>().ok()?;
    let condition = panel_subject_condition(line_number)?;

    Some(format!("subject {condition}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_definition::PanelDefinition;
    use crate::panels::panel_tables::panels_of_tab;
    use crate::panels::physics_layouts::physics_kind_of_panel;
    use crate::panels::physics_panels::physics_panels;
    use crate::panels::properties_content::{PhysicsCard, PropertiesContent};

    fn physics_card_panel(id: &str, tab: &str) -> Option<PanelDefinition> {
        let kind = physics_kind_of_panel(id)?;
        let content = PropertiesContent {
            physics: vec![PhysicsCard {
                kind: kind.to_owned(),
                tab: tab.to_owned(),
                struct_name: String::new(),
                path: String::new(),
                object_path: String::new(),
                cache_slot: 0,
            }],
            ..PropertiesContent::default()
        };

        physics_panels(&content, tab).into_iter().find(|panel| panel.id == id)
    }

    #[test]
    fn a_recorded_panel_is_found_by_its_id_and_names_the_tab_it_was_recorded_in() {
        let Some(transform) = recorded_panel("OBJECT_PT_transform") else {
            panic!("the recorded tables hold OBJECT_PT_transform");
        };

        assert_eq!(transform.id, "OBJECT_PT_transform");
        assert_eq!(transform.tab, "object");
        assert!(recorded_panels_of_tab(&transform.tab).iter().any(|panel| panel.id == transform.id));
        assert_eq!(recorded_panel("SHELL_PT_never_recorded"), None);
    }

    #[test]
    fn every_recorded_panel_a_generated_table_holds_keeps_its_recorded_tab_and_title() {
        let mut compared = 0;

        for (id, tab) in recorded_panel_tabs() {
            let Some(recorded) = recorded_panel(id) else {
                panic!("the recorded tables hold {id}");
            };

            let tabled = panels_of_tab(tab).iter().find(|panel| panel.id == id).cloned();
            let built = tabled.or_else(|| physics_card_panel(id, tab));

            if let Some(built) = built {
                compared += 1;

                assert_eq!(built.tab, recorded.tab, "{id}");
                assert_eq!(built.title, recorded.title, "{id}");
            }
        }

        assert!(compared > 900, "only {compared} recorded panels are built from a generated table");
    }

    #[test]
    fn a_recorded_menu_keeps_the_row_order_the_shell_draws() {
        let Some(menu) = recorded_menu("VIEW3D_MT_object") else {
            panic!("the recorded tables hold VIEW3D_MT_object");
        };

        assert_eq!(menu.id, "VIEW3D_MT_object");
        assert_eq!(menu.title, "Object");
        assert!(!menu.searches_on_key_press);
        assert!(menu.rows.iter().any(|row| row.kind == RecordedRowKind::Separator), "{} rows", menu.rows.len());
        assert!(menu.rows.iter().any(|row| row.kind == RecordedRowKind::Submenu), "{} rows", menu.rows.len());
        assert_eq!(recorded_menu("VIEW3D_MT_never_recorded"), None);
    }

    #[test]
    fn a_rows_operation_is_its_key_only_where_the_row_runs_one() {
        let rows = vec![
            RecordedRowRule {
                kind: RecordedRowKind::Operation,
                key: OperatorId::OBJECT_DELETE.idname().to_owned(),
                operator: Some(OperatorId::OBJECT_DELETE),
                title: "Delete".to_owned(),
                arrives: None,
                icon: None,
                shown_when: None,
                choices: Vec::new(),
            },
            RecordedRowRule {
                kind: RecordedRowKind::Submenu,
                key: "VIEW3D_MT_object".to_owned(),
                operator: None,
                title: "Object".to_owned(),
                arrives: None,
                icon: None,
                shown_when: None,
                choices: Vec::new(),
            },
            RecordedRowRule {
                kind: RecordedRowKind::Separator,
                key: String::new(),
                operator: None,
                title: String::new(),
                arrives: None,
                icon: None,
                shown_when: None,
                choices: Vec::new(),
            },
        ];
        let rules = row_rules_of_recorded_rows(&rows);

        assert_eq!(rules[0].operation.as_deref(), Some(OperatorId::OBJECT_DELETE.idname()));
        assert_eq!(operation_of_recorded_row(&rows[0]), Some(OperatorId::OBJECT_DELETE));
        assert_eq!(operation_of_recorded_row(&rows[1]), None);
        assert_eq!(rules[1].operation, None);
        assert!(!rules[1].is_separator);
        assert!(rules[2].is_separator);
    }

    #[test]
    fn a_recorded_menu_row_carries_the_operator_its_call_names_from_when_the_table_is_read() {
        let Some(menu) = recorded_menu("VIEW3D_MT_mesh_add") else {
            panic!("the recorded tables hold VIEW3D_MT_mesh_add");
        };

        let operators: Vec<OperatorId> = menu.rows.iter().filter_map(operation_of_recorded_row).collect();
        let keyed = recorded_menu("ANIM_MT_keyframe_insert_pie")
            .and_then(|pie| pie.rows.iter().find(|row| row.key == "anim.keyframe_insert_by_name.location"))
            .and_then(operation_of_recorded_row);

        assert!(operators.contains(&OperatorId::MESH_PRIMITIVE_CUBE_ADD), "{operators:?}");
        assert_eq!(keyed, OperatorId::from_idname("anim.keyframe_insert_by_name"));
    }

    #[test]
    fn a_recorded_subject_index_is_read_as_the_clause_its_condition_spells() {
        let subject = subject_clause_of("1");
        let first = panel_subject_condition(1).map(|condition| format!("subject {condition}"));

        assert_eq!(subject, first);
        assert_eq!(subject_clause_of(""), None);
        assert_eq!(condition_with_subject("state in objectMesh", ""), Some("state in objectMesh".to_owned()));
        assert_eq!(
            condition_with_subject("state in objectMesh", "1"),
            subject.map(|subject| format!("state in objectMesh && {subject}"))
        );
    }
}
