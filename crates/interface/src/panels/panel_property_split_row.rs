#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PanelPropertySplit {
    pub panel_id: &'static str,
    pub splits: bool,
}
