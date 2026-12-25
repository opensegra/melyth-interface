use melyth_action_values::sequencer::strip::kind::StripKind;

use crate::panels::properties_content::PropertiesContent;
use crate::region::preference_row_reading::VIEW_PREFERENCES_ROOT;
use crate::region::strip_tab_reading::ACTIVE_STRIP;

const ACTIVE_STRIP_PROXY: &str = "scene.sequence_editor.active_strip.proxy";
const SEQUENCER_OWNER_ROOTS: [(&str, &str); 7] = [
    ("SequenceEditor", "scene.sequence_editor"),
    ("SpaceSequenceEditor", "scene.sequence_editor.view"),
    ("SequencerPreviewOverlay", "scene.sequence_editor.view.preview_overlay"),
    ("SequencerCacheOverlay", "scene.sequence_editor.view.cache_overlay"),
    ("DisplaySafeAreas", "scene.safe_areas"),
    ("RenderSettings", "scene.render"),
    ("PreferencesView", VIEW_PREFERENCES_ROOT),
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
    }

    #[test]
    fn the_cache_switches_and_the_scene_strip_display_have_their_settings() {
        let mut content = PropertiesContent::default();

        add_sequencer_panel_content(None, &mut content);

        assert_eq!(
            content.root_of("sidebar", "SequencerCacheOverlay"),
            Some("scene.sequence_editor.view.cache_overlay")
        );
        assert_eq!(content.root_of("sidebar", "RenderSettings"), Some("scene.render"));
        assert_eq!(content.root_of("sidebar", "PreferencesView"), Some(VIEW_PREFERENCES_ROOT));
    }
}
