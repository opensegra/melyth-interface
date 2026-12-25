use melyth_action_values::operator_connection::OperatorId;

pub const CONSOLE_PASTE: &str = OperatorId::CONSOLE_PASTE.idname();
pub const TEXT_BODY_CONTROL: &str = "text.body";
pub const CONSOLE_PROMPT_CONTROL: &str = "console.prompt";
pub const TEXT_CONTEXT_MENU: &str = "menu.TEXT_MT_context_menu";
pub const CONSOLE_CONTEXT_MENU: &str = "menu.CONSOLE_MT_context_menu";
pub const INFO_CONTEXT_MENU: &str = "menu.INFO_MT_context_menu";

const CONSOLE_EXECUTE: &str = OperatorId::CONSOLE_EXECUTE.idname();
const CONSOLE_COPY: &str = OperatorId::CONSOLE_COPY.idname();
const INFO_PICK: &str = "info.pick";
const INFO_PICK_EXTEND: &str = "info.pick.extend";
const INFO_SELECT_RANGE_SET: &str = "info.select_range.set";
const INFO_SELECT_RANGE_ADD: &str = "info.select_range.add";
const INFO_SELECT_ALL: &str = OperatorId::INFO_SELECT_ALL.idname();
const INFO_DESELECT_ALL: &str = "info.select_all.deselect";
const INFO_INVERT_SELECTION: &str = "info.select_all.invert";
const INFO_TOGGLE_SELECTION: &str = "info.select_all.toggle";
const INFO_SELECT_BOX: &str = OperatorId::INFO_SELECT_BOX.idname();
const INFO_DELETE: &str = OperatorId::INFO_REPORT_DELETE.idname();
const INFO_COPY: &str = OperatorId::INFO_REPORT_COPY.idname();
const NO_REPORT: &str = "none";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConsoleOperator {
    Execute { line: String },
    Copy { text: String },
    Paste,
}

impl ConsoleOperator {
    pub fn operator_id(&self) -> String {
        match self {
            Self::Execute { line } => format!("{CONSOLE_EXECUTE}:{line}"),
            Self::Copy { text } => format!("{CONSOLE_COPY}:{text}"),
            Self::Paste => CONSOLE_PASTE.to_owned(),
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        if operator_id == CONSOLE_PASTE {
            return Some(Self::Paste);
        }

        let (name, text) = operator_id.split_once(':')?;

        match name {
            CONSOLE_EXECUTE => Some(Self::Execute { line: text.to_owned() }),
            CONSOLE_COPY => Some(Self::Copy { text: text.to_owned() }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfoSelectAll {
    Select,
    Deselect,
    Invert,
    Toggle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InfoOperator {
    Pick { id: i64, extend: bool },
    SelectRange { start: Option<i64>, end: Option<i64>, adds: bool },
    SelectAll(InfoSelectAll),
    SelectBox,
    Delete,
    Copy,
}

fn report_word(id: Option<i64>) -> String {
    id.map_or_else(|| NO_REPORT.to_owned(), |id| id.to_string())
}

fn parse_report_word(word: &str) -> Option<Option<i64>> {
    if word == NO_REPORT {
        return Some(None);
    }

    word.parse().ok().map(Some)
}

impl InfoOperator {
    pub fn operator_id(&self) -> String {
        match self {
            Self::Pick { id, extend: false } => format!("{INFO_PICK}:{id}"),
            Self::Pick { id, extend: true } => format!("{INFO_PICK_EXTEND}:{id}"),
            Self::SelectRange { start, end, adds } => {
                let name = if *adds { INFO_SELECT_RANGE_ADD } else { INFO_SELECT_RANGE_SET };

                format!("{name}:{}:{}", report_word(*start), report_word(*end))
            }
            Self::SelectAll(InfoSelectAll::Select) => INFO_SELECT_ALL.to_owned(),
            Self::SelectAll(InfoSelectAll::Deselect) => INFO_DESELECT_ALL.to_owned(),
            Self::SelectAll(InfoSelectAll::Invert) => INFO_INVERT_SELECTION.to_owned(),
            Self::SelectAll(InfoSelectAll::Toggle) => INFO_TOGGLE_SELECTION.to_owned(),
            Self::SelectBox => INFO_SELECT_BOX.to_owned(),
            Self::Delete => INFO_DELETE.to_owned(),
            Self::Copy => INFO_COPY.to_owned(),
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        let whole = match operator_id {
            INFO_SELECT_ALL => Some(Self::SelectAll(InfoSelectAll::Select)),
            INFO_DESELECT_ALL => Some(Self::SelectAll(InfoSelectAll::Deselect)),
            INFO_INVERT_SELECTION => Some(Self::SelectAll(InfoSelectAll::Invert)),
            INFO_TOGGLE_SELECTION => Some(Self::SelectAll(InfoSelectAll::Toggle)),
            INFO_SELECT_BOX => Some(Self::SelectBox),
            INFO_DELETE => Some(Self::Delete),
            INFO_COPY => Some(Self::Copy),
            _ => None,
        };
        if whole.is_some() {
            return whole;
        }

        let (name, arguments) = operator_id.split_once(':')?;

        match name {
            INFO_PICK => arguments.parse().ok().map(|id| Self::Pick { id, extend: false }),
            INFO_PICK_EXTEND => arguments.parse().ok().map(|id| Self::Pick { id, extend: true }),
            INFO_SELECT_RANGE_SET | INFO_SELECT_RANGE_ADD => {
                let (start, end) = arguments.split_once(':')?;

                Some(Self::SelectRange {
                    start: parse_report_word(start)?,
                    end: parse_report_word(end)?,
                    adds: name == INFO_SELECT_RANGE_ADD,
                })
            }
            _ => None,
        }
    }
}
