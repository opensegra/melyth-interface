use crate::media_editors::media_editor_kind::MediaEditorKind;

const PLAIN_POPOVER_UNITS: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MediaPopover {
    ClipDisplay,
    ClipOverlays,
    ClipGizmos,
    SequencerOverlays,
    SequencerSnapping,
    SequencerGizmos,
    Playback,
    SequencerPlayback,
    KeyframingSettings,
    AutoKeying,
    TimeJump,
    PlayheadSnapping,
}

impl MediaPopover {
    pub const EVERY: [MediaPopover; 12] = [
        MediaPopover::ClipDisplay,
        MediaPopover::ClipOverlays,
        MediaPopover::ClipGizmos,
        MediaPopover::SequencerOverlays,
        MediaPopover::SequencerSnapping,
        MediaPopover::SequencerGizmos,
        MediaPopover::Playback,
        MediaPopover::SequencerPlayback,
        MediaPopover::KeyframingSettings,
        MediaPopover::AutoKeying,
        MediaPopover::TimeJump,
        MediaPopover::PlayheadSnapping,
    ];

    pub const fn panel_id(self) -> &'static str {
        match self {
            MediaPopover::ClipDisplay => "CLIP_PT_display",
            MediaPopover::ClipOverlays => "CLIP_PT_overlay",
            MediaPopover::ClipGizmos => "CLIP_PT_gizmo_display",
            MediaPopover::SequencerOverlays => "SEQUENCER_PT_overlay",
            MediaPopover::SequencerSnapping => "SEQUENCER_PT_snapping",
            MediaPopover::SequencerGizmos => "SEQUENCER_PT_gizmo_display",
            MediaPopover::Playback | MediaPopover::SequencerPlayback => "TIME_PT_playback",
            MediaPopover::KeyframingSettings => "TIME_PT_keyframing_settings",
            MediaPopover::AutoKeying => "TIME_PT_auto_keyframing",
            MediaPopover::TimeJump => "TIME_PT_jump",
            MediaPopover::PlayheadSnapping => "TIME_PT_playhead_snapping",
        }
    }

    pub const fn editor(self) -> Option<MediaEditorKind> {
        match self {
            MediaPopover::ClipDisplay | MediaPopover::ClipOverlays | MediaPopover::ClipGizmos => {
                Some(MediaEditorKind::Clip)
            }
            MediaPopover::SequencerOverlays | MediaPopover::SequencerSnapping | MediaPopover::SequencerGizmos => {
                Some(MediaEditorKind::Sequencer)
            }
            MediaPopover::Playback
            | MediaPopover::SequencerPlayback
            | MediaPopover::KeyframingSettings
            | MediaPopover::AutoKeying
            | MediaPopover::TimeJump
            | MediaPopover::PlayheadSnapping => None,
        }
    }

    pub const fn width_units(self) -> f32 {
        match self {
            MediaPopover::ClipDisplay | MediaPopover::ClipOverlays | MediaPopover::SequencerOverlays => 13.0,
            MediaPopover::SequencerSnapping => 11.0,
            MediaPopover::ClipGizmos | MediaPopover::SequencerGizmos => 8.0,
            MediaPopover::Playback | MediaPopover::SequencerPlayback => 13.0,
            MediaPopover::AutoKeying => 9.0,
            MediaPopover::KeyframingSettings | MediaPopover::TimeJump | MediaPopover::PlayheadSnapping => {
                PLAIN_POPOVER_UNITS
            }
        }
    }

    pub fn of_panel(panel: &str) -> Option<MediaPopover> {
        Self::EVERY.into_iter().find(|popover| popover.panel_id() == panel)
    }

    pub fn opened_from(panel: &str, in_sequencer: bool) -> Option<MediaPopover> {
        match Self::of_panel(panel)? {
            MediaPopover::Playback if in_sequencer => Some(MediaPopover::SequencerPlayback),
            popover => Some(popover),
        }
    }
}
