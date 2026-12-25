use crate::animation_editors::animation_editor_kind::AnimationEditorKind;

const TAB_CONTROL_PREFIX: &str = "animation_editors_sidebar_tab:";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AnimationSidebarTab {
    FCurve,
    Drivers,
    EditedAction,
    Strip,
    Modifiers,
    View,
}

impl AnimationSidebarTab {
    pub const ALL: [AnimationSidebarTab; 6] =
        [Self::FCurve, Self::Drivers, Self::EditedAction, Self::Strip, Self::Modifiers, Self::View];

    pub fn title(self) -> &'static str {
        match self {
            Self::FCurve => "F-Curve",
            Self::Drivers => "Drivers",
            Self::EditedAction => "Edited Action",
            Self::Strip => "Strip",
            Self::Modifiers => "Modifiers",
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

    pub fn opening_tab_of(editor: AnimationEditorKind) -> Option<Self> {
        match editor {
            AnimationEditorKind::Graph => Some(Self::FCurve),
            AnimationEditorKind::Drivers => Some(Self::Drivers),
            AnimationEditorKind::NonlinearAnimation => Some(Self::Strip),
            AnimationEditorKind::DopeSheet => None,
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
    fn every_editor_but_the_dope_sheet_opens_on_a_tab() {
        assert_eq!(AnimationSidebarTab::opening_tab_of(AnimationEditorKind::Graph), Some(AnimationSidebarTab::FCurve));
        assert_eq!(
            AnimationSidebarTab::opening_tab_of(AnimationEditorKind::Drivers),
            Some(AnimationSidebarTab::Drivers)
        );
        assert_eq!(
            AnimationSidebarTab::opening_tab_of(AnimationEditorKind::NonlinearAnimation),
            Some(AnimationSidebarTab::Strip)
        );
        assert_eq!(AnimationSidebarTab::opening_tab_of(AnimationEditorKind::DopeSheet), None);
    }
}
