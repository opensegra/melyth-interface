use melyth_action_values::data_keys::DataKey;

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
    pub is_python: bool,
    pub caret: TextSpot,
    pub anchor: TextSpot,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextEditorSnapshot {
    pub text: Option<ShownText>,
    pub texts: Vec<String>,
    pub runs_scripts: bool,
    pub needs_python: Option<String>,
    pub shows_footer: bool,
    pub shows_sidebar: bool,
    pub reads: Vec<DataKey>,
}
