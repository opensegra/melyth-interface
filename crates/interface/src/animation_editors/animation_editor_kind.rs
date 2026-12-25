use melyth_foundation::interface_theme::space_colours::SpaceKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimationEditorKind {
    DopeSheet,
    Graph,
    Drivers,
    NonlinearAnimation,
}

impl AnimationEditorKind {
    pub const ALL: [AnimationEditorKind; 4] = [Self::DopeSheet, Self::Graph, Self::Drivers, Self::NonlinearAnimation];

    pub fn space(self) -> SpaceKind {
        match self {
            Self::DopeSheet => SpaceKind::DopeSheet,
            Self::Graph | Self::Drivers => SpaceKind::Graph,
            Self::NonlinearAnimation => SpaceKind::Nla,
        }
    }

    pub fn uses_values(self) -> bool {
        matches!(self, Self::Graph | Self::Drivers)
    }

    pub fn scrubs_frames(self) -> bool {
        self != Self::Drivers
    }

    pub fn moves_key_values(self) -> bool {
        self == Self::Graph
    }

    pub fn has_proportional_editing(self) -> bool {
        self != Self::NonlinearAnimation
    }

    pub fn editor_menus(self) -> &'static str {
        match self {
            Self::Graph | Self::Drivers => "GRAPH_MT_editor_menus",
            Self::NonlinearAnimation => "NLA_MT_editor_menus",
            Self::DopeSheet => "DOPESHEET_MT_editor_menus",
        }
    }

    pub fn context_menu(self) -> &'static str {
        match self {
            Self::Graph | Self::Drivers => "menu.GRAPH_MT_context_menu",
            Self::NonlinearAnimation => "menu.NLA_MT_context_menu",
            Self::DopeSheet => "menu.DOPESHEET_MT_context_menu",
        }
    }

    pub fn channel_context_menu(self) -> &'static str {
        match self {
            Self::NonlinearAnimation => "menu.NLA_MT_channel_context_menu",
            Self::DopeSheet | Self::Graph | Self::Drivers => "menu.DOPESHEET_MT_channel_context_menu",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_editor_names_the_reference_s_own_theme_space() {
        assert_eq!(AnimationEditorKind::DopeSheet.space(), SpaceKind::DopeSheet);
        assert_eq!(AnimationEditorKind::Graph.space(), SpaceKind::Graph);
        assert_eq!(
            AnimationEditorKind::Drivers.space(),
            SpaceKind::Graph,
            "the drivers editor is the reference's SPACE_GRAPH in drivers mode, so it reads space_graph"
        );
        assert_eq!(AnimationEditorKind::NonlinearAnimation.space(), SpaceKind::Nla);
    }
}
