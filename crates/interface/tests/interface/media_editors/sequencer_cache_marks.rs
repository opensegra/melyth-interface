use std::collections::HashMap;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::media_editors::cache_marks::{CacheMarks, FrameSpan};
use melyth_interface::media_editors::media_colours::{
    COMPOSED_CACHE, COMPOSED_CACHE_BACK, SOURCE_CACHE, SOURCE_CACHE_BACK,
};
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, SequencerStrip, ShownStripKind,
};
use melyth_interface::media_editors::sequencer_preview_snapshot::SequencerViewShown;
use melyth_interface::panels::panel_tables::panel_of_tab;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, region_with};

fn strip(id: &str, channel: u32, kind: ShownStripKind) -> SequencerStrip {
    SequencerStrip { id: id.to_owned(), kind, channel, frame_start: 1.0, frame_end: 51.0, ..SequencerStrip::default() }
}

fn timeline_with(cache_marks: CacheMarks) -> MediaEditorSnapshot {
    MediaEditorSnapshot {
        content: MediaContent::Sequencer {
            timing: FrameTiming { frame_start: 1, frame_end: 101, ..FrameTiming::default() },
            playback: PlaybackState::default(),
            strips: vec![strip("1", 1, ShownStripKind::Movie), strip("2", 2, ShownStripKind::Sound)].into(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view: SequencerViewShown::Timeline,
            preview: None,
        },
        cache_marks,
        ..MediaEditorSnapshot::default()
    }
}

fn boxes_of(cache_marks: CacheMarks, atlas: &mut GlyphAtlas, fill: Rgba) -> Vec<PointRect> {
    let mut region = region_with(timeline_with(cache_marks), atlas);
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) if shape.fill_top == fill => Some(shape.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn composed_frames_are_marked_over_the_scene_range() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let marks = CacheMarks { composed: Some(vec![FrameSpan { first: 11, end: 31 }]), of_strips: None };
    let back = boxes_of(marks.clone(), &mut atlas, COMPOSED_CACHE_BACK);
    let kept = boxes_of(marks, &mut atlas, COMPOSED_CACHE);

    assert_eq!((back.len(), kept.len()), (1, 1));
    assert!((kept[0].width / back[0].width - 0.2).abs() < 1e-3, "20 of 100 frames: {kept:?} over {back:?}");
    assert_eq!(kept[0].y, back[0].y);
    assert!(boxes_of(CacheMarks::default(), &mut atlas, COMPOSED_CACHE_BACK).is_empty());

    Ok(())
}

#[test]
fn source_frames_are_marked_on_strips_that_make_a_picture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spans = HashMap::from([("1".to_owned(), vec![FrameSpan { first: 1, end: 11 }])]);
    let marks = CacheMarks { composed: None, of_strips: Some(spans) };
    let back = boxes_of(marks.clone(), &mut atlas, SOURCE_CACHE_BACK);
    let kept = boxes_of(marks, &mut atlas, SOURCE_CACHE);

    assert_eq!((back.len(), kept.len()), (1, 1), "the sound strip has no mark");
    assert!((kept[0].width / back[0].width - 0.2).abs() < 1e-3, "10 of 50 frames: {kept:?} over {back:?}");

    Ok(())
}

#[test]
fn every_row_of_the_cache_display_and_scene_strip_display_panels_is_live() {
    for (tab, id) in [
        ("sidebar.sequencer.cache", "SEQUENCER_PT_cache_view_settings"),
        ("sidebar.sequencer.view", "SEQUENCER_PT_preview"),
    ] {
        let panel = panel_of_tab(tab, id).unwrap_or_else(|| panic!("no {id}"));
        let rows = format!("{:?}{:?}", panel.header, panel.body);

        assert!(!rows.contains("rrives in"), "{id} still has a row that waits for an issue");
    }
}
