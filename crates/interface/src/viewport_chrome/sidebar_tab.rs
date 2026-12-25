#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarTab {
    #[default]
    Item,
    Tool,
    View,
    Animation,
}

impl SidebarTab {
    pub const ALL: [Self; 4] = [Self::Item, Self::Tool, Self::View, Self::Animation];

    pub fn title(self) -> &'static str {
        match self {
            Self::Item => "Item",
            Self::Tool => "Tool",
            Self::View => "View",
            Self::Animation => "Animation",
        }
    }

    pub fn control_id(self) -> String {
        format!("viewport.sidebar.tab.{}", self.title().to_lowercase())
    }
}
