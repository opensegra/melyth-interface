use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use crate::animation_editors::sidebar_cards::{
    ANIM_DATA_PANEL, CURVE_MODIFIERS_PANEL, DRIVEN_PROPERTY_PANEL, DRIVERS_PANEL, SHAPE_KEY_PANEL,
    STRIP_MODIFIERS_PANEL, STRIP_TAB_PANELS,
};
use crate::animation_editors::sidebar_tables::{ACTION_PANEL, ACTION_PROPERTIES_PANEL, SLOT_PANEL, VIEW_PANEL};
use crate::panels::panel_row::PanelLayout;

pub const CURVE_PANEL: &str = "GRAPH_PT_properties";
pub const KEY_PANEL: &str = "GRAPH_PT_key_properties";

const SMALLEST_SHOWN_TAB_COUNT: usize = 2;

pub fn tab_of_panel(panel_id: &str) -> Option<AnimationSidebarTab> {
    match panel_id {
        CURVE_PANEL | KEY_PANEL => Some(AnimationSidebarTab::FCurve),
        DRIVEN_PROPERTY_PANEL | DRIVERS_PANEL => Some(AnimationSidebarTab::Drivers),
        ANIM_DATA_PANEL => Some(AnimationSidebarTab::EditedAction),
        CURVE_MODIFIERS_PANEL | STRIP_MODIFIERS_PANEL => Some(AnimationSidebarTab::Modifiers),
        ACTION_PANEL | SLOT_PANEL | ACTION_PROPERTIES_PANEL => Some(AnimationSidebarTab::Action),
        SHAPE_KEY_PANEL => Some(AnimationSidebarTab::ShapeKey),
        VIEW_PANEL => Some(AnimationSidebarTab::View),
        strip_panel if STRIP_TAB_PANELS.contains(&strip_panel) => Some(AnimationSidebarTab::Strip),
        _ => None,
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ShownSidebarTabs {
    pub tabs: Vec<AnimationSidebarTab>,
    pub active: Option<AnimationSidebarTab>,
}

impl ShownSidebarTabs {
    pub fn draws_tab_strip(&self) -> bool {
        self.tabs.len() >= SMALLEST_SHOWN_TAB_COUNT
    }
}

pub fn shown_tabs_of(
    editor: AnimationEditorKind,
    panels: &[PanelLayout],
    wanted: Option<AnimationSidebarTab>,
) -> ShownSidebarTabs {
    let opening = AnimationSidebarTab::opening_tab_of(editor);
    let tabs: Vec<AnimationSidebarTab> = AnimationSidebarTab::ALL
        .into_iter()
        .filter(|tab| panels.iter().any(|panel| tab_of_panel(&panel.id) == Some(*tab)))
        .collect();
    let active =
        [wanted, Some(opening)].into_iter().flatten().find(|tab| tabs.contains(tab)).or_else(|| tabs.first().copied());

    ShownSidebarTabs { tabs, active }
}

pub fn keeps_panel(shown: &ShownSidebarTabs, panel_id: &str) -> bool {
    let Some(active) = shown.active else { return true };

    tab_of_panel(panel_id).is_none_or(|tab| tab == active)
}

#[cfg(test)]
mod tests {
    use super::{CURVE_PANEL, KEY_PANEL, keeps_panel, shown_tabs_of};
    use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
    use crate::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
    use crate::animation_editors::sidebar_cards::{CURVE_MODIFIERS_PANEL, DRIVERS_PANEL, SHAPE_KEY_PANEL};
    use crate::animation_editors::sidebar_tables::{ACTION_PANEL, SLOT_PANEL, VIEW_PANEL};
    use crate::panels::panel_row::PanelLayout;

    fn panel_of(id: &str) -> PanelLayout {
        PanelLayout {
            id: id.to_owned(),
            title: id.to_owned(),
            closed: false,
            hides_header: false,
            header: Vec::new(),
            body: Vec::new(),
            children: Vec::new(),
        }
    }

    fn graph_panels() -> Vec<PanelLayout> {
        [CURVE_PANEL, KEY_PANEL, CURVE_MODIFIERS_PANEL, VIEW_PANEL].into_iter().map(panel_of).collect()
    }

    #[test]
    fn the_graph_editor_opens_on_the_f_curve_tab_and_keeps_only_its_panels() {
        let shown = shown_tabs_of(AnimationEditorKind::Graph, &graph_panels(), None);

        assert_eq!(
            shown.tabs,
            vec![AnimationSidebarTab::FCurve, AnimationSidebarTab::Modifiers, AnimationSidebarTab::View]
        );
        assert_eq!(shown.active, Some(AnimationSidebarTab::FCurve));
        assert!(shown.draws_tab_strip());
        assert!(keeps_panel(&shown, CURVE_PANEL) && keeps_panel(&shown, KEY_PANEL));
        assert!(!keeps_panel(&shown, VIEW_PANEL) && !keeps_panel(&shown, CURVE_MODIFIERS_PANEL));
    }

    #[test]
    fn a_chosen_tab_holds_while_it_is_shown_and_falls_back_when_it_is_not() {
        let view = shown_tabs_of(AnimationEditorKind::Graph, &graph_panels(), Some(AnimationSidebarTab::View));

        assert_eq!(view.active, Some(AnimationSidebarTab::View));
        assert!(keeps_panel(&view, VIEW_PANEL) && !keeps_panel(&view, CURVE_PANEL));

        let drivers = shown_tabs_of(AnimationEditorKind::Graph, &graph_panels(), Some(AnimationSidebarTab::Drivers));

        assert_eq!(drivers.active, Some(AnimationSidebarTab::FCurve), "the Graph Editor draws no Drivers panel");
    }

    #[test]
    fn the_drivers_editor_opens_on_its_drivers_tab() {
        let mut panels = graph_panels();

        panels.push(panel_of(DRIVERS_PANEL));

        let shown = shown_tabs_of(AnimationEditorKind::Drivers, &panels, None);

        assert_eq!(shown.tabs[1], AnimationSidebarTab::Drivers);
        assert_eq!(shown.active, Some(AnimationSidebarTab::Drivers));
    }

    #[test]
    fn the_dope_sheet_has_tabs_only_beside_a_shape_key() {
        let mut panels: Vec<PanelLayout> = [ACTION_PANEL, SLOT_PANEL].into_iter().map(panel_of).collect();
        let alone = shown_tabs_of(AnimationEditorKind::DopeSheet, &panels, None);

        assert!(!alone.draws_tab_strip() && keeps_panel(&alone, SLOT_PANEL));

        panels.push(panel_of(SHAPE_KEY_PANEL));

        let both = shown_tabs_of(AnimationEditorKind::DopeSheet, &panels, None);

        assert_eq!(both.tabs, vec![AnimationSidebarTab::Action, AnimationSidebarTab::ShapeKey]);
        assert!(keeps_panel(&both, ACTION_PANEL) && !keeps_panel(&both, SHAPE_KEY_PANEL));

        let without_action = shown_tabs_of(AnimationEditorKind::DopeSheet, &panels[2..], None);

        assert_eq!(without_action.active, Some(AnimationSidebarTab::ShapeKey));
    }
}
