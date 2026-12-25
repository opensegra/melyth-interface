use crate::animation_editors::animation_editor_kind::AnimationEditorKind;

const TAB_CONTROL_PREFIX: &str = "animation_editors_sidebar_tab:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AnimationSidebarTab {
    FCurve,
    Drivers,
    EditedAction,
    Strip,
    Modifiers,
    Action,
    ShapeKey,
    View,
}

impl AnimationSidebarTab {
    pub const ALL: [AnimationSidebarTab; 8] = [
        Self::FCurve,
        Self::Drivers,
        Self::EditedAction,
        Self::Strip,
        Self::Modifiers,
        Self::Action,
        Self::ShapeKey,
        Self::View,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::FCurve => "F-Curve",
            Self::Drivers => "Drivers",
            Self::EditedAction => "Edited Action",
            Self::Strip => "Strip",
            Self::Modifiers => "Modifiers",
            Self::Action => "Action",
            Self::ShapeKey => "Shape Key",
            Self::View => "View",
        }
    }

    pub fn of_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tab| tab.title() == title)
    }

    pub fn control_id(self) -> String {
        format!("{TAB_CONTROL_PREFIX}{}", self.title())
    }

    pub fn parse(control_id: &str) -> Option<Self> {
        control_id.strip_prefix(TAB_CONTROL_PREFIX).and_then(Self::of_title)
    }

    pub fn opening_tab_of(editor: AnimationEditorKind) -> Self {
        match editor {
            AnimationEditorKind::Graph => Self::FCurve,
            AnimationEditorKind::Drivers => Self::Drivers,
            AnimationEditorKind::NonlinearAnimation => Self::Strip,
            AnimationEditorKind::DopeSheet => Self::Action,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::AnimationSidebarTab;
    use crate::animation_editors::animation_editor_kind::AnimationEditorKind;

    #[test]
    fn a_tab_control_id_reads_back_as_its_tab() {
        for tab in AnimationSidebarTab::ALL {
            assert_eq!(AnimationSidebarTab::parse(&tab.control_id()), Some(tab));
            assert_eq!(AnimationSidebarTab::of_title(tab.title()), Some(tab));
        }
    }

    #[test]
    fn every_editor_opens_on_its_own_tab() {
        for (editor, tab) in [
            (AnimationEditorKind::Graph, AnimationSidebarTab::FCurve),
            (AnimationEditorKind::Drivers, AnimationSidebarTab::Drivers),
            (AnimationEditorKind::NonlinearAnimation, AnimationSidebarTab::Strip),
            (AnimationEditorKind::DopeSheet, AnimationSidebarTab::Action),
        ] {
            assert_eq!(AnimationSidebarTab::opening_tab_of(editor), tab);
        }
    }
}
