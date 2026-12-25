use std::time::Instant;

use melyth_hosting::animation_player::animation_player_window::{AnimationPlayerWindow, PLAYER_PICTURE};
use melyth_hosting::animation_player::rendered_playback::PlayerFootage;
use melyth_interface::app_windows::animation_player_region::BACKGROUND;
use melyth_interface::app_windows::shell_design::shell_design_numbers;
use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use objc2::MainThreadMarker;
use objc2_app_kit::NSEvent;

use crate::host_error::HostError;
use crate::host_panel_window::HostPanelWindow;
use crate::host_region_events::region_events_at;

const PLAYER_TITLE: &str = "Melyth Animation Player";

pub struct HostPlayerWindow {
    window: HostPanelWindow,
    surface: RetainedWindow,
    player: AnimationPlayerWindow,
    stepped_at: Instant,
    closes: bool,
}

impl HostPlayerWindow {
    pub fn opened(footage: PlayerFootage, pixels_per_point: f32) -> Result<Self, HostError> {
        let sizes = shell_design_numbers().sizes;
        let window = HostPanelWindow::opened(
            PLAYER_TITLE,
            BACKGROUND,
            sizes.animation_player_width as f32,
            sizes.animation_player_height as f32,
            pixels_per_point,
        )?;
        let surface = window.surface()?;
        let player = AnimationPlayerWindow::opened(footage, window.size_points())?;

        Ok(Self { window, surface, player, stepped_at: Instant::now(), closes: false })
    }

    pub fn took(&mut self, event: &NSEvent, main: MainThreadMarker) -> bool {
        if !self.window.holds(event, main) {
            return false;
        }

        for region in region_events_at(event, self.window.point_of(event, main)) {
            self.closes |= self.player.closes_after(&region);
        }

        true
    }

    pub fn wants_frames(&self) -> bool {
        self.player.wants_frames()
    }

    pub fn is_finished(&self) -> bool {
        self.closes || self.window.closed_by_hand()
    }

    pub fn closed(self) {
        self.window.closed();
    }

    pub fn ran(&mut self) -> Result<bool, HostError> {
        if let Some(size_points) = self.window.resized() {
            let pixels_per_point = self.window.pixels_per_point();

            self.surface.resize(size_points.0, size_points.1, pixels_per_point);
            self.player.resized(size_points, pixels_per_point);
        }

        let now = Instant::now();
        let elapsed_seconds = now.duration_since(self.stepped_at).as_secs_f64();

        self.stepped_at = now;

        if let Some(pixels) = self.player.stepped(elapsed_seconds) {
            let uploaded = self.surface.set_picture(PLAYER_PICTURE, &pixels.rgba, pixels.width, pixels.height, false);

            if let Err(refusal) = uploaded {
                self.player.refused_picture(&refusal.to_string());
            }
        }

        if !self.player.needs_paint() && !self.surface.owes_presentation() {
            return Ok(false);
        }
        if !self.surface.paints_retained() {
            return Err(HostError::NoPainter);
        }

        let paint = self.player.painted(self.surface.atlas());

        Ok(self.surface.paint_retained(&paint, BACKGROUND))
    }
}
