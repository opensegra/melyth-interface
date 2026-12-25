#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelReordering {
    ByGrip,
    #[default]
    Fixed,
}

impl PanelReordering {
    pub fn shows_grip(self) -> bool {
        self == Self::ByGrip
    }
}
