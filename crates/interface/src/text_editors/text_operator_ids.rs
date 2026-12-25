use melyth_action_values::operator_connection::OperatorId;

pub const TEXT_NEW: &str = OperatorId::TEXT_NEW.idname();
pub const TEXT_OPEN: &str = OperatorId::TEXT_OPEN.idname();
pub const TEXT_RUN_SCRIPT: &str = OperatorId::TEXT_RUN_SCRIPT.idname();
pub const TEXT_UPDATE_SHADER: &str = OperatorId::TEXT_UPDATE_SHADER.idname();

const SHOWN_TEXT: &str = "space_text.text";
const TEXT_RELOAD: &str = OperatorId::TEXT_RELOAD.idname();
const TEXT_SAVE: &str = OperatorId::TEXT_SAVE.idname();
const TEXT_MAKE_INTERNAL: &str = OperatorId::TEXT_MAKE_INTERNAL.idname();
const TEXT_INSERT: &str = OperatorId::TEXT_INSERT.idname();
const TEXT_DELETE: &str = OperatorId::TEXT_DELETE.idname();
const TEXT_LINE_BREAK: &str = OperatorId::TEXT_LINE_BREAK.idname();
const TEXT_INDENT: &str = OperatorId::TEXT_INDENT.idname();
const TEXT_UNINDENT: &str = OperatorId::TEXT_UNINDENT.idname();
const TEXT_INDENT_OR_AUTOCOMPLETE: &str = OperatorId::TEXT_INDENT_OR_AUTOCOMPLETE.idname();
const TEXT_COMMENT_TOGGLE: &str = OperatorId::TEXT_COMMENT_TOGGLE.idname();
const TEXT_DUPLICATE_LINE: &str = OperatorId::TEXT_DUPLICATE_LINE.idname();
const TEXT_MOVE_LINES: &str = OperatorId::TEXT_MOVE_LINES.idname();
const TEXT_CUT: &str = OperatorId::TEXT_CUT.idname();
const TEXT_COPY: &str = OperatorId::TEXT_COPY.idname();
const TEXT_PASTE: &str = OperatorId::TEXT_PASTE.idname();
const TEXT_MOVE: &str = OperatorId::TEXT_MOVE.idname();
const TEXT_MOVE_SELECT: &str = OperatorId::TEXT_MOVE_SELECT.idname();
const TEXT_CURSOR_SET: &str = OperatorId::TEXT_CURSOR_SET.idname();
const TEXT_SELECTION_SET: &str = OperatorId::TEXT_SELECTION_SET.idname();
const TEXT_JUMP: &str = OperatorId::TEXT_JUMP.idname();
const TEXT_SELECT_ALL: &str = OperatorId::TEXT_SELECT_ALL.idname();
const TEXT_SELECT_LINE: &str = OperatorId::TEXT_SELECT_LINE.idname();
const TEXT_SELECT_WORD: &str = OperatorId::TEXT_SELECT_WORD.idname();
const TEXT_LINE_NUMBER: &str = OperatorId::TEXT_LINE_NUMBER.idname();
const TEXT_OVERWRITE_TOGGLE: &str = OperatorId::TEXT_OVERWRITE_TOGGLE.idname();
const TEXT_START_FIND: &str = OperatorId::TEXT_START_FIND.idname();
const TEXT_FIND: &str = OperatorId::TEXT_FIND.idname();
const TEXT_FIND_SET_SELECTED: &str = OperatorId::TEXT_FIND_SET_SELECTED.idname();
const TEXT_REPLACE: &str = OperatorId::TEXT_REPLACE.idname();
const TEXT_REPLACE_ALL: &str = "text.replace.all";
const TEXT_REPLACE_SET_SELECTED: &str = OperatorId::TEXT_REPLACE_SET_SELECTED.idname();
const TEXT_AUTOCOMPLETE: &str = OperatorId::TEXT_AUTOCOMPLETE.idname();
const TEXT_TO_OBJECT: &str = OperatorId::TEXT_TO_3D_OBJECT.idname();
const TEXT_TO_OBJECT_PER_LINE: &str = "text.to_3d_object.split_lines";
const TEXT_MOVE_LINES_UP: &str = "text.move_lines.up";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextMoveStep {
    LineBegin,
    LineEnd,
    FileTop,
    FileBottom,
    PreviousCharacter,
    NextCharacter,
    PreviousWord,
    NextWord,
    PreviousLine,
    NextLine,
    PreviousPage { lines: usize },
    NextPage { lines: usize },
}

impl TextMoveStep {
    fn suffix(&self) -> String {
        match self {
            Self::LineBegin => String::new(),
            Self::LineEnd => ".line_end".to_owned(),
            Self::FileTop => ".file_top".to_owned(),
            Self::FileBottom => ".file_bottom".to_owned(),
            Self::PreviousCharacter => ".previous_character".to_owned(),
            Self::NextCharacter => ".next_character".to_owned(),
            Self::PreviousWord => ".previous_word".to_owned(),
            Self::NextWord => ".next_word".to_owned(),
            Self::PreviousLine => ".previous_line".to_owned(),
            Self::NextLine => ".next_line".to_owned(),
            Self::PreviousPage { lines } => format!(".previous_page:{lines}"),
            Self::NextPage { lines } => format!(".next_page:{lines}"),
        }
    }

    fn parse(suffix: &str, arguments: Option<&str>) -> Option<Self> {
        let page_lines = || arguments.and_then(|lines| lines.parse().ok());

        match suffix {
            "" => Some(Self::LineBegin),
            ".line_end" => Some(Self::LineEnd),
            ".file_top" => Some(Self::FileTop),
            ".file_bottom" => Some(Self::FileBottom),
            ".previous_character" => Some(Self::PreviousCharacter),
            ".next_character" => Some(Self::NextCharacter),
            ".previous_word" => Some(Self::PreviousWord),
            ".next_word" => Some(Self::NextWord),
            ".previous_line" => Some(Self::PreviousLine),
            ".next_line" => Some(Self::NextLine),
            ".previous_page" => Some(Self::PreviousPage { lines: page_lines()? }),
            ".next_page" => Some(Self::NextPage { lines: page_lines()? }),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextDeleteStep {
    NextCharacter,
    PreviousCharacter,
    NextWord,
    PreviousWord,
}

impl TextDeleteStep {
    fn suffix(&self) -> &'static str {
        match self {
            Self::NextCharacter => "",
            Self::PreviousCharacter => ".previous_character",
            Self::NextWord => ".next_word",
            Self::PreviousWord => ".previous_word",
        }
    }

    fn parse(suffix: &str) -> Option<Self> {
        match suffix {
            "" => Some(Self::NextCharacter),
            ".previous_character" => Some(Self::PreviousCharacter),
            ".next_word" => Some(Self::NextWord),
            ".previous_word" => Some(Self::PreviousWord),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextOperator {
    New,
    Open,
    Reload,
    Save,
    MakeInternal,
    RunScript,
    UpdateShader,
    Insert { text: String },
    Delete { step: TextDeleteStep },
    LineBreak,
    Indent,
    Unindent,
    IndentOrAutocomplete,
    CommentToggle,
    DuplicateLine,
    MoveLines { upwards: bool },
    Cut,
    Copy,
    Paste { text: Option<String> },
    Move { step: TextMoveStep, extends_selection: bool },
    CursorSet { line: usize, column_bytes: usize },
    SelectionSet { line: usize, column_bytes: usize },
    Jump { line: Option<usize> },
    SelectAll,
    SelectLine,
    SelectWord,
    LineNumber { typed: String },
    OverwriteToggle,
    StartFind,
    Find,
    FindSetSelected,
    Replace { every_match: bool },
    ReplaceSetSelected,
    Autocomplete,
    ToObject { one_per_line: bool },
    Browse,
    Show { name: String },
}

fn two_numbers(arguments: Option<&str>) -> Option<(usize, usize)> {
    let (first, second) = arguments?.split_once(':')?;

    Some((first.parse().ok()?, second.parse().ok()?))
}

impl TextOperator {
    pub fn operator_id(&self) -> String {
        match self {
            Self::New => TEXT_NEW.to_owned(),
            Self::Open => TEXT_OPEN.to_owned(),
            Self::Reload => TEXT_RELOAD.to_owned(),
            Self::Save => TEXT_SAVE.to_owned(),
            Self::MakeInternal => TEXT_MAKE_INTERNAL.to_owned(),
            Self::RunScript => TEXT_RUN_SCRIPT.to_owned(),
            Self::UpdateShader => TEXT_UPDATE_SHADER.to_owned(),
            Self::Insert { text } => format!("{TEXT_INSERT}:{text}"),
            Self::Delete { step } => format!("{TEXT_DELETE}{}", step.suffix()),
            Self::LineBreak => TEXT_LINE_BREAK.to_owned(),
            Self::Indent => TEXT_INDENT.to_owned(),
            Self::Unindent => TEXT_UNINDENT.to_owned(),
            Self::IndentOrAutocomplete => TEXT_INDENT_OR_AUTOCOMPLETE.to_owned(),
            Self::CommentToggle => TEXT_COMMENT_TOGGLE.to_owned(),
            Self::DuplicateLine => TEXT_DUPLICATE_LINE.to_owned(),
            Self::MoveLines { upwards: true } => TEXT_MOVE_LINES_UP.to_owned(),
            Self::MoveLines { upwards: false } => TEXT_MOVE_LINES.to_owned(),
            Self::Cut => TEXT_CUT.to_owned(),
            Self::Copy => TEXT_COPY.to_owned(),
            Self::Paste { text: None } => TEXT_PASTE.to_owned(),
            Self::Paste { text: Some(text) } => format!("{TEXT_PASTE}:{text}"),
            Self::Move { step, extends_selection } => {
                let name = if *extends_selection { TEXT_MOVE_SELECT } else { TEXT_MOVE };

                format!("{name}{}", step.suffix())
            }
            Self::CursorSet { line, column_bytes } => format!("{TEXT_CURSOR_SET}:{line}:{column_bytes}"),
            Self::SelectionSet { line, column_bytes } => format!("{TEXT_SELECTION_SET}:{line}:{column_bytes}"),
            Self::Jump { line: None } => TEXT_JUMP.to_owned(),
            Self::Jump { line: Some(line) } => format!("{TEXT_JUMP}:{line}"),
            Self::SelectAll => TEXT_SELECT_ALL.to_owned(),
            Self::SelectLine => TEXT_SELECT_LINE.to_owned(),
            Self::SelectWord => TEXT_SELECT_WORD.to_owned(),
            Self::LineNumber { typed } => format!("{TEXT_LINE_NUMBER}:{typed}"),
            Self::OverwriteToggle => TEXT_OVERWRITE_TOGGLE.to_owned(),
            Self::StartFind => TEXT_START_FIND.to_owned(),
            Self::Find => TEXT_FIND.to_owned(),
            Self::FindSetSelected => TEXT_FIND_SET_SELECTED.to_owned(),
            Self::Replace { every_match: true } => TEXT_REPLACE_ALL.to_owned(),
            Self::Replace { every_match: false } => TEXT_REPLACE.to_owned(),
            Self::ReplaceSetSelected => TEXT_REPLACE_SET_SELECTED.to_owned(),
            Self::Autocomplete => TEXT_AUTOCOMPLETE.to_owned(),
            Self::ToObject { one_per_line: true } => TEXT_TO_OBJECT_PER_LINE.to_owned(),
            Self::ToObject { one_per_line: false } => TEXT_TO_OBJECT.to_owned(),
            Self::Browse => SHOWN_TEXT.to_owned(),
            Self::Show { name } => format!("{SHOWN_TEXT}:{name}"),
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        let (name, arguments) = match operator_id.split_once(':') {
            Some((name, arguments)) => (name, Some(arguments)),
            None => (operator_id, None),
        };

        if let Some(named) = Self::parse_named(name, arguments) {
            return Some(named);
        }

        Self::parse_stepped(name, arguments)
    }

    fn parse_named(name: &str, arguments: Option<&str>) -> Option<Self> {
        match name {
            TEXT_NEW => Some(Self::New),
            TEXT_OPEN => Some(Self::Open),
            TEXT_RELOAD => Some(Self::Reload),
            TEXT_SAVE => Some(Self::Save),
            TEXT_MAKE_INTERNAL => Some(Self::MakeInternal),
            TEXT_RUN_SCRIPT => Some(Self::RunScript),
            TEXT_UPDATE_SHADER => Some(Self::UpdateShader),
            TEXT_INSERT => Some(Self::Insert { text: arguments?.to_owned() }),
            TEXT_LINE_BREAK => Some(Self::LineBreak),
            TEXT_INDENT => Some(Self::Indent),
            TEXT_UNINDENT => Some(Self::Unindent),
            TEXT_INDENT_OR_AUTOCOMPLETE => Some(Self::IndentOrAutocomplete),
            TEXT_COMMENT_TOGGLE => Some(Self::CommentToggle),
            TEXT_DUPLICATE_LINE => Some(Self::DuplicateLine),
            TEXT_MOVE_LINES => Some(Self::MoveLines { upwards: false }),
            TEXT_CUT => Some(Self::Cut),
            TEXT_COPY => Some(Self::Copy),
            TEXT_PASTE => Some(Self::Paste { text: arguments.map(str::to_owned) }),
            TEXT_CURSOR_SET => {
                let (line, column_bytes) = two_numbers(arguments)?;

                Some(Self::CursorSet { line, column_bytes })
            }
            TEXT_SELECTION_SET => {
                let (line, column_bytes) = two_numbers(arguments)?;

                Some(Self::SelectionSet { line, column_bytes })
            }
            TEXT_JUMP => match arguments {
                None => Some(Self::Jump { line: None }),
                Some(line) => line.parse().ok().map(|line| Self::Jump { line: Some(line) }),
            },
            TEXT_SELECT_ALL => Some(Self::SelectAll),
            TEXT_SELECT_LINE => Some(Self::SelectLine),
            TEXT_SELECT_WORD => Some(Self::SelectWord),
            TEXT_LINE_NUMBER => Some(Self::LineNumber { typed: arguments?.to_owned() }),
            TEXT_OVERWRITE_TOGGLE => Some(Self::OverwriteToggle),
            TEXT_START_FIND => Some(Self::StartFind),
            TEXT_FIND => Some(Self::Find),
            TEXT_FIND_SET_SELECTED => Some(Self::FindSetSelected),
            TEXT_REPLACE => Some(Self::Replace { every_match: false }),
            TEXT_REPLACE_ALL => Some(Self::Replace { every_match: true }),
            TEXT_REPLACE_SET_SELECTED => Some(Self::ReplaceSetSelected),
            TEXT_AUTOCOMPLETE => Some(Self::Autocomplete),
            TEXT_TO_OBJECT => Some(Self::ToObject { one_per_line: false }),
            TEXT_TO_OBJECT_PER_LINE => Some(Self::ToObject { one_per_line: true }),
            SHOWN_TEXT => match arguments {
                None => Some(Self::Browse),
                Some(name) => Some(Self::Show { name: name.to_owned() }),
            },
            _ => None,
        }
    }

    fn parse_stepped(name: &str, arguments: Option<&str>) -> Option<Self> {
        if name == TEXT_MOVE_LINES_UP {
            return Some(Self::MoveLines { upwards: true });
        }
        if let Some(suffix) = name.strip_prefix(TEXT_DELETE) {
            return TextDeleteStep::parse(suffix).map(|step| Self::Delete { step });
        }
        if let Some(suffix) = name.strip_prefix(TEXT_MOVE_SELECT) {
            return TextMoveStep::parse(suffix, arguments).map(|step| Self::Move { step, extends_selection: true });
        }

        let suffix = name.strip_prefix(TEXT_MOVE)?;

        TextMoveStep::parse(suffix, arguments).map(|step| Self::Move { step, extends_selection: false })
    }
}
