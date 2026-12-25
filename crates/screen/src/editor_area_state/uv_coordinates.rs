use melyth_action_values::screen_rect::ScreenSize;

use crate::editor_area_state::image_area_store::ImageAreaState;

pub enum UVCoordinates {}

impl UVCoordinates {
    pub const UV_SPACE_SIZE: ScreenSize = ScreenSize::new(256.0, 256.0);

    pub fn scale(state: &ImageAreaState, shown_image_size: Option<ScreenSize>) -> ScreenSize {
        if !state.shows_pixel_coordinates {
            return ScreenSize::new(1.0, 1.0);
        }

        shown_image_size.unwrap_or(Self::UV_SPACE_SIZE)
    }
}
