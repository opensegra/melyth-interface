mod drawing_and_sculpting;
mod erasing_and_painting;
mod filling;
mod interpolating_and_tracing;
mod smoothing_and_settings;
mod vertex_colour_maths;

use glam::Vec3;
use melyth_grease_pencil::painting::screen_view::ScreenView;

pub const VIEW_PIXELS: f32 = 200.0;

pub fn front_view() -> ScreenView {
    let view = glam::camera::rh::view::look_at_mat4(Vec3::new(0.0, -10.0, 0.0), Vec3::ZERO, Vec3::Z);
    let projection = glam::camera::rh::proj::directx::orthographic(-1.0, 1.0, -1.0, 1.0, 0.1, 100.0);

    ScreenView::new(projection * view, view.inverse(), (VIEW_PIXELS, VIEW_PIXELS), true)
}
