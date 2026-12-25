use melyth_action_values::grease_pencil::image::data::ImageData;

use crate::editor_area_state::image_area_store::ImageAreaStore;

pub enum ShownImageBlock {}

impl ShownImageBlock {
    pub fn of<'images>(
        area_key: &str,
        store: &ImageAreaStore,
        images: &'images [ImageData],
    ) -> Option<&'images ImageData> {
        let shown = store.state(area_key).image?;

        images.iter().find(|image| image.id.0 == shown)
    }
}
