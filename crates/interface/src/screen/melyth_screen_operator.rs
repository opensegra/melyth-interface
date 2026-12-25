use crate::screen::editor_part::EditorPart;
use crate::screen::interface_screen::InterfaceScreen;

pub fn operator_area_of_screen(screen: &InterfaceScreen) -> Option<i64> {
    let editors = || screen.shown_areas().iter().filter(|area| !area.region().family().belongs_to_window());

    if let Some(hovered) = screen.hovered_area()
        && editors().any(|area| area.id == hovered)
    {
        return Some(hovered);
    }

    editors().map(|area| area.id).next()
}

pub fn viewport_area_of_screen(screen: &InterfaceScreen) -> Option<i64> {
    screen.shown_areas().iter().find(|area| area.part() == EditorPart::Viewport).map(|area| area.id)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OperatorRun {
    pub engine_changed: bool,
    pub left_to_app: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorEventOutcome {
    Unrouted,
    Finished,
    FinishedPassingThrough,
    Failed,
    PassedThrough,
}

impl OperatorEventOutcome {
    pub const fn finished_when(taken: bool) -> Self {
        match taken {
            true => Self::Finished,
            false => Self::Unrouted,
        }
    }

    pub const fn taken(self) -> bool {
        !matches!(self, Self::Unrouted)
    }

    pub const fn ran(self) -> bool {
        matches!(self, Self::Finished | Self::FinishedPassingThrough)
    }

    pub const fn consumes_click(self) -> bool {
        matches!(self, Self::Finished | Self::FinishedPassingThrough | Self::Failed)
    }

    pub const fn consumes_drag(self) -> bool {
        matches!(self, Self::Finished | Self::Failed)
    }
}
