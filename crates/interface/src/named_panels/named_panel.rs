use crate::animation_editors::animation_editor_kind::AnimationEditorKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamedPanel {
    ExtensionRepositories,
    NodeToolModes,
    NodeToolOptions,
    NodeToolTypes,
    RenameActive,
    RenameMarker,
    ShelfDisplay,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NamingSpace {
    Strips,
    Nodes { root: Option<u64>, tree: Option<u64> },
    Animation(AnimationEditorKind),
    Scene,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamingPlace {
    pub space: NamingSpace,
    pub area_key: String,
}

impl NamedPanel {
    pub const ALL: [NamedPanel; 7] = [
        Self::ExtensionRepositories,
        Self::NodeToolModes,
        Self::NodeToolOptions,
        Self::NodeToolTypes,
        Self::RenameActive,
        Self::RenameMarker,
        Self::ShelfDisplay,
    ];

    pub const fn panel_id(self) -> &'static str {
        match self {
            Self::ExtensionRepositories => "USERPREF_PT_extensions_repos",
            Self::NodeToolModes => "NODE_PT_geometry_node_tool_mode",
            Self::NodeToolOptions => "NODE_PT_geometry_node_tool_options",
            Self::NodeToolTypes => "NODE_PT_geometry_node_tool_object_types",
            Self::RenameActive => "TOPBAR_PT_name",
            Self::RenameMarker => "TOPBAR_PT_name_marker",
            Self::ShelfDisplay => "ASSETSHELF_PT_display",
        }
    }

    pub const fn width_units(self) -> f32 {
        match self {
            Self::ExtensionRepositories => 16.0,
            Self::NodeToolModes | Self::NodeToolTypes => 8.0,
            Self::NodeToolOptions => 12.0,
            Self::RenameActive | Self::RenameMarker => 14.0,
            Self::ShelfDisplay => 10.0,
        }
    }

    pub const fn asks_for_one_name(self) -> bool {
        matches!(self, Self::RenameActive | Self::RenameMarker)
    }

    pub const fn edits_a_node_tool(self) -> bool {
        matches!(self, Self::NodeToolModes | Self::NodeToolOptions | Self::NodeToolTypes)
    }

    pub fn of_panel(panel_id: &str) -> Option<NamedPanel> {
        Self::ALL.into_iter().find(|panel| panel.panel_id() == panel_id)
    }
}
