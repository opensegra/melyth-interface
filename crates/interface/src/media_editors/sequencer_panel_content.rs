use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::properties_content::PropertiesContent;

const ACTIVE_STRIP: &str = "scene.sequence_editor.active_strip";
const ACTIVE_STRIP_PROXY: &str = "scene.sequence_editor.active_strip.proxy";
const SEQUENCER_OWNER_ROOTS: [(&str, &str); 4] = [
    ("SequenceEditor", "scene.sequence_editor"),
    ("SpaceSequenceEditor", "scene.sequence_editor.view"),
    ("SequencerPreviewOverlay", "scene.sequence_editor.view.preview_overlay"),
    ("DisplaySafeAreas", "scene.safe_areas"),
];
const PROXY_OWNER_ROOTS: [(&str, &str); 2] = [("MovieStrip", ACTIVE_STRIP), ("StripProxy", ACTIVE_STRIP_PROXY)];

pub fn active_strip_of(engine: &dyn SnapshotReads) -> Option<&Strip> {
    let editor = engine.sequence_editor()?;

    editor.strip(editor.active_strip?)
}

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
}
