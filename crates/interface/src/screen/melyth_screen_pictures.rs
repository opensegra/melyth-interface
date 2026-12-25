use crate::render_interface_region::retained_window::RetainedWindow;
use melyth_engine_session::picture_source::ShownPixels;
use melyth_interface_draw::draw_list::PictureId;
use std::hash::{DefaultHasher, Hash, Hasher};

pub fn transparent_texels(rgba: &[u8]) -> bool {
    rgba.as_chunks::<4>().0.iter().any(|texel| texel[3] < u8::MAX)
}

pub fn upload_preview(
    surface: &mut RetainedWindow,
    picture: PictureId,
    preview: &ShownPixels,
    shows_transparency: bool,
) {
    let mut hasher = DefaultHasher::new();

    preview.rgba.hash(&mut hasher);

    let revision = hasher.finish();
    if surface.picture_revision(picture) == Some(revision) {
        return;
    }

    let shows_transparency = shows_transparency && transparent_texels(&preview.rgba);

    if surface.set_picture(picture, &preview.rgba, preview.width, preview.height, shows_transparency).is_ok() {
        surface.set_picture_revision(picture, revision);
    }
}
