use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::named_panels::named_panel::{NamingPlace, NamingSpace};
use crate::screen::melyth_screen_refresh::editor_area_key;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::view_state::screen_entry::ScreenEntry;

fn naming_space_of(entry: &ScreenEntry, workspace: &str, area: i64) -> NamingSpace {
    let Some(shown) = entry.screen.every_shown_area().find(|shown| shown.id == area) else {
        return NamingSpace::Scene;
    };

    match &shown.editor {
        ScreenEditor::Media { editor: MediaEditorKind::Sequencer } => NamingSpace::Strips,
        ScreenEditor::Nodes { .. } => {
            let place = entry.hosts.node_places.get(&(workspace.to_owned(), area));

            NamingSpace::Nodes {
                root: place.and_then(|place| place.root_tree()),
                tree: place.and_then(|place| place.tree()),
            }
        }
        ScreenEditor::Animation { kind } => NamingSpace::Animation(*kind),
        _ => NamingSpace::Scene,
    }
}

pub fn naming_place_of(entry: &ScreenEntry, workspace: &str, area: Option<i64>) -> NamingPlace {
    let area = area.unwrap_or_default();

    NamingPlace { space: naming_space_of(entry, workspace, area), area_key: editor_area_key(workspace, area) }
}
