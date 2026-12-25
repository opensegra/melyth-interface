use crate::media_editors::sequencer_preview_snapshot::{
    GraticuleAreaShown, GraticuleBlendShown, GraticuleLabelShown, GraticuleLineShown, PreviewDisplayShown,
    PreviewFrameBox, PreviewFrameOverlay, PreviewFrameOverlayShown, PreviewGraticule, PreviewGuides, PreviewSegment,
    SequencerPreview, SequencerViewShown,
};
use melyth_action_values::composition::guides_guide_flags::CompositionGuideFlags;
use melyth_action_values::composition::guides_safe_area_flags::SafeAreaFlags;
use melyth_action_values::sequencer::strip::view::CompositionGuides;
use melyth_action_values::sequencer::strip::view::OverlayFrameType;
use melyth_action_values::sequencer::strip::view::PreviewDisplayMode;
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_interface_draw::draw_list::PictureId;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::select_core::engine::sequencer_preview_publication::sequencer_render_resolution;
use melyth_operators::session_sequencer_core::sequencer_rendering::sequencer_view_settings;
use melyth_operators::transform_tools::camera_guides::{FrameShape, composition_segments, safe_area_boxes};
use melyth_video_editing_core::sequencer_render_core::preview_scope_graticule::{GraticuleBlend, ScopeGraticule};
use melyth_video_editing_core::sequencer_render_core::raster_frame::RasterFrame;

use crate::media_editors::melyth_media_editors_sequencer_content::sequence_editor_of;

const PICTURE_SEED: u64 = 0x9e37_79b9_7f4a_7c15;
const PICTURE_PRIME: u64 = 0x100_0000_01b3;
const PREVIEW_FRAME_PICTURE: u64 = 1;
const PREVIEW_OVEREXPOSED_PICTURE: u64 = 2;

pub struct PreviewPicturePixels {
    pub picture: PictureId,
    pub revision: u64,
    pub rgba: Vec<u8>,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

fn picture_id_of(slot: u64, revision: u64) -> PictureId {
    PictureId((PICTURE_SEED ^ slot).wrapping_mul(PICTURE_PRIME) ^ revision.wrapping_mul(PICTURE_PRIME))
}

pub fn sequencer_view_shown(view_type: SequencerViewType) -> SequencerViewShown {
    match view_type {
        SequencerViewType::Sequencer => SequencerViewShown::Timeline,
        SequencerViewType::Preview => SequencerViewShown::Preview,
        SequencerViewType::SequencerPreview => SequencerViewShown::TimelineAndPreview,
    }
}

fn display_shown(mode: PreviewDisplayMode) -> PreviewDisplayShown {
    match mode {
        PreviewDisplayMode::Image => PreviewDisplayShown::Image,
        PreviewDisplayMode::Waveform => PreviewDisplayShown::Waveform,
        PreviewDisplayMode::RgbParade => PreviewDisplayShown::RgbParade,
        PreviewDisplayMode::VectorScope => PreviewDisplayShown::VectorScope,
        PreviewDisplayMode::Histogram => PreviewDisplayShown::Histogram,
    }
}

fn overlay_shown(kind: OverlayFrameType) -> PreviewFrameOverlayShown {
    match kind {
        OverlayFrameType::Rectangle => PreviewFrameOverlayShown::Rectangle,
        OverlayFrameType::Reference => PreviewFrameOverlayShown::Reference,
        OverlayFrameType::Current => PreviewFrameOverlayShown::Current,
    }
}

fn blend_shown(blend: GraticuleBlend) -> GraticuleBlendShown {
    match blend {
        GraticuleBlend::Alpha => GraticuleBlendShown::Alpha,
        GraticuleBlend::Additive => GraticuleBlendShown::Additive,
    }
}

fn graticule_shown(graticule: &ScopeGraticule) -> PreviewGraticule {
    PreviewGraticule {
        lines: graticule
            .lines
            .iter()
            .map(|line| GraticuleLineShown {
                from: line.from,
                to: line.to,
                colour: line.color,
                blend: blend_shown(line.blend),
            })
            .collect(),
        areas: graticule
            .areas
            .iter()
            .map(|area| GraticuleAreaShown {
                corners: area.corners,
                colours: area.colors,
                blend: blend_shown(area.blend),
            })
            .collect(),
        labels: graticule
            .labels
            .iter()
            .map(|label| GraticuleLabelShown { at: label.at, text: label.text.clone(), colour: label.color })
            .collect(),
    }
}

fn guide_flags_of(guides: CompositionGuides) -> CompositionGuideFlags {
    CompositionGuideFlags {
        show_composition_thirds: guides.shows_thirds,
        show_composition_center: guides.shows_center,
        show_composition_center_diagonal: guides.shows_center_diagonal,
        show_composition_golden: guides.shows_golden,
        show_composition_golden_tria_a: guides.shows_golden_triangle_a,
        show_composition_golden_tria_b: guides.shows_golden_triangle_b,
        show_composition_harmony_tri_a: guides.shows_harmony_triangle_a,
        show_composition_harmony_tri_b: guides.shows_harmony_triangle_b,
    }
}

fn preview_guides_of(engine: &EngineSnapshot, resolution: [u32; 2]) -> PreviewGuides {
    let view = sequencer_view_settings(engine);
    let overlay = view.preview_overlay;
    let shape = FrameShape::of_resolution(resolution);
    let composition: Vec<PreviewSegment> = match view.shows_composition_guides() {
        true => composition_segments(&guide_flags_of(overlay.composition_guides), shape),
        false => Vec::new(),
    };
    let margins = engine.project().safe_areas();
    let safe = SafeAreaFlags { show_safe_areas: view.shows_safe_areas(), show_safe_center: overlay.shows_safe_center };

    PreviewGuides {
        composition,
        composition_colour: overlay.composition_guide_color,
        safe_areas: safe_area_boxes(safe, &margins)
            .into_iter()
            .map(|drawn| PreviewFrameBox { min: drawn.min, max: drawn.max })
            .collect(),
    }
}

fn frame_overlay_of(engine: &EngineSnapshot) -> Option<PreviewFrameOverlay> {
    let editor = sequence_editor_of(engine)?;
    let view = editor.view;

    if !view.shows_overlay || !editor.show_overlay_frame {
        return None;
    }

    Some(PreviewFrameOverlay {
        kind: overlay_shown(view.overlay_frame_type),
        region: editor.overlay_frame_rect,
        reference: None,
    })
}

fn edits_text(engine: &EngineSnapshot) -> bool {
    let Some(editor) = sequence_editor_of(engine) else { return false };
    let Some(active) = editor.active_strip else { return false };

    editor.strips.by_id(active).is_some_and(|strip| strip.flags.text_editing_active)
}

fn display_byte(channel: f32) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn straight_bytes(frame: &RasterFrame) -> Vec<u8> {
    let row_values = frame.width.max(1);

    frame
        .pixels
        .chunks_exact(row_values)
        .rev()
        .flatten()
        .flat_map(|pixel| {
            let alpha = pixel[3].clamp(0.0, 1.0);
            let share = if alpha > 0.0 { 1.0 / alpha } else { 0.0 };

            [
                display_byte(pixel[0] * share),
                display_byte(pixel[1] * share),
                display_byte(pixel[2] * share),
                display_byte(alpha),
            ]
        })
        .collect()
}

pub struct PreviewContent {
    pub shown: SequencerPreview,
    pub pictures: Vec<PreviewPicturePixels>,
}

pub fn preview_content_of(engine: &EngineSnapshot) -> Option<PreviewContent> {
    let view = sequencer_view_settings(engine);

    if !view.view_type.shows_preview() {
        return None;
    }

    let resolution = sequencer_render_resolution(engine);
    let guides = preview_guides_of(engine, resolution);
    let frame_overlay = frame_overlay_of(engine);
    let cursor = view
        .preview_overlay
        .shows_2d_cursor
        .then(|| sequence_editor_of(engine).map_or([0.0, 0.0], |editor| editor.cursor_location));
    let edits = edits_text(engine);
    let mut pictures = Vec::new();
    let mut shown = SequencerPreview {
        display_mode: display_shown(view.display_mode),
        frame_width_pixels: resolution[0],
        frame_height_pixels: resolution[1],
        picture: None,
        overexposed: None,
        graticule: PreviewGraticule::default(),
        guides,
        cursor,
        frame_overlay,
        zooms_to_fit: view.zooms_to_fit,
        edits_text: edits,
    };
    let Some(published) = engine.sequencer_preview.as_deref() else { return Some(PreviewContent { shown, pictures }) };

    let display = &published.display;

    shown.graticule = graticule_shown(&display.graticule);

    if display.frame.width > 0 && display.frame.height > 0 {
        let revision = published.generation;
        let picture = picture_id_of(PREVIEW_FRAME_PICTURE, revision);

        shown.picture = Some(picture);
        pictures.push(PreviewPicturePixels {
            picture,
            revision,
            rgba: straight_bytes(&display.frame),
            width_pixels: display.frame.width as u32,
            height_pixels: display.frame.height as u32,
        });
    }

    if let Some(overexposed) = &display.overexposed {
        let revision = published.generation;
        let picture = picture_id_of(PREVIEW_OVEREXPOSED_PICTURE, revision);

        shown.overexposed = Some(picture);
        pictures.push(PreviewPicturePixels {
            picture,
            revision,
            rgba: straight_bytes(overexposed),
            width_pixels: overexposed.width as u32,
            height_pixels: overexposed.height as u32,
        });
    }

    Some(PreviewContent { shown, pictures })
}

pub fn sequencer_preview_pixels(engine: &EngineSnapshot) -> Vec<PreviewPicturePixels> {
    preview_content_of(engine).map(|content| content.pictures).unwrap_or_default()
}
