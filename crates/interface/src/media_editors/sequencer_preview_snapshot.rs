use melyth_engine_session::preview_pictures::StripTextEditMarks;
use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_interface_draw::draw_list::PictureId;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SequencerViewShown {
    #[default]
    Timeline,
    Preview,
    TimelineAndPreview,
}

impl SequencerViewShown {
    pub fn shows_timeline(self) -> bool {
        matches!(self, Self::Timeline | Self::TimelineAndPreview)
    }

    pub fn shows_preview(self) -> bool {
        matches!(self, Self::Preview | Self::TimelineAndPreview)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PreviewDisplayShown {
    #[default]
    Image,
    Waveform,
    RgbParade,
    VectorScope,
    Histogram,
}

impl PreviewDisplayShown {
    pub fn is_a_scope(self) -> bool {
        !matches!(self, Self::Image)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GraticuleBlendShown {
    #[default]
    Alpha,
    Additive,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraticuleLineShown {
    pub from: [f32; 2],
    pub to: [f32; 2],
    pub colour: [f32; 4],
    pub blend: GraticuleBlendShown,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GraticuleAreaShown {
    pub corners: [[f32; 2]; 4],
    pub colours: [[f32; 4]; 4],
    pub blend: GraticuleBlendShown,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GraticuleLabelShown {
    pub at: [f32; 2],
    pub text: String,
    pub colour: [f32; 4],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewGraticule {
    pub lines: Vec<GraticuleLineShown>,
    pub areas: Vec<GraticuleAreaShown>,
    pub labels: Vec<GraticuleLabelShown>,
}

impl PreviewGraticule {
    pub fn is_empty(&self) -> bool {
        self.lines.is_empty() && self.areas.is_empty() && self.labels.is_empty()
    }
}

pub type PreviewSegment = [[f32; 2]; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PreviewFrameBox {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewGuides {
    pub composition: Vec<PreviewSegment>,
    pub composition_colour: [f32; 4],
    pub safe_areas: Vec<PreviewFrameBox>,
}

impl PreviewGuides {
    pub fn is_empty(&self) -> bool {
        self.composition.is_empty() && self.safe_areas.is_empty()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PreviewFrameOverlayShown {
    #[default]
    Rectangle,
    Reference,
    Current,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewFrameOverlay {
    pub kind: PreviewFrameOverlayShown,
    pub region: [f32; 4],
    pub reference: Option<PictureId>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequencerPreview {
    pub display_mode: PreviewDisplayShown,
    pub frame_width_pixels: u32,
    pub frame_height_pixels: u32,
    pub picture: Option<PictureId>,
    pub overexposed: Option<PictureId>,
    pub graticule: PreviewGraticule,
    pub guides: PreviewGuides,
    pub cursor: Option<[f32; 2]>,
    pub frame_overlay: Option<PreviewFrameOverlay>,
    pub zooms_to_fit: bool,
    pub edits_text: bool,
    pub text_marks: Option<StripTextEditMarks>,
    pub metadata: MetadataBoxes,
}

impl SequencerPreview {
    pub fn has_a_frame(&self) -> bool {
        self.frame_width_pixels > 0 && self.frame_height_pixels > 0
    }

    pub fn frame_aspect(&self) -> f32 {
        if !self.has_a_frame() {
            return 1.0;
        }

        self.frame_width_pixels as f32 / self.frame_height_pixels as f32
    }
}
