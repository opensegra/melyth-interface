use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::render_interface_region::retained_window::{RegionAlpha, RetainedWindow};
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_render::renderer_core_viewport_new::gpu::shared_context;
use objc2::MainThreadMarker;
use objc2_app_kit::NSEvent;

use crate::host_error::HostError;
use crate::host_window::HostWindow;

pub struct HostPanelWindow {
    window: HostWindow,
    pixels_per_point: f32,
}

impl HostPanelWindow {
    pub fn opened(
        title: &str,
        title_bar_colour: Rgba,
        width_points: f32,
        height_points: f32,
        pixels_per_point: f32,
    ) -> Result<Self, HostError> {
        let window =
            HostWindow::opened_in_background(title, title_bar_colour, width_points, height_points, pixels_per_point)?;

        Ok(Self { window, pixels_per_point })
    }

    pub fn surface(&self) -> Result<RetainedWindow, HostError> {
        let context = shared_context().ok_or(HostError::NoGpu)?;
        let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(self.window.layer_pointer());
        let drawn = unsafe { context.instance.create_surface_unsafe(target) }.map_err(|_| HostError::NoSurface)?;
        let (width_points, height_points) = self.window.size_points();

        RetainedWindow::with_alpha(
            drawn,
            width_points,
            height_points,
            self.pixels_per_point,
            INTERFACE_FONT_BYTES,
            RegionAlpha::PostMultiplied,
        )
        .ok_or(HostError::NoPainter)
    }

    pub fn size_points(&self) -> (f32, f32) {
        self.window.size_points()
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }

    pub fn resized(&mut self) -> Option<(f32, f32)> {
        self.window.resized_to_its_view()
    }

    pub fn holds(&self, event: &NSEvent, main: MainThreadMarker) -> bool {
        event.window(main).is_some_and(|held| held.windowNumber() == self.window.number())
    }

    pub fn point_of(&self, event: &NSEvent, main: MainThreadMarker) -> Option<RegionPoint> {
        self.window.point_in_view(event.locationInWindow(), event.window(main).is_some())
    }

    pub fn closed_by_hand(&self) -> bool {
        self.window.closed_by_hand()
    }

    pub fn raised(&self) {
        self.window.raised();
    }

    pub fn closed(&self) {
        self.window.closed();
    }
}
