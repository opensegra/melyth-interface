use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
use std::collections::HashSet;

pub const DEFAULT_RAIL_WIDTH_POINTS: f32 = 29.0;

pub const DEFAULT_CONTEXT_HEIGHT_POINTS: f32 = 36.0;

#[derive(Clone, Debug, PartialEq)]
pub struct PropertiesSubject {
    pub tab: String,
    pub hidden: HashSet<PropertiesTab>,
    pub dimmed: HashSet<String>,
    pub pinned: Option<u64>,
    pub rail_width_points: f32,
    pub context_height_points: f32,
    pub rail_on_right: bool,
}

impl PropertiesSubject {
    pub fn showing(tab: &str) -> Self {
        Self {
            tab: tab.to_owned(),
            hidden: HashSet::new(),
            dimmed: HashSet::new(),
            pinned: None,
            rail_width_points: DEFAULT_RAIL_WIDTH_POINTS,
            context_height_points: DEFAULT_CONTEXT_HEIGHT_POINTS,
            rail_on_right: false,
        }
    }

    pub fn tab(&self) -> &str {
        &self.tab
    }
}

pub fn properties_tab_of(id: &str) -> Option<PropertiesTab> {
    PropertiesTab::ALL_CASES
        .iter()
        .copied()
        .find(|tab| tab.id() == id || (id == "view_layer" && *tab == PropertiesTab::ViewLayer))
}
