#[derive(Debug, thiserror::Error)]
pub enum PopupError {
    #[error("the popup description has nothing to show")]
    NothingToShow,
    #[error("the popup area is not a finite, positive rectangle")]
    InvalidArea,
    #[error("tooltips are turned off, held until the pointer moves, or held while a drag runs")]
    TooltipSuppressed,
}

impl PopupError {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::NothingToShow => "nothing_to_show",
            Self::InvalidArea => "invalid_area",
            Self::TooltipSuppressed => "tooltip_suppressed",
        }
    }
}
