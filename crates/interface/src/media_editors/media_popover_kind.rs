use crate::media_editors::media_editor_kind::MediaEditorKind;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaPopover {
    ClipDisplay,
    ClipOverlays,
    ClipGizmos,
    SequencerOverlays,
    SequencerSnapping,
    SequencerGizmos,
}

impl MediaPopover {
    pub const EVERY: [MediaPopover; 6] = [
        MediaPopover::ClipDisplay,
        MediaPopover::ClipOverlays,
        MediaPopover::ClipGizmos,
        MediaPopover::SequencerOverlays,
        MediaPopover::SequencerSnapping,
        MediaPopover::SequencerGizmos,
    ];

    pub const fn panel_id(self) -> &'static str {
        match self {
            MediaPopover::ClipDisplay => "CLIP_PT_display",
            MediaPopover::ClipOverlays => "CLIP_PT_overlay",
            MediaPopover::ClipGizmos => "CLIP_PT_gizmo_display",
            MediaPopover::SequencerOverlays => "SEQUENCER_PT_overlay",
            MediaPopover::SequencerSnapping => "SEQUENCER_PT_snapping",
            MediaPopover::SequencerGizmos => "SEQUENCER_PT_gizmo_display",
        }
    }

    pub const fn editor(self) -> MediaEditorKind {
        match self {
            MediaPopover::ClipDisplay | MediaPopover::ClipOverlays | MediaPopover::ClipGizmos => MediaEditorKind::Clip,
            MediaPopover::SequencerOverlays | MediaPopover::SequencerSnapping | MediaPopover::SequencerGizmos => {
                MediaEditorKind::Sequencer
            }
        }
    }

    pub const fn width_units(self) -> f32 {
        match self {
            MediaPopover::ClipDisplay | MediaPopover::ClipOverlays | MediaPopover::SequencerOverlays => 13.0,
            MediaPopover::SequencerSnapping => 11.0,
            MediaPopover::ClipGizmos | MediaPopover::SequencerGizmos => 8.0,
        }
    }

    pub fn of_panel(panel: &str) -> Option<MediaPopover> {
        Self::EVERY.into_iter().find(|popover| popover.panel_id() == panel)
    }
}
