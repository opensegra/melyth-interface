use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

#[derive(Clone, Debug, PartialEq)]
pub struct ContextCrumb {
    pub title: String,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NavigationTab {
    pub tab: PropertiesTab,
    pub id: String,
    pub title: String,
    pub icon: String,
    pub dimmed: bool,
    pub crumbs: Vec<ContextCrumb>,
}

impl StoredBlock for NavigationTab {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PropertiesNavigation {
    pub groups: Vec<Store<NavigationTab>>,
    pub rail_width_points: f32,
    pub context_height_points: f32,
    pub rail_on_right: bool,
}

impl PropertiesNavigation {
    pub fn tabs(&self) -> impl Iterator<Item = &NavigationTab> {
        self.groups.iter().flatten()
    }

    pub fn find_tab(&self, id: &str) -> Option<&NavigationTab> {
        self.groups.iter().find_map(|group| group.by_name(id))
    }

    pub fn tab_of(&self, tab: PropertiesTab) -> Option<&NavigationTab> {
        self.tabs().find(|held| held.tab == tab)
    }

    pub fn find_neighbour_of(&self, tab: PropertiesTab, step: i32) -> Option<&NavigationTab> {
        let order: Vec<&NavigationTab> = self.tabs().collect();
        let count = i32::try_from(order.len()).ok().filter(|count| *count > 0)?;
        let index = order.iter().position(|held| held.tab == tab).and_then(|index| i32::try_from(index).ok())?;

        let next = (index + step).rem_euclid(count);

        usize::try_from(next).ok().and_then(|next| order.get(next).copied())
    }
}

pub const SWIFTUI_HOST_DRAWN_TABS: [&str; 6] = ["render", "output", "scene", "viewLayer", "view_layer", "world"];
