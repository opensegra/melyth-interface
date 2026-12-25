pub const DEFAULT_CONSOLE_PROMPT: &str = ">>> ";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ConsoleLineKind {
    #[default]
    Output,
    Input,
    Info,
    Error,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ConsoleLine {
    pub kind: ConsoleLineKind,
    pub text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConsoleSnapshot {
    pub scrollback: Vec<ConsoleLine>,
    pub prompt: String,
    pub executes: bool,
    pub arrives: String,
    pub needs_python: Option<String>,
}

impl Default for ConsoleSnapshot {
    fn default() -> Self {
        Self {
            scrollback: Vec::new(),
            prompt: DEFAULT_CONSOLE_PROMPT.to_owned(),
            executes: false,
            arrives: String::new(),
            needs_python: None,
        }
    }
}
