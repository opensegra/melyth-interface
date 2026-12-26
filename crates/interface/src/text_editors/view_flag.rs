#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewFlag {
    LineNumbers,
    SyntaxHighlight,
    WordWrap,
    LineHighlight,
    LiveEdit,
}

impl ViewFlag {
    pub const fn control_id(self) -> &'static str {
        match self {
            ViewFlag::LineNumbers => "text.show_line_numbers",
            ViewFlag::SyntaxHighlight => "text.show_syntax_highlight",
            ViewFlag::WordWrap => "text.show_word_wrap",
            ViewFlag::LineHighlight => "text.show_line_highlight",
            ViewFlag::LiveEdit => "text.use_live_edit",
        }
    }
}
