use melyth_interface::screen::window_frames::WindowChrome;
use melyth_screen_values::editor_area_state::workspace_layout_store::WorkspaceLayoutStore;

pub fn chrome_of(store: &WorkspaceLayoutStore, workspace_id: &str, single_area: bool) -> WindowChrome {
    let columns = !single_area && store.shows_side_columns(workspace_id);
    let focused = store.focused_workspaces.contains(workspace_id);

    WindowChrome {
        shows_top_bar: !single_area,
        shows_sidebar: false,
        shows_inspector: columns && store.uses_inspector(workspace_id) && !focused,
        shows_status_bar: store.shows_status_bar(workspace_id) && !focused,
        inspector_tab: store.properties_tab_of(workspace_id).id().to_owned(),
        inspector_second_outliner_display: store
            .second_outliner_of(workspace_id)
            .map(|display| display.id().to_owned()),
        ..WindowChrome::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_workspace_shows_every_bar_and_the_inspector() {
        let chrome = chrome_of(&WorkspaceLayoutStore::default(), "layout", false);

        assert!(chrome.shows_top_bar);
        assert!(!chrome.shows_sidebar);
        assert!(chrome.shows_inspector);
        assert!(chrome.shows_status_bar);
    }

    #[test]
    fn a_single_area_window_shows_no_bars() {
        let chrome = chrome_of(&WorkspaceLayoutStore::default(), "layout", true);

        assert!(!chrome.shows_top_bar);
        assert!(!chrome.shows_sidebar);
        assert!(!chrome.shows_inspector);
    }
}
