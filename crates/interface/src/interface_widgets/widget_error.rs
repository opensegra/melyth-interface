use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WidgetError {
    NotANumber { text: String },
    NotEditableAsText,
}

impl WidgetError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NotANumber { .. } => "not_a_number",
            Self::NotEditableAsText => "not_editable_as_text",
        }
    }
}

impl fmt::Display for WidgetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotANumber { text } => write!(formatter, "\"{text}\" is not a number. Type a number such as 1.5"),
            Self::NotEditableAsText => write!(formatter, "this control cannot be edited as text"),
        }
    }
}

impl std::error::Error for WidgetError {}
