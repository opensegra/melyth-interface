use std::path::PathBuf;

use melyth_interface::panels::panel_row::PanelRow;

const MAPPING_FOLDER: &str = "apps/melyth/docs/map/mapping";
const MAPPING_STEM: &str = "mapping-properties-controls";
const PANEL_TABLE_PREFIX: &str = "crates/interface/data/interface/panels/panels_";
const MAPPED_STATE: &str = "mapped";
const PANEL_LINE_PREFIX: &str = "panel\t";
const MAPPING_COLUMNS: usize = 10;

pub struct MappedControl {
    pub control: String,
    pub owner_file: String,
    pub owner_key: String,
    pub component: String,
}

pub struct TableRow {
    pub tab: String,
    pub panel: String,
    pub fields: Vec<String>,
}

impl TableRow {
    pub fn field(&self, index: usize) -> &str {
        self.fields.get(index).map_or("", String::as_str)
    }

    pub fn is_header(&self) -> bool {
        self.field(1) == "header"
    }

    pub fn kind(&self) -> &str {
        self.field(5)
    }

    pub fn key(&self) -> &str {
        self.field(6)
    }

    pub fn drawn_condition(&self) -> Option<&str> {
        self.field(3).strip_prefix("when ")
    }
}

pub fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

pub fn mapped_panel_controls() -> Vec<MappedControl> {
    let folder = workspace_root().join(MAPPING_FOLDER);
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.starts_with(MAPPING_STEM))
                .collect()
        })
        .unwrap_or_default();

    names.sort();

    let mut found = Vec::new();

    for name in names {
        let text = std::fs::read_to_string(folder.join(&name)).unwrap_or_default();

        found.extend(text.lines().skip(1).filter_map(mapped_control_of));
    }

    found
}

fn mapped_control_of(line: &str) -> Option<MappedControl> {
    let fields: Vec<&str> = line.split('\t').collect();
    if fields.len() != MAPPING_COLUMNS || fields[9] != MAPPED_STATE || !fields[5].starts_with(PANEL_TABLE_PREFIX) {
        return None;
    }

    let (file, key) = fields[5].split_once('@')?;

    Some(MappedControl {
        control: fields[0].to_owned(),
        owner_file: file.to_owned(),
        owner_key: key.to_owned(),
        component: fields[7].to_owned(),
    })
}

pub fn table_row(file: &str, key: &str) -> Option<TableRow> {
    let text = std::fs::read_to_string(workspace_root().join(file)).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let at = keyed_row_index(&lines, key)?;
    let fields = lines.get(at)?.split('\t').map(str::to_owned).collect();
    let panel_line = lines[..at].iter().rev().find(|candidate| candidate.starts_with(PANEL_LINE_PREFIX))?;
    let panel_fields: Vec<&str> = panel_line.split('\t').collect();

    Some(TableRow { tab: (*panel_fields.get(1)?).to_owned(), panel: (*panel_fields.get(2)?).to_owned(), fields })
}

pub fn keyed_row_index(lines: &[&str], key: &str) -> Option<usize> {
    let (panel, rest) = key.split_once('/')?;
    let (kind, keyed) = rest.split_once('/')?;
    let (row_key, ordinal) = match keyed.rsplit_once('#') {
        Some((row_key, ordinal)) if ordinal.parse::<usize>().is_ok() => (row_key, ordinal.parse::<usize>().ok()?),
        _ => (keyed, 1),
    };
    let start =
        lines.iter().position(|line| line.starts_with(PANEL_LINE_PREFIX) && line.split('\t').nth(2) == Some(panel))?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with(PANEL_LINE_PREFIX))
        .map_or(lines.len(), |offset| start + 1 + offset);

    (start + 1..end)
        .filter(|index| {
            let fields: Vec<&str> = lines[*index].split('\t').collect();

            fields.get(5) == Some(&kind) && fields.get(6) == Some(&row_key)
        })
        .nth(ordinal.checked_sub(1)?)
}

pub fn children_of(row: &PanelRow) -> &[PanelRow] {
    match row {
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Pulldown { children }
        | PanelRow::Indented { children, .. }
        | PanelRow::Bar { children }
        | PanelRow::Presented { children, .. } => children,
        _ => &[],
    }
}

pub fn children_of_mut(row: &mut PanelRow) -> &mut [PanelRow] {
    match row {
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Pulldown { children }
        | PanelRow::Indented { children, .. }
        | PanelRow::Bar { children }
        | PanelRow::Presented { children, .. } => children,
        _ => &mut [],
    }
}

pub fn enclosing_conditions<'rows>(
    rows: &'rows [PanelRow],
    wanted: &dyn Fn(&PanelRow) -> bool,
) -> Option<Vec<&'rows PanelRow>> {
    for row in rows {
        if wanted(row) {
            return Some(Vec::new());
        }

        if let Some(mut found) = enclosing_conditions(children_of(row), wanted) {
            found.push(row);
            return Some(found);
        }
    }

    None
}
