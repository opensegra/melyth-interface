use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

pub const COMPACT_SIDEBAR_POINTS: f32 = 120.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkspaceSection {
    #[default]
    Listed,
    Melyth,
}

impl WorkspaceSection {
    pub fn from_name(name: &str) -> Self {
        if name == "melyth" { WorkspaceSection::Melyth } else { WorkspaceSection::Listed }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SidebarWorkspace {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub summary: String,
    pub arrives: Option<String>,
    pub section: WorkspaceSection,
}

impl SidebarWorkspace {
    pub fn tooltip(&self, compact: bool) -> String {
        match (compact, self.summary.is_empty()) {
            (_, true) => self.title.clone(),
            (true, false) => format!("{}: {}", self.title, self.summary),
            (false, false) => self.summary.clone(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WorkspaceSidebarSnapshot {
    pub workspaces: Store<SidebarWorkspace>,
    pub shown: String,
    pub compact_below_points: f32,
}

impl Default for WorkspaceSidebarSnapshot {
    fn default() -> Self {
        Self { workspaces: Default::default(), shown: String::new(), compact_below_points: COMPACT_SIDEBAR_POINTS }
    }
}

impl StoredBlock for SidebarWorkspace {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}
