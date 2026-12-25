use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_area_settings::ImageCentre;
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const ZOOM_STEPS_PER_DOUBLING: f64 = 3.0;
const ZOOM_DRAG_POINTS: f64 = 300.0;
const FREE_ZOOM_LOW: f64 = 0.1;
const FREE_ZOOM_HIGH: f64 = 4.0;
const SMALLEST_SHOWN_PIXELS: f64 = 4.0;
const FIT_MARGIN_PIXELS: f64 = 5.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ClipViewNavigation {
    FrameAll,
    ZoomToFit,
    FrameSelected,
    CentreCursor,
    ZoomIn,
    ZoomOut,
    ZoomRatio { ratio: f64 },
}

impl ClipViewNavigation {
    pub fn of_operation(operation: &PressedOperation) -> Option<Self> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::CLIP_VIEW_ALL if choice.last_word() == Some(ChoiceWord::FitView) => Some(Self::ZoomToFit),
            OperatorId::CLIP_VIEW_ALL => Some(Self::FrameAll),
            OperatorId::CLIP_VIEW_SELECTED => Some(Self::FrameSelected),
            OperatorId::CLIP_VIEW_CENTER_CURSOR => Some(Self::CentreCursor),
            OperatorId::CLIP_VIEW_ZOOM_IN => Some(Self::ZoomIn),
            OperatorId::CLIP_VIEW_ZOOM_OUT => Some(Self::ZoomOut),
            OperatorId::CLIP_VIEW_ZOOM_RATIO => {
                Some(Self::ZoomRatio { ratio: choice.number_of(ChoiceWord::Ratio).unwrap_or(1.0) })
            }
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipViewPlace {
    pub zoom: Option<f64>,
    pub centre: ImageCentre,
}

fn region_pixels(view: &ImageViewTransform) -> [f64; 2] {
    [f64::from(view.canvas.width) * view.pixels_per_point, f64::from(view.canvas.height) * view.pixels_per_point]
}

fn allowed_zoom(view: &ImageViewTransform, wanted: f64) -> f64 {
    if (FREE_ZOOM_LOW..=FREE_ZOOM_HIGH).contains(&wanted) {
        return wanted;
    }

    let shown_width = view.image_width_pixels * wanted;
    let shown_height = view.image_height_pixels * wanted;
    let vanishes = shown_width < SMALLEST_SHOWN_PIXELS && shown_height < SMALLEST_SHOWN_PIXELS && wanted < view.zoom;
    let [region_width, region_height] = region_pixels(view);
    let outgrows = region_width <= wanted || region_height <= wanted;

    if vanishes || outgrows || !wanted.is_finite() { view.zoom } else { wanted }
}

fn zoomed_by_powers_of_two(ratio: f64) -> f64 {
    2f64.powf(ratio.log2().floor())
}

fn selected_bounds(clip: &ClipCanvas) -> Option<([f64; 2], [f64; 2])> {
    if clip.masking {
        return None;
    }

    let markers = clip.tracks.iter().filter(|track| track.selected).filter_map(|track| track.marker);

    markers.fold(None, |bounds, marker| {
        let [x, y] = clip.stable_position(marker.offset_position).map(f64::from);

        Some(bounds.map_or(([x, y], [x, y]), |(low, high): ([f64; 2], [f64; 2])| {
            ([low[0].min(x), low[1].min(y)], [high[0].max(x), high[1].max(y)])
        }))
    })
}

fn centre_on(view: &ImageViewTransform, position: [f64; 2]) -> ImageCentre {
    ImageCentre {
        x_pixels: (position[0] - 0.5) * view.image_width_pixels,
        y_pixels: (position[1] - 0.5) * view.image_height_pixels,
    }
}

impl ClipViewPlace {
    pub fn transform_in(
        &self,
        canvas: PointRect,
        clip: &ClipCanvas,
        pixels_per_point: f64,
    ) -> Option<ImageViewTransform> {
        let has_area = clip.width_pixels > 0 && clip.height_pixels > 0 && canvas.width > 0.0 && canvas.height > 0.0;
        if clip.view != ClipEditorView::Clip || !has_area {
            return None;
        }

        let image_pixels = [f64::from(clip.width_pixels), f64::from(clip.height_pixels)];
        let aspect = clip.display_aspect.map_or([1.0, 1.0], |aspect| aspect.map(f64::from));
        let zoom = self
            .zoom
            .unwrap_or_else(|| ImageViewTransform::fitting_zoom(canvas, image_pixels, aspect, pixels_per_point, false));

        Some(ImageViewTransform {
            canvas,
            pixels_per_point,
            image_width_pixels: image_pixels[0],
            image_height_pixels: image_pixels[1],
            aspect,
            zoom,
            centre: self.centre,
        })
    }

    pub fn zoomed(view: &ImageViewTransform, wanted: f64, around: Option<RegionPoint>) -> Self {
        let zoom = allowed_zoom(view, wanted);
        let centre = around
            .filter(|point| view.canvas.contains(*point))
            .map_or(view.centre, |point| view.centre_keeping(view.pixel_at(point), point, zoom));

        Self { zoom: Some(zoom), centre }
    }

    pub fn zoomed_by_drag(view: &ImageViewTransform, start: RegionPoint, point: RegionPoint) -> Self {
        let factor = 1.0 + f64::from(start.y - point.y) / ZOOM_DRAG_POINTS;

        Self::zoomed(view, view.zoom * factor, Some(start))
    }

    pub fn panned(view: &ImageViewTransform, delta: RegionPoint) -> Self {
        Self { zoom: Some(view.zoom), centre: view.panned_centre(delta.x, delta.y) }
    }

    pub fn navigated(
        view: &ImageViewTransform,
        clip: &ClipCanvas,
        navigation: ClipViewNavigation,
        pointer: Option<RegionPoint>,
    ) -> Option<Self> {
        let step = 2f64.powf(1.0 / ZOOM_STEPS_PER_DOUBLING);

        match navigation {
            ClipViewNavigation::FrameAll => Some(Self::fitted(view, 0.0, false)),
            ClipViewNavigation::ZoomToFit => Some(Self::fitted(view, FIT_MARGIN_PIXELS, true)),
            ClipViewNavigation::FrameSelected => Self::framing_selected(view, clip),
            ClipViewNavigation::CentreCursor => {
                let cursor = clip.cursor?.map(f64::from);

                Some(Self { zoom: Some(view.zoom), centre: centre_on(view, cursor) })
            }
            ClipViewNavigation::ZoomIn => Some(Self::zoomed(view, view.zoom * step, pointer)),
            ClipViewNavigation::ZoomOut => Some(Self::zoomed(view, view.zoom / step, pointer)),
            ClipViewNavigation::ZoomRatio { ratio } => {
                let placed = Self::zoomed(view, ratio, None);
                let centre =
                    ImageCentre { x_pixels: placed.centre.x_pixels.trunc(), y_pixels: placed.centre.y_pixels.trunc() };

                Some(Self { centre, ..placed })
            }
        }
    }

    fn fitted(view: &ImageViewTransform, margin_pixels: f64, fits: bool) -> Self {
        let image_pixels =
            [view.image_width_pixels + 2.0 * margin_pixels, view.image_height_pixels + 2.0 * margin_pixels];
        let zoom =
            ImageViewTransform::fitting_zoom(view.canvas, image_pixels, view.aspect, view.pixels_per_point, fits);

        Self { zoom: Some(allowed_zoom(view, zoom)), centre: ImageCentre::default() }
    }

    fn framing_selected(view: &ImageViewTransform, clip: &ClipCanvas) -> Option<Self> {
        let (low, high) = selected_bounds(clip)?;
        let centre = centre_on(view, [0.5 * (low[0] + high[0]), 0.5 * (low[1] + high[1])]);
        let width = ((high[0] - low[0]) * view.image_width_pixels).trunc();
        let height = ((high[1] - low[1]) * view.image_height_pixels).trunc();
        if width <= 0.0 || height <= 0.0 {
            return Some(Self { zoom: Some(view.zoom), centre });
        }

        let [region_width, region_height] = region_pixels(view);
        let ratio = (region_width / (width * view.aspect[0])).min(region_height / (height * view.aspect[1]));

        Some(Self { zoom: Some(zoomed_by_powers_of_two(ratio)), centre })
    }
}
