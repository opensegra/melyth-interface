use melyth_foundation::interface_theme::theme_error::ThemeError;

#[derive(Debug, thiserror::Error)]
pub enum AppWindowError {
    #[error("Melyth has no app window called \"{0}\". Open one of the windows the app lists.")]
    UnknownWindow(String),
    #[error(transparent)]
    Theme(#[from] ThemeError),
}

impl AppWindowError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::UnknownWindow(_) => "unknown_window",
            Self::Theme(_) => "preset",
        }
    }
}
