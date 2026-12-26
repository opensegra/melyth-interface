use melyth_actions::render_viewport_tools::first_person_navigation::FirstPersonMode;
use melyth_engine_session::camera_guides::CameraGuides;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HelplineShape {
    #[default]
    Move,
    Angle,
    Spring,
    AxisArrows,
    Trackball,
    ErrorDash,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModalPointer {
    FourDirectionArrow,
    Hidden,
    Stop,
}

impl HelplineShape {
    pub fn draws_dashed_line(self) -> bool {
        matches!(self, Self::Angle | Self::Spring | Self::ErrorDash)
    }

    pub fn modal_pointer(self) -> ModalPointer {
        match self {
            Self::Move => ModalPointer::FourDirectionArrow,
            Self::Angle | Self::Spring | Self::AxisArrows | Self::Trackball => ModalPointer::Hidden,
            Self::ErrorDash | Self::Error => ModalPointer::Stop,
        }
    }

    pub fn draws_its_own_pointer(self) -> bool {
        self.modal_pointer() == ModalPointer::Hidden
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HelplineFacts {
    pub shape: HelplineShape,
    pub centre: RegionPoint,
    pub pointer: RegionPoint,
    pub axis_direction: (f32, f32),
    pub arrow_colours: Option<[Rgba; 2]>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FirstPersonFacts {
    pub mode: FirstPersonMode,
    pub low: RegionPoint,
    pub high: RegionPoint,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NdofAxisFacts {
    pub centre: RegionPoint,
    pub ends: Vec<RegionPoint>,
    pub ring: Vec<RegionPoint>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NdofGuideFacts {
    pub axis: Option<NdofAxisFacts>,
    pub centre: Option<RegionPoint>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenAxisFacts {
    pub axis_index: usize,
    pub positive: bool,
    pub right: f32,
    pub up: f32,
    pub colour: Rgba,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum AxesStyle {
    #[default]
    Interactive,
    Simple {
        length_points: f32,
        brightness: f32,
    },
    Hidden,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QuadFacts {
    pub width_share: f32,
    pub height_share_from_bottom: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewportQuadCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl ViewportQuadCorner {
    pub const ALL: [Self; 4] = [Self::TopLeft, Self::TopRight, Self::BottomLeft, Self::BottomRight];

    pub fn side_name(self) -> Option<&'static str> {
        match self {
            Self::TopLeft => Some("top"),
            Self::TopRight => None,
            Self::BottomLeft => Some("front"),
            Self::BottomRight => Some("right"),
        }
    }
}

impl QuadFacts {
    pub fn corner_rects(&self, area: PointRect, separator_points: f32) -> [(ViewportQuadCorner, PointRect); 4] {
        let split_x = (area.width * self.width_share).round();
        let split_y = (area.height * (1.0 - self.height_share_from_bottom)).round();
        let half = 0.5 * separator_points;
        let rect_of = |corner: ViewportQuadCorner| {
            let left = matches!(corner, ViewportQuadCorner::TopLeft | ViewportQuadCorner::BottomLeft);
            let upper = matches!(corner, ViewportQuadCorner::TopLeft | ViewportQuadCorner::TopRight);
            let x = if left { 0.0 } else { split_x + half };
            let y = if upper { 0.0 } else { split_y + half };
            let width = if left { split_x - half } else { area.width - split_x - half };
            let height = if upper { split_y - half } else { area.height - split_y - half };

            PointRect::new(area.x + x, area.y + y, width.max(0.0), height.max(0.0))
        };

        ViewportQuadCorner::ALL.map(|corner| (corner, rect_of(corner)))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlaybackRateFacts {
    pub text: String,
    pub falls_behind: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CursorStroke {
    pub from: RegionPoint,
    pub to: RegionPoint,
    pub colour: Rgba,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CursorFacts {
    pub centre: RegionPoint,
    pub strokes: Vec<CursorStroke>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraFrameFacts {
    pub frame: PointRect,
    pub passepartout_alpha: Option<f32>,
    pub guides: Option<CameraGuides>,
    pub name: Option<String>,
    pub locks_camera: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewGuidesFacts {
    pub camera_frame: Option<CameraFrameFacts>,
    pub cursor: Option<CursorFacts>,
    pub helpline: Option<HelplineFacts>,
    pub first_person: Option<FirstPersonFacts>,
    pub ndof: Option<NdofGuideFacts>,
    pub axes: Vec<ScreenAxisFacts>,
    pub axes_style: AxesStyle,
    pub axes_size_points: Option<f32>,
    pub quad: Option<QuadFacts>,
    pub playback_rate: Option<PlaybackRateFacts>,
    pub proportional_circle: Option<(RegionPoint, f32)>,
    pub pixels_per_point: f32,
}
