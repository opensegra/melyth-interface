use melyth_interface::mask_overlay::mask_overlay_picture::MaskOverlayPicture;
use melyth_interface::render_interface_region::retained_window::RetainedWindow;

pub fn upload_mask_overlay(surface: &mut RetainedWindow, overlay: &MaskOverlayPicture) {
    if surface.picture_revision(overlay.id) == Some(overlay.revision) {
        return;
    }

    let (width, height) = (overlay.width_pixels, overlay.height_pixels);
    let uploaded = surface.set_picture(overlay.id, &overlay.rgba, width, height, overlay.has_alpha);

    if uploaded.is_ok() {
        surface.set_picture_revision(overlay.id, overlay.revision);
    }
}
