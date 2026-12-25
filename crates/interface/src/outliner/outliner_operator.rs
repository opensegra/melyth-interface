use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::names::name_words::words_after;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum OutlinerColumn {
    Exclude,
    Selectable,
    Hide,
    DisableInViewports,
    DisableInRenders,
    Holdout,
    IndirectOnly,
}

pub const COLUMN_COUNT: usize = 7;

impl OutlinerColumn {
    pub const ALL: [OutlinerColumn; COLUMN_COUNT] = [
        OutlinerColumn::Exclude,
        OutlinerColumn::Selectable,
        OutlinerColumn::Hide,
        OutlinerColumn::DisableInViewports,
        OutlinerColumn::DisableInRenders,
        OutlinerColumn::Holdout,
        OutlinerColumn::IndirectOnly,
    ];

    pub fn index(self) -> usize {
        match self {
            OutlinerColumn::Exclude => 0,
            OutlinerColumn::Selectable => 1,
            OutlinerColumn::Hide => 2,
            OutlinerColumn::DisableInViewports => 3,
            OutlinerColumn::DisableInRenders => 4,
            OutlinerColumn::Holdout => 5,
            OutlinerColumn::IndirectOnly => 6,
        }
    }

    pub fn word(self) -> &'static str {
        match self {
            OutlinerColumn::Exclude => "exclude",
            OutlinerColumn::Selectable => "selectable",
            OutlinerColumn::Hide => "hide",
            OutlinerColumn::DisableInViewports => "viewport",
            OutlinerColumn::DisableInRenders => "render",
            OutlinerColumn::Holdout => "holdout",
            OutlinerColumn::IndirectOnly => "indirect",
        }
    }

    fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|column| column.word() == word)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum RestrictionSpread {
    Row,
    Children,
    Isolate,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ActivateFlags {
    pub recursive: bool,
    pub extend: bool,
    pub range: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BoxSelectMode {
    Set,
    Add,
    Subtract,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct DropFlags {
    pub parents: bool,
    pub links: bool,
    pub drops_transform: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OutlinerOperator {
    Activate { row: String, flags: ActivateFlags },
    DeselectAll,
    SelectAll { inverts: bool },
    OpenClose { row: String },
    RefreshView,
    Restrict { row: String, column: OutlinerColumn, spread: RestrictionSpread },
    Rename { row: String, name: String },
    ToggleFakeUser { row: String },
    ToggleLock { row: String },
    ToggleEditMode { row: String, extend: bool },
    ActivateIconMember { member: String, extend: bool },
    RightClick { row: String },
    SelectBox { mode: BoxSelectMode, rows: Vec<String> },
    Drop { dragged: String, over: Option<String>, fraction_permille: u16, flags: DropFlags },
    NewCollection,
    PurgeUnused,
    SyncSelection,
    OverrideEditableToggle { row: String },
    MenuPick { operation: String, row: Option<String> },
}

const ACTIVATE: &str = OperatorId::OUTLINER_ITEM_ACTIVATE.idname();
const DESELECT_ALL: &str = "outliner.select_none";
const SELECT_ALL: &str = OperatorId::OUTLINER_SELECT_ALL.idname();
const INVERT_SELECTION: &str = "outliner.select_all_invert";
const OPEN_CLOSE: &str = OperatorId::OUTLINER_ITEM_OPENCLOSE.idname();
const REFRESH_VIEW: &str = "outliner.view_refresh";
const RENAME: &str = OperatorId::OUTLINER_ITEM_RENAME.idname();
const FAKE_USER: &str = "outliner.id_fake_user";
const LOCK: &str = "outliner.item_lock";
const EDIT_MODE: &str = "outliner.item_mode";
const EDIT_MODE_EXTEND: &str = "outliner.item_mode_extend";
const ICON_MEMBER: &str = "outliner.icon_member";
const ICON_MEMBER_EXTEND: &str = "outliner.icon_member_extend";
const RIGHT_CLICK: &str = "outliner.item_right_click";
const SELECT_BOX: &str = "outliner.select_box_";
const DROP: &str = OperatorId::OUTLINER_ITEM_DRAG_DROP.idname();
const NEW_COLLECTION: &str = OperatorId::OUTLINER_COLLECTION_NEW.idname();
const PURGE: &str = OperatorId::OUTLINER_ORPHANS_PURGE.idname();
const SYNC_SELECTION: &str = "outliner.sync_selection";
const OVERRIDE_EDITABLE_TOGGLE: &str = OperatorId::ED_LIB_ID_OVERRIDE_EDITABLE_TOGGLE.idname();
const MENU_PICK: &str = "outliner.menu";
const MENU_ROW_SEPARATOR: char = '|';
const RECURSIVE_SUFFIX: &str = "_recursive";
const EXTEND_SUFFIX: &str = "_extend";
const RANGE_SUFFIX: &str = "_range";
const ROW_SEPARATOR: char = ',';
const DROP_SEPARATOR: char = '|';

fn spread_word(spread: RestrictionSpread) -> &'static str {
    match spread {
        RestrictionSpread::Row => "toggle",
        RestrictionSpread::Children => "toggle_children",
        RestrictionSpread::Isolate => "isolate",
    }
}

fn spread_of_word(word: &str) -> Option<RestrictionSpread> {
    match word {
        "toggle" => Some(RestrictionSpread::Row),
        "toggle_children" => Some(RestrictionSpread::Children),
        "isolate" => Some(RestrictionSpread::Isolate),
        _ => None,
    }
}

fn box_mode_word(mode: BoxSelectMode) -> &'static str {
    match mode {
        BoxSelectMode::Set => "set",
        BoxSelectMode::Add => "add",
        BoxSelectMode::Subtract => "subtract",
    }
}

fn box_mode_of_word(word: &str) -> Option<BoxSelectMode> {
    match word {
        "set" => Some(BoxSelectMode::Set),
        "add" => Some(BoxSelectMode::Add),
        "subtract" => Some(BoxSelectMode::Subtract),
        _ => None,
    }
}

fn joined_id(name_parts: &[&str], row: &str) -> String {
    let name_length: usize = name_parts.iter().map(|part| part.len()).sum();
    let mut operator_id = String::with_capacity(name_length + 1 + row.len());

    for part in name_parts {
        operator_id.push_str(part);
    }

    operator_id.push(':');
    operator_id.push_str(row);

    operator_id
}

pub fn activate_id(row: &str, flags: ActivateFlags) -> String {
    joined_id(
        &[
            ACTIVATE,
            if flags.recursive { RECURSIVE_SUFFIX } else { "" },
            if flags.extend { EXTEND_SUFFIX } else { "" },
            if flags.range { RANGE_SUFFIX } else { "" },
        ],
        row,
    )
}

pub fn open_close_id(row: &str) -> String {
    joined_id(&[OPEN_CLOSE], row)
}

pub fn restriction_id(row: &str, column: OutlinerColumn, spread: RestrictionSpread) -> String {
    joined_id(&["outliner.", column.word(), "_", spread_word(spread)], row)
}

fn drop_flags_suffix(flags: DropFlags) -> String {
    let mut suffix = String::new();

    if flags.parents {
        suffix.push_str("_parent");
    }
    if flags.links {
        suffix.push_str("_link");
    }
    if flags.drops_transform {
        suffix.push_str("_keep");
    }

    suffix
}

fn ordered_flags<const COUNT: usize>(suffixes: &str, names: [&str; COUNT]) -> Option<[bool; COUNT]> {
    let mut words = suffixes.split('_');

    if !words.next()?.is_empty() {
        return None;
    }

    let mut flags = [false; COUNT];
    let mut next = 0;

    for word in words {
        let found = next + names.get(next..)?.iter().position(|name| *name == word)?;

        flags[found] = true;
        next = found + 1;
    }

    Some(flags)
}

fn parse_drop_flags(suffixes: &str) -> Option<DropFlags> {
    let [parents, links, drops_transform] = ordered_flags(suffixes, ["parent", "link", "keep"])?;

    Some(DropFlags { parents, links, drops_transform })
}

fn parse_activate_flags(suffixes: &str) -> Option<ActivateFlags> {
    let [recursive, extend, range] = ordered_flags(suffixes, ["recursive", "extend", "range"])?;

    Some(ActivateFlags { recursive, extend, range })
}

fn parse_restriction(name: &str, row: &str) -> Option<OutlinerOperator> {
    let words = words_after(name, &["outliner"], '.')?;
    let (column, spread) = words.split_once('_')?;

    Some(OutlinerOperator::Restrict {
        row: row.to_owned(),
        column: OutlinerColumn::of_word(column)?,
        spread: spread_of_word(spread)?,
    })
}

fn parse_drop(suffixes: &str, argument: &str) -> Option<OutlinerOperator> {
    let flags = parse_drop_flags(suffixes)?;
    let mut parts = argument.split(DROP_SEPARATOR);
    let dragged = parts.next().filter(|dragged| !dragged.is_empty())?.to_owned();
    let over = parts.next().filter(|over| !over.is_empty()).map(str::to_owned);
    let fraction_permille = parts.next()?.parse().ok()?;

    if parts.next().is_some() {
        return None;
    }

    Some(OutlinerOperator::Drop { dragged, over, fraction_permille, flags })
}

fn parse_fixed(operator_id: &str) -> Option<OutlinerOperator> {
    match operator_id {
        DESELECT_ALL => Some(OutlinerOperator::DeselectAll),
        SELECT_ALL => Some(OutlinerOperator::SelectAll { inverts: false }),
        INVERT_SELECTION => Some(OutlinerOperator::SelectAll { inverts: true }),
        REFRESH_VIEW => Some(OutlinerOperator::RefreshView),
        NEW_COLLECTION => Some(OutlinerOperator::NewCollection),
        PURGE => Some(OutlinerOperator::PurgeUnused),
        SYNC_SELECTION => Some(OutlinerOperator::SyncSelection),
        _ => None,
    }
}

fn parse_with_argument(name: &str, argument: &str) -> Option<OutlinerOperator> {
    let row = argument.to_owned();

    match name {
        OPEN_CLOSE => Some(OutlinerOperator::OpenClose { row }),
        FAKE_USER => Some(OutlinerOperator::ToggleFakeUser { row }),
        LOCK => Some(OutlinerOperator::ToggleLock { row }),
        EDIT_MODE => Some(OutlinerOperator::ToggleEditMode { row, extend: false }),
        EDIT_MODE_EXTEND => Some(OutlinerOperator::ToggleEditMode { row, extend: true }),
        ICON_MEMBER => Some(OutlinerOperator::ActivateIconMember { member: row, extend: false }),
        ICON_MEMBER_EXTEND => Some(OutlinerOperator::ActivateIconMember { member: row, extend: true }),
        OVERRIDE_EDITABLE_TOGGLE => Some(OutlinerOperator::OverrideEditableToggle { row }),
        RIGHT_CLICK => Some(OutlinerOperator::RightClick { row }),
        RENAME => {
            let (row, name) = argument.split_once('=')?;

            (!row.is_empty()).then(|| OutlinerOperator::Rename { row: row.to_owned(), name: name.to_owned() })
        }
        _ => None,
    }
}

impl OutlinerOperator {
    pub fn operator_id(&self) -> String {
        match self {
            Self::Activate { row, flags } => activate_id(row, *flags),
            Self::DeselectAll => DESELECT_ALL.to_owned(),
            Self::SelectAll { inverts: false } => SELECT_ALL.to_owned(),
            Self::SelectAll { inverts: true } => INVERT_SELECTION.to_owned(),
            Self::OpenClose { row } => open_close_id(row),
            Self::RefreshView => REFRESH_VIEW.to_owned(),
            Self::Restrict { row, column, spread } => restriction_id(row, *column, *spread),
            Self::Rename { row, name } => format!("{RENAME}:{row}={name}"),
            Self::ToggleFakeUser { row } => joined_id(&[FAKE_USER], row),
            Self::ToggleLock { row } => joined_id(&[LOCK], row),
            Self::ToggleEditMode { row, extend } => {
                joined_id(&[if *extend { EDIT_MODE_EXTEND } else { EDIT_MODE }], row)
            }
            Self::ActivateIconMember { member, extend } => {
                joined_id(&[if *extend { ICON_MEMBER_EXTEND } else { ICON_MEMBER }], member)
            }
            Self::RightClick { row } => joined_id(&[RIGHT_CLICK], row),
            Self::SelectBox { mode, rows } => {
                joined_id(&[SELECT_BOX, box_mode_word(*mode)], &rows.join(&ROW_SEPARATOR.to_string()))
            }
            Self::Drop { dragged, over, fraction_permille, flags } => format!(
                "{DROP}{}:{dragged}{DROP_SEPARATOR}{}{DROP_SEPARATOR}{fraction_permille}",
                drop_flags_suffix(*flags),
                over.as_deref().unwrap_or("")
            ),
            Self::NewCollection => NEW_COLLECTION.to_owned(),
            Self::PurgeUnused => PURGE.to_owned(),
            Self::SyncSelection => SYNC_SELECTION.to_owned(),
            Self::OverrideEditableToggle { row } => joined_id(&[OVERRIDE_EDITABLE_TOGGLE], row),
            Self::MenuPick { operation, row } => {
                format!("{MENU_PICK}:{operation}{MENU_ROW_SEPARATOR}{}", row.as_deref().unwrap_or(""))
            }
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        if let Some(fixed) = parse_fixed(operator_id) {
            return Some(fixed);
        }

        let (name, argument) = operator_id.split_once(':')?;
        if argument.is_empty() {
            return None;
        }

        if name == MENU_PICK {
            let (operation, row) = argument.split_once(MENU_ROW_SEPARATOR)?;

            return (!operation.is_empty()).then(|| Self::MenuPick {
                operation: operation.to_owned(),
                row: (!row.is_empty()).then(|| row.to_owned()),
            });
        }
        if let Some(mode) = name.strip_prefix(SELECT_BOX) {
            let rows = argument.split(ROW_SEPARATOR).map(str::to_owned).collect();

            return Some(Self::SelectBox { mode: box_mode_of_word(mode)?, rows });
        }
        if let Some(suffixes) = name.strip_prefix(DROP) {
            return parse_drop(suffixes, argument);
        }
        if let Some(suffixes) = name.strip_prefix(ACTIVATE) {
            return parse_activate_flags(suffixes).map(|flags| Self::Activate { row: argument.to_owned(), flags });
        }
        if let Some(parsed) = parse_with_argument(name, argument) {
            return Some(parsed);
        }

        parse_restriction(name, argument)
    }
}
