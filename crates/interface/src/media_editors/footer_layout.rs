use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::hit_list::WidgetStates;
use crate::layout::bar_items::bar_items_of;
use crate::layout::header_strip::{HeaderShown, HeaderStrip};
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::media_editors::media_colours::{header_back, header_edge};
use crate::media_editors::media_editor_snapshot::{FrameTiming, PlaybackState};
use crate::media_editors::media_painter::MediaPainter;
use crate::timeline::header_rows::{
    FOOTER_REGION, PlaybackBar, SEQUENCER_SPACE, SEQUENCER_SPACE_TYPE, playback_shape, show_frame_values,
};
use crate::timeline::timeline_snapshot::TimelineSnapshot;

pub struct FooterInputs<'shown> {
    pub timing: &'shown FrameTiming,
    pub playback: PlaybackState,
    pub states: &'shown WidgetStates,
}

fn timeline_of(inputs: &FooterInputs<'_>) -> TimelineSnapshot {
    TimelineSnapshot {
        current_frame: inputs.timing.current_frame,
        frame_start: inputs.timing.frame_start,
        frame_end: inputs.timing.frame_end,
        frames_per_second: inputs.timing.frames_per_second,
        playing: inputs.playback.playing,
        auto_keying: inputs.playback.auto_keying,
        snap_playhead: inputs.playback.snap_playhead,
        use_preview_range: inputs.timing.use_preview_range,
        ..TimelineSnapshot::default()
    }
}

pub fn lay_out_footer(
    painter: &mut MediaPainter<'_>,
    footer: PointRect,
    inputs: &FooterInputs<'_>,
    kept: &mut KeptHeader,
    strip: &mut HeaderStrip,
) {
    if footer.width <= 0.0 || footer.height <= 0.0 {
        return;
    }

    let snapshot = timeline_of(inputs);
    let shape = playback_shape(&snapshot, painter.theme.widget_unit_points);

    if !kept.holds_shape(shape) {
        let bar = PlaybackBar::of(&snapshot, true, SEQUENCER_SPACE_TYPE);
        let rows = bar.rows(SEQUENCER_SPACE, FOOTER_REGION);

        kept.hold(shape, bar_items_of(&rows, bar.shown(), painter.theme, painter.atlas));
    }

    show_frame_values(kept, &snapshot);

    let hovered = kept.show_states(inputs.states);
    let shown = HeaderShown {
        scrolled_points: strip.offset_points(),
        hovered: hovered.as_deref(),
        space: SpaceKind::Sequencer,
    };

    painter.push_flat_box(footer, header_back());
    painter.push_horizontal_line(footer.y + 0.5, footer.x, footer.max_x(), header_edge());

    let laid = lay_out_kept_header(footer, kept, shown, painter.theme, painter.atlas);

    strip.adopt_laid(&laid);
    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}
