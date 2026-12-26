use melyth_action_values::sequencer::strip::kind::StripKind;

use crate::panels::properties_content::PropertiesContent;
use crate::region::strip_tab_reading::ACTIVE_STRIP;

const ACTIVE_STRIP_PROXY: &str = "scene.sequence_editor.active_strip.proxy";
const SEQUENCER_OWNER_ROOTS: [(&str, &str); 5] = [
    ("RenderSettings", "scene.render"),
    ("SequenceEditor", "scene.sequence_editor"),
    ("SpaceSequenceEditor", "scene.sequence_editor.view"),
    ("SequencerPreviewOverlay", "scene.sequence_editor.view.preview_overlay"),
    ("DisplaySafeAreas", "scene.safe_areas"),
];
const PROXY_OWNER_ROOTS: [(&str, &str); 2] = [("MovieStrip", ACTIVE_STRIP), ("StripProxy", ACTIVE_STRIP_PROXY)];

pub fn add_sequencer_panel_content(active_strip: Option<StripKind>, content: &mut PropertiesContent) {
    let owned = |(owner, root): (&str, &str)| (owner.to_owned(), root.to_owned());

    content.owner_roots.extend(SEQUENCER_OWNER_ROOTS.map(owned));

    if matches!(active_strip, Some(StripKind::Movie | StripKind::Image)) {
        content.owner_roots.extend(PROXY_OWNER_ROOTS.map(owned));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_picture_strip_has_proxy_settings() {
        let mut movie = PropertiesContent::default();
        let mut sound = PropertiesContent::default();

        add_sequencer_panel_content(Some(StripKind::Movie), &mut movie);
        add_sequencer_panel_content(Some(StripKind::Sound), &mut sound);

        assert_eq!(movie.root_of("sidebar", "StripProxy"), Some(ACTIVE_STRIP_PROXY));
        assert_eq!(sound.root_of("sidebar", "StripProxy"), None);
        assert_eq!(sound.root_of("sidebar", "SequenceEditor"), Some("scene.sequence_editor"));
        assert_eq!(sound.root_of("sidebar", "RenderSettings"), Some("scene.render"));
    }
}
