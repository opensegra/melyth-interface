#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolEntry {
    pub title: String,
    pub icon: String,
    pub arrives: Option<String>,
    pub uses_brushes: bool,
}

impl ToolEntry {
    pub fn is_wired(&self) -> bool {
        self.arrives.is_none()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSlot {
    pub members: Vec<ToolEntry>,
}

impl ToolSlot {
    pub fn head(&self) -> Option<&ToolEntry> {
        self.members.first()
    }

    pub fn is_group(&self) -> bool {
        self.members.len() > 1
    }

    pub fn member_titled(&self, title: &str) -> Option<&ToolEntry> {
        self.members.iter().find(|member| member.title == title && member.is_wired())
    }

    pub fn wired_members(&self) -> impl Iterator<Item = &ToolEntry> {
        self.members.iter().filter(|member| member.is_wired())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolGroup {
    pub slots: Vec<ToolSlot>,
}
