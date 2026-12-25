use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_area_settings::{ImageAreaSettings, ImageCentre};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_view_transform::{ImageViewTransform, UV_SPACE_PIXELS, ZOOM_STEP, clamped_zoom};

const CENTRE_UV: [f32; 2] = [0.5, 0.5];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ImageViewAction {
    FrameAll,
    FrameSelected,
    ZoomToFit,
    CentreCursor,
    CursorCentre,
    ZoomIn,
    ZoomOut,
    ZoomRatio { numerator: f64, denominator: f64 },
}

impl ImageViewAction {
    pub fn of_operation(operation: &PressedOperation) -> Option<Self> {
        let PressedOperation::Operator { operator, choice } = operation else { return None };

        match *operator {
            OperatorId::IMAGE_VIEW_ALL if choice.names(ChoiceWord::FitView) => Some(Self::ZoomToFit),
            OperatorId::IMAGE_VIEW_ALL => Some(Self::FrameAll),
            OperatorId::IMAGE_VIEW_SELECTED => Some(Self::FrameSelected),
            OperatorId::IMAGE_VIEW_CENTER_CURSOR => Some(Self::CentreCursor),
            OperatorId::IMAGE_VIEW_CURSOR_CENTER => Some(Self::CursorCentre),
            OperatorId::IMAGE_VIEW_ZOOM_IN => Some(Self::ZoomIn),
            OperatorId::IMAGE_VIEW_ZOOM_OUT => Some(Self::ZoomOut),
            OperatorId::IMAGE_VIEW_ZOOM_RATIO => {
                let numerator = choice.number_of(ChoiceWord::Ratio).unwrap_or(1.0);

                Some(Self::ZoomRatio { numerator, denominator: 1.0 })
            }
            _ => None,
        }
    }
}

pub fn view_transform_of(
    settings: &ImageAreaSettings,
    snapshot: &ImageEditorSnapshot,
    canvas: PointRect,
    pixels_per_point: f64,
) -> ImageViewTransform {
    let (image_pixels, aspect) =
        snapshot.picture.as_ref().map_or(([UV_SPACE_PIXELS, UV_SPACE_PIXELS], [1.0, 1.0]), |picture| {
            (
                [f64::from(picture.width_pixels), f64::from(picture.height_pixels)],
                [f64::from(picture.display_aspect[0]), f64::from(picture.display_aspect[1])],
            )
        });
    let zoom = settings
        .zoom
        .unwrap_or_else(|| ImageViewTransform::fitting_zoom(canvas, image_pixels, aspect, pixels_per_point, false));

    ImageViewTransform {
        canvas,
        pixels_per_point,
        image_width_pixels: image_pixels[0],
        image_height_pixels: image_pixels[1],
        aspect,
        zoom,
        centre: settings.centre,
    }
}

pub fn navigates(snapshot: &ImageEditorSnapshot) -> bool {
    snapshot.picture.is_some() || snapshot.is_uv_editor
}

pub fn zoom_view(settings: &mut ImageAreaSettings, view: &ImageViewTransform, zoom: f64, around: Option<RegionPoint>) {
    let zoom = clamped_zoom(zoom);

    match around.filter(|point| view.canvas.contains(*point)) {
        Some(point) => {
            settings.centre = view.centre_keeping(view.pixel_at(point), point, zoom);
            settings.zoom = Some(zoom);
        }
        None => {
            settings.centre = view.centre;
            settings.zoom = Some(zoom);
        }
    }
}

pub fn pan_view(settings: &mut ImageAreaSettings, view: &ImageViewTransform, delta_x_points: f32, delta_y_points: f32) {
    settings.zoom = Some(view.zoom);
    settings.centre = view.panned_centre(delta_x_points, delta_y_points);
}

fn frame_all(settings: &mut ImageAreaSettings, view: &ImageViewTransform, fits: bool) {
    settings.zoom = Some(ImageViewTransform::fitting_zoom(
        view.canvas,
        [view.image_width_pixels, view.image_height_pixels],
        view.aspect,
        view.pixels_per_point,
        fits,
    ));
    settings.centre = ImageCentre::default();
}

pub fn apply_view_action(
    settings: &mut ImageAreaSettings,
    snapshot: &ImageEditorSnapshot,
    view: &ImageViewTransform,
    action: ImageViewAction,
    pointer: Option<RegionPoint>,
) -> bool {
    if !navigates(snapshot) {
        return false;
    }

    match action {
        ImageViewAction::FrameAll => frame_all(settings, view, false),
        ImageViewAction::ZoomToFit => frame_all(settings, view, true),
        ImageViewAction::ZoomIn => zoom_view(settings, view, view.zoom * ZOOM_STEP, pointer),
        ImageViewAction::ZoomOut => zoom_view(settings, view, view.zoom / ZOOM_STEP, pointer),
        ImageViewAction::CursorCentre => {
            frame_all(settings, view, true);
            settings.uv_cursor = CENTRE_UV;
        }
        ImageViewAction::CentreCursor => {
            settings.zoom = Some(view.zoom);
            settings.centre = ImageCentre {
                x_pixels: (f64::from(settings.uv_cursor[0]) - 0.5) * view.image_width_pixels,
                y_pixels: (f64::from(settings.uv_cursor[1]) - 0.5) * view.image_height_pixels,
            };
        }
        ImageViewAction::FrameSelected => {
            let Some((low, high)) = snapshot.selected_uv_bounds() else { return false };

            let (zoom, centre) = view.framing_of_uvs(low, high);

            settings.zoom = Some(zoom);
            settings.centre = centre;
        }
        ImageViewAction::ZoomRatio { numerator, denominator } => {
            zoom_view(settings, view, numerator / denominator, None);
            settings.centre =
                ImageCentre { x_pixels: settings.centre.x_pixels.trunc(), y_pixels: settings.centre.y_pixels.trunc() };
        }
    }

    true
}

pub fn zoom_to_box(
    settings: &mut ImageAreaSettings,
    view: &ImageViewTransform,
    first: RegionPoint,
    second: RegionPoint,
) {
    let first = view.pixel_at(first);
    let second = view.pixel_at(second);
    let width = (second[0] - first[0]).abs();
    let height = (second[1] - first[1]).abs();
    if width <= 1.0 || height <= 1.0 {
        return;
    }

    let zoom = (f64::from(view.canvas.width) * view.pixels_per_point / (width * view.aspect[0]))
        .min(f64::from(view.canvas.height) * view.pixels_per_point / (height * view.aspect[1]));

    settings.zoom = Some(clamped_zoom(zoom));
    settings.centre = ImageCentre {
        x_pixels: 0.5 * (first[0] + second[0]) - 0.5 * view.image_width_pixels,
        y_pixels: 0.5 * (first[1] + second[1]) - 0.5 * view.image_height_pixels,
    };
}
