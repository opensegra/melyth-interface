#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AreaPickPurpose {
    Join,
    Swap,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AreaPick {
    pub source: i64,
    pub purpose: AreaPickPurpose,
}
