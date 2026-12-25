use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::PointRect;

use crate::image_editor::image_area_settings::ShownChannels;

const CHANNEL_SLOTS: u64 = 8;
const LARGEST_REPEATS: i32 = 64;

pub fn picture_id_of(image: u64, channels: ShownChannels) -> PictureId {
    PictureId(image.wrapping_mul(CHANNEL_SLOTS) + channels.slot())
}

pub fn picture_parts_of(picture: PictureId) -> Option<(u64, ShownChannels)> {
    let channels = ShownChannels::from_slot(picture.0 % CHANNEL_SLOTS)?;

    Some((picture.0 / CHANNEL_SLOTS, channels))
}

pub fn picture_placements(rect: PointRect, canvas: PointRect, repeats: bool) -> Vec<PointRect> {
    if !repeats || rect.width <= 1.0 || rect.height <= 1.0 {
        return vec![rect];
    }

    let first_column = ((canvas.x - rect.x) / rect.width).floor() as i32;
    let last_column = ((canvas.max_x() - rect.max_x()) / rect.width).ceil() as i32;
    let first_row = ((canvas.y - rect.y) / rect.height).floor() as i32;
    let last_row = ((canvas.max_y() - rect.max_y()) / rect.height).ceil() as i32;
    let columns = first_column.max(-LARGEST_REPEATS)..=last_column.min(LARGEST_REPEATS).max(first_column);
    let rows = first_row.max(-LARGEST_REPEATS)..=last_row.min(LARGEST_REPEATS).max(first_row);

    rows.flat_map(|row| {
        columns.clone().map(move |column| {
            PointRect::new(
                rect.x + column as f32 * rect.width,
                rect.y + row as f32 * rect.height,
                rect.width,
                rect.height,
            )
        })
    })
    .collect()
}
