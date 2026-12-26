use melyth_action_values::data_keys::DataKey;
use melyth_action_values::text_buffer::syntax_language::SyntaxLanguage;

use crate::text_editors::char_advances::DEFAULT_TAB_WIDTH;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextSpot {
    pub line: usize,
    pub column_bytes: usize,
}

impl TextSpot {
    pub const fn new(line: usize, column_bytes: usize) -> Self {
        Self { line, column_bytes }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownText {
    pub name: String,
    pub body: String,
    pub revision: u64,
    pub file_path: Option<String>,
    pub language: Option<SyntaxLanguage>,
    pub caret: TextSpot,
    pub anchor: TextSpot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextEditorSnapshot {
    pub text: Option<ShownText>,
    pub texts: Vec<String>,
    pub runs_scripts: bool,
    pub needs_python: Option<String>,
    pub shows_footer: bool,
    pub shows_sidebar: bool,
    pub tab_width: usize,
    pub reads: Vec<DataKey>,
}

impl Default for TextEditorSnapshot {
    fn default() -> Self {
        Self {
            text: None,
            texts: Vec::new(),
            runs_scripts: false,
            needs_python: None,
            shows_footer: false,
            shows_sidebar: false,
            tab_width: DEFAULT_TAB_WIDTH,
            reads: Vec::new(),
        }
    }
}
