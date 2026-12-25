use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_actions::keymap_requests::pointer_hints::PointerHintContext;
use melyth_interface::app_windows::status_bar_toggles::{
    DURATION_KEY, MEMORY_KEY, STATISTICS_KEY, VERSION_KEY, shown_status_bar_toggles,
};
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::screen_place::ScreenPlace;
use melyth_interface::view_state::window_facts::WindowFacts;
use melyth_interface::window_bars::status_bar_snapshot::StatusHint;
use melyth_interface::window_bars::workspace_sidebar_snapshot::{SidebarWorkspace, WorkspaceSection};
use melyth_screen_values::input::status_bar_hints::PointerHintSource;

use melyth_screen_values::screen_layout::viewport_mode::{EditedData, ViewportMode};
use melyth_screen_values::window_status_bar_shown::shown_status_bar_pointer_hints;
use melyth_screen_values::workspace::Workspace;
use melyth_screen_values::workspace::pointer_keymaps::PointerKeymaps;
use objc2_foundation::{NSString, NSUserDefaults};

use melyth_interface::app_windows::status_bar_toggles::EXTENSIONS_UPDATES_KEY;

pub fn shown_by_preference(key: &str, shows_by_default: bool) -> bool {
    let defaults = NSUserDefaults::standardUserDefaults();
    let named = NSString::from_str(key);

    match defaults.objectForKey(&named) {
        Some(_) => defaults.boolForKey(&named),
        None => shows_by_default,
    }
}

fn toggle_shown(key: &str) -> bool {
    shown_status_bar_toggles()
        .into_iter()
        .find(|toggle| toggle.key == key)
        .is_some_and(|toggle| shown_by_preference(&toggle.key, toggle.shows_by_default))
}

pub fn pointer_hints_of(
    family: Option<AreaFamily>,
    mode: ViewportMode,
    tool: Option<&str>,
    held: ModifierFlags,
) -> (Vec<StatusHint>, Option<String>) {
    let Some(editor) = family.and_then(AreaFamily::editor_family) else {
        return (Vec::new(), None);
    };

    let in_viewport = family == Some(AreaFamily::Viewport);
    let keymaps = PointerKeymaps::keymaps(&editor, None, mode, tool, EditedData::default());
    let source = PointerHintSource {
        family: editor,
        context: keymaps.map(|keymaps| PointerHintContext::new(keymaps, held, in_viewport)),
    };
    let hints = source.hints(None);
    let drawn = shown_status_bar_pointer_hints(&hints, None, in_viewport, false);
    let shown = hints
        .iter()
        .zip(drawn.hint_texts.iter())
        .map(|(hint, inputs)| StatusHint::from_pair(inputs, &hint.label))
        .collect();

    (shown, drawn.warning)
}

pub fn facts_of(
    workspaces: &[Workspace],
    (family, place): (Option<AreaFamily>, ScreenPlace),
    mode: ViewportMode,
    tool: Option<&str>,
    held: ModifierFlags,
) -> WindowFacts {
    let (hints, warning) = match place.status_hints() {
        Some(hints) => (hints, None),
        None => pointer_hints_of(family, mode, tool, held),
    };

    WindowFacts {
        workspaces: workspaces
            .iter()
            .map(|workspace| SidebarWorkspace {
                id: workspace.id.clone(),
                title: workspace.title.clone(),
                icon: workspace.icon.clone(),
                summary: workspace.summary.clone(),
                arrives: workspace.arrives.clone(),
                section: WorkspaceSection::Listed,
            })
            .collect(),
        hints,
        warning,
        ai_clients: None,
        shows_statistics: toggle_shown(STATISTICS_KEY),
        shows_duration: toggle_shown(DURATION_KEY),
        shows_memory: toggle_shown(MEMORY_KEY),
        shows_version: toggle_shown(VERSION_KEY),
        hides_extensions_updates: !toggle_shown(EXTENSIONS_UPDATES_KEY),
        ..WindowFacts::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface::layout::region_frame::RegionType;

    #[test]
    fn the_status_bar_shows_the_rows_the_reference_shows_until_the_person_says_otherwise() {
        let facts = facts_of(
            Workspace::blender(),
            (None, ScreenPlace::Nowhere),
            ViewportMode::Object,
            None,
            ModifierFlags::NONE,
        );

        assert!(!facts.shows_statistics);
        assert!(!facts.shows_memory);
        assert!(facts.shows_version);
        assert!(!facts.shows_duration, "the duration is off until the person asks for it");
    }

    #[test]
    fn the_viewport_under_the_pointer_names_the_pointer_hints_the_status_bar_draws() {
        let (hints, _) = pointer_hints_of(Some(AreaFamily::Viewport), ViewportMode::Object, None, ModifierFlags::NONE);

        assert!(!hints.is_empty(), "the 3D view offers no pointer hint");
        assert!(hints.iter().all(|hint| !hint.label.is_empty()), "{hints:?}");
        assert!(hints.iter().all(|hint| !hint.inputs.is_empty()), "{hints:?}");
    }

    #[test]
    fn a_window_bar_under_the_pointer_offers_no_pointer_hint() {
        let (hints, warning) =
            pointer_hints_of(Some(AreaFamily::StatusBar), ViewportMode::Object, None, ModifierFlags::NONE);

        assert!(hints.is_empty());
        assert_eq!(warning, None);
    }

    #[test]
    fn every_listed_workspace_reaches_the_sidebar() {
        let facts = facts_of(
            Workspace::blender(),
            (None, ScreenPlace::Nowhere),
            ViewportMode::Object,
            None,
            ModifierFlags::NONE,
        );

        assert_eq!(facts.workspaces.len(), Workspace::blender().len());
        assert!(facts.workspaces.iter().any(|workspace| workspace.id == "layout"));
    }

    #[test]
    fn a_viewport_header_under_the_pointer_shows_pan_and_options_instead_of_the_viewport_keys() {
        let place = ScreenPlace::Region { area: 1, region: RegionType::Header };
        let facts = facts_of(
            Workspace::blender(),
            (Some(AreaFamily::Viewport), place),
            ViewportMode::Object,
            None,
            ModifierFlags::NONE,
        );
        let labels: Vec<&str> = facts.hints.iter().map(|hint| hint.label.as_str()).collect();

        assert_eq!(labels, ["Pan", "Options"], "interface_template_status.cc:218-232");
    }
}
