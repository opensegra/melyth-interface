#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SidebarTab {
    #[default]
    Item,
    Tool,
    View,
    Animation,
    GltfVariants,
}

impl SidebarTab {
    pub const ALL: [Self; 5] = [Self::Item, Self::Tool, Self::View, Self::Animation, Self::GltfVariants];

    pub fn shown_tabs(shows_gltf_variants: bool) -> Vec<Self> {
        Self::ALL.into_iter().filter(|tab| *tab != Self::GltfVariants || shows_gltf_variants).collect()
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Item => "Item",
            Self::Tool => "Tool",
            Self::View => "View",
            Self::Animation => "Animation",
            Self::GltfVariants => "glTF Variants",
        }
    }

    pub fn control_id(self) -> String {
        format!("viewport.sidebar.tab.{}", self.title().to_lowercase())
    }
}
