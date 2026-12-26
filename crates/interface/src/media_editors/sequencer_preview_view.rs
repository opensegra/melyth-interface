use crate::hit_path::pressed_operation::PressedOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::sequencer_preview_snapshot::{PreviewDisplayShown, SequencerPreview};
use melyth_foundation::names::name_words::words_after;

pub const SCOPE_PADDING_POINTS: f32 = 10.0;
const SMALLEST_SPAN: f32 = 1.0e-4;
const LARGEST_SPAN: f32 = 1.0e4;
const ZOOM_PER_SCROLL_POINT: f32 = 0.01;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewView {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreviewBorderPurpose {
    Ghost,
    Zoom,
}

impl Default for PreviewView {
    fn default() -> Self {
        PreviewView { min: [0.0, 0.0], max: [1.0, 1.0] }
    }
}

fn span(low: f32, high: f32) -> f32 {
    (high - low).abs().clamp(SMALLEST_SPAN, LARGEST_SPAN)
}

impl PreviewView {
    pub fn width(&self) -> f32 {
        span(self.min[0], self.max[0])
    }

    pub fn height(&self) -> f32 {
        span(self.min[1], self.max[1])
    }

    pub fn centre(&self) -> [f32; 2] {
        [0.5 * (self.min[0] + self.max[0]), 0.5 * (self.min[1] + self.max[1])]
    }

    pub fn of_centre(centre: [f32; 2], width: f32, height: f32) -> Self {
        let (half_width, half_height) = (0.5 * span(0.0, width), 0.5 * span(0.0, height));

        PreviewView {
            min: [centre[0] - half_width, centre[1] - half_height],
            max: [centre[0] + half_width, centre[1] + half_height],
        }
    }

    pub fn frame_rect_in(&self, area: PointRect) -> PointRect {
        let points_per_width = area.width / self.width();
        let points_per_height = area.height / self.height();
        let x = area.x - self.min[0] * points_per_width;
        let y = area.max_y() - (1.0 - self.min[1]) * points_per_height;

        PointRect::new(x, y, points_per_width, points_per_height)
    }

    pub fn frame_point_at(&self, area: PointRect, point: RegionPoint) -> [f32; 2] {
        let frame = self.frame_rect_in(area);
        let across = if frame.width > 0.0 { (point.x - frame.x) / frame.width } else { 0.0 };
        let up = if frame.height > 0.0 { (frame.max_y() - point.y) / frame.height } else { 0.0 };

        [across, up]
    }

    pub fn fitted_to(area: PointRect, preview: &SequencerPreview) -> Self {
        let whole = Self::fitted_frame(area, preview);

        if !preview.display_mode.is_a_scope() {
            return whole;
        }

        let framed = match preview.display_mode {
            PreviewDisplayShown::VectorScope => Self::fitted_circle(whole, area),
            _ => whole,
        };

        Self::padded_for_scope(framed, area)
    }

    fn fitted_frame(area: PointRect, preview: &SequencerPreview) -> Self {
        if !preview.has_a_frame() || area.width <= 0.0 || area.height <= 0.0 {
            return PreviewView::default();
        }

        let area_aspect = area.width / area.height;
        let frame_aspect = preview.frame_aspect();

        if area_aspect >= frame_aspect {
            let width = area_aspect / frame_aspect;

            return PreviewView::of_centre([0.5, 0.5], width, 1.0);
        }

        PreviewView::of_centre([0.5, 0.5], 1.0, frame_aspect / area_aspect)
    }

    fn fitted_circle(view: Self, area: PointRect) -> Self {
        if area.width <= 0.0 || area.height <= 0.0 {
            return view;
        }

        let area_aspect = area.width / area.height;
        let radius = 0.5 * view.width().min(view.height());
        let centre = view.centre();

        PreviewView::of_centre(centre, 2.0 * radius * area_aspect.max(1.0), 2.0 * radius * (1.0 / area_aspect).max(1.0))
    }

    fn padded_for_scope(view: Self, area: PointRect) -> Self {
        if area.width <= 0.0 || area.height <= 0.0 {
            return view;
        }

        let across = SCOPE_PADDING_POINTS * view.width() / area.width;
        let up = SCOPE_PADDING_POINTS * view.height() / area.height;

        PreviewView { min: [view.min[0] - across, view.min[1] - up], max: [view.max[0] + across, view.max[1] + up] }
    }

    pub fn zoomed_to_ratio(&self, area: PointRect, preview: &SequencerPreview, ratio: f32) -> Self {
        if !preview.has_a_frame() || ratio <= 0.0 || !ratio.is_finite() {
            return *self;
        }

        let width = area.width / (ratio * preview.frame_width_pixels as f32);
        let height = area.height / (ratio * preview.frame_height_pixels as f32);

        PreviewView::of_centre(self.centre(), width, height)
    }

    pub fn zoomed_to_border(&self, start: [f32; 2], corner: [f32; 2]) -> Self {
        let (width, height) = ((corner[0] - start[0]).abs(), (corner[1] - start[1]).abs());

        if width <= 0.0 || height <= 0.0 {
            return *self;
        }

        let scale = (width / self.width()).max(height / self.height());
        let centre = [0.5 * (start[0] + corner[0]), 0.5 * (start[1] + corner[1])];

        PreviewView::of_centre(centre, self.width() * scale, self.height() * scale)
    }

    pub fn panned_by_points(&mut self, area: PointRect, delta: RegionPoint) {
        if area.width <= 0.0 || area.height <= 0.0 {
            return;
        }

        let across = delta.x * self.width() / area.width;
        let up = delta.y * self.height() / area.height;

        self.min = [self.min[0] - across, self.min[1] + up];
        self.max = [self.max[0] - across, self.max[1] + up];
    }

    pub fn zoomed_by_scroll(&self, area: PointRect, around: RegionPoint, scroll_points: f32) -> Self {
        let factor = (-scroll_points * ZOOM_PER_SCROLL_POINT).exp();
        let anchor = self.frame_point_at(area, around);
        let width = span(0.0, self.width() * factor);
        let height = span(0.0, self.height() * factor);
        let across = if area.width > 0.0 { (around.x - area.x) / area.width } else { 0.5 };
        let up = if area.height > 0.0 { (area.max_y() - around.y) / area.height } else { 0.5 };
        let min = [anchor[0] - width * across, anchor[1] - height * up];

        PreviewView { min, max: [min[0] + width, min[1] + height] }
    }
}

pub const VIEW_ALL: &str = OperatorId::SEQUENCER_VIEW_ALL.idname();
pub const VIEW_ALL_PREVIEW: &str = OperatorId::SEQUENCER_VIEW_ALL_PREVIEW.idname();
pub const VIEW_FRAME: &str = OperatorId::SEQUENCER_VIEW_FRAME.idname();
pub const VIEW_SELECTED: &str = OperatorId::SEQUENCER_VIEW_SELECTED.idname();
pub const SCENE_RANGE: &str = OperatorId::ANIM_SCENE_RANGE_FRAME.idname();
pub const VIEW_ZOOM_RATIO_PREFIX: &str = "sequencer.view_zoom_ratio:";

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SequencerViewNavigation {
    FrameAll,
    FitPreviewInWindow,
    GoToCurrentFrame,
    FrameSelected,
    FrameSceneRange,
    ZoomRatio { ratio: f32 },
}

impl SequencerViewNavigation {
    pub fn operator_id(&self) -> String {
        match self {
            Self::FrameAll => VIEW_ALL.to_owned(),
            Self::FitPreviewInWindow => VIEW_ALL_PREVIEW.to_owned(),
            Self::GoToCurrentFrame => VIEW_FRAME.to_owned(),
            Self::FrameSelected => VIEW_SELECTED.to_owned(),
            Self::FrameSceneRange => SCENE_RANGE.to_owned(),
            Self::ZoomRatio { ratio } => format!("{VIEW_ZOOM_RATIO_PREFIX}{ratio}"),
        }
    }

    pub fn of_operation(operation: &PressedOperation) -> Option<Self> {
        match operation {
            PressedOperation::SequencerView(navigation) => Some(*navigation),
            PressedOperation::Operator { operator: OperatorId::SEQUENCER_VIEW_ZOOM_RATIO, choice } => {
                let ratio = choice.number_of(ChoiceWord::Ratio).unwrap_or(1.0);

                Some(Self::ZoomRatio { ratio: ratio as f32 })
            }
            PressedOperation::Operator { operator, .. } => Self::parse(operator.idname()),
            _ => None,
        }
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        match operator_id {
            VIEW_ALL => Some(Self::FrameAll),
            VIEW_ALL_PREVIEW => Some(Self::FitPreviewInWindow),
            VIEW_FRAME => Some(Self::GoToCurrentFrame),
            VIEW_SELECTED => Some(Self::FrameSelected),
            SCENE_RANGE => Some(Self::FrameSceneRange),
            _ => {
                let operator = words_after(operator_id, &["sequencer"], '.')?;
                let ratio = words_after(operator, &["view_zoom_ratio"], ':')?;

                Some(Self::ZoomRatio { ratio: ratio.parse().ok()? })
            }
        }
    }

    pub fn is_a_view_navigation(operator_id: &str) -> bool {
        Self::parse(operator_id).is_some()
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

    use super::PreviewView;

    use super::SequencerViewNavigation;

    const AREA: PointRect = PointRect { x: 0.0, y: 0.0, width: 400.0, height: 200.0 };

    #[test]
    fn the_whole_frame_fills_the_area_it_is_drawn_in() {
        let view = PreviewView::default();
        let frame = view.frame_rect_in(AREA);

        assert_eq!(frame.x, AREA.x);
        assert_eq!(frame.width, AREA.width);
        assert_eq!(frame.height, AREA.height);
    }

    #[test]
    fn a_region_point_reads_as_a_frame_fraction_with_y_upward() {
        let view = PreviewView::default();
        let bottom_left = view.frame_point_at(AREA, RegionPoint { x: 0.0, y: 200.0 });
        let top_right = view.frame_point_at(AREA, RegionPoint { x: 400.0, y: 0.0 });

        assert!((bottom_left[0]).abs() < 1.0e-5 && (bottom_left[1]).abs() < 1.0e-5);
        assert!((top_right[0] - 1.0).abs() < 1.0e-5 && (top_right[1] - 1.0).abs() < 1.0e-5);
    }

    #[test]
    fn panning_moves_the_frame_with_the_pointer_and_keeps_the_span() {
        let mut view = PreviewView::default();

        view.panned_by_points(AREA, RegionPoint { x: 40.0, y: 20.0 });

        assert!((view.width() - 1.0).abs() < 1.0e-5);
        assert!((view.height() - 1.0).abs() < 1.0e-5);
        assert!((view.min[0] - -0.1).abs() < 1.0e-5);
        assert!((view.min[1] - 0.1).abs() < 1.0e-5);
    }

    #[test]
    fn a_zoom_border_centres_the_view_and_keeps_its_aspect() {
        let view = PreviewView::default().zoomed_to_border([0.5, 0.25], [0.75, 0.75]);

        assert!((view.width() - 0.5).abs() < 1.0e-5);
        assert!((view.height() - 0.5).abs() < 1.0e-5);
        assert!((view.centre()[0] - 0.625).abs() < 1.0e-5);
        assert!((view.centre()[1] - 0.5).abs() < 1.0e-5);
        assert_eq!(PreviewView::default().zoomed_to_border([0.5, 0.5], [0.5, 0.5]), PreviewView::default());
    }

    #[test]
    fn every_view_navigation_operator_round_trips_through_its_id() {
        let cases = [
            SequencerViewNavigation::FrameAll,
            SequencerViewNavigation::FitPreviewInWindow,
            SequencerViewNavigation::GoToCurrentFrame,
            SequencerViewNavigation::FrameSelected,
            SequencerViewNavigation::ZoomRatio { ratio: 0.5 },
        ];

        for navigation in cases {
            let id = navigation.operator_id();

            assert!(SequencerViewNavigation::is_a_view_navigation(&id));
            assert_eq!(SequencerViewNavigation::parse(&id), Some(navigation));
        }

        assert!(!SequencerViewNavigation::is_a_view_navigation(OperatorId::SEQUENCER_SPLIT.idname()));
    }
}
