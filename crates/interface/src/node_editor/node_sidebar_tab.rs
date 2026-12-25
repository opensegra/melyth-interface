#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarTab {
    #[default]
    Node,
    Tool,
    View,
    Group,
    Options,
}

impl SidebarTab {
    pub const ALL: [SidebarTab; 5] = [Self::Node, Self::Tool, Self::View, Self::Group, Self::Options];

    pub fn title(self) -> &'static str {
        match self {
            Self::Node => "Node",
            Self::Tool => "Tool",
            Self::View => "View",
            Self::Group => "Group",
            Self::Options => "Options",
        }
    }

    pub fn of_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.title() == title)
    }
}
