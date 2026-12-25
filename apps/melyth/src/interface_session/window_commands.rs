use super::*;
use crate::component_shot::written_shot;

const BYTES_PER_PIXEL: usize = 4;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowShot {
    pub rgba: Vec<u8>,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

impl WindowShot {
    pub fn cropped(&self, rect: PointRect, pixels_per_point: f32) -> Option<WindowShot> {
        let pixels_of = |points: f32, limit: u32| ((points * pixels_per_point).round().max(0.0) as u32).min(limit);
        let (left, right) = (pixels_of(rect.x, self.width_pixels), pixels_of(rect.max_x(), self.width_pixels));
        let (top, bottom) = (pixels_of(rect.y, self.height_pixels), pixels_of(rect.max_y(), self.height_pixels));

        if right <= left || bottom <= top {
            return None;
        }

        let row_bytes = self.width_pixels as usize * BYTES_PER_PIXEL;
        let rgba = self
            .rgba
            .chunks_exact(row_bytes)
            .skip(top as usize)
            .take((bottom - top) as usize)
            .flat_map(|row| &row[left as usize * BYTES_PER_PIXEL..right as usize * BYTES_PER_PIXEL])
            .copied()
            .collect();

        Some(WindowShot { rgba, width_pixels: right - left, height_pixels: bottom - top })
    }
}

#[derive(Default)]
pub(super) struct WindowCommands {
    toggles_full_screen: bool,
    waiting_shot: Option<WindowShot>,
}

impl InterfaceSession {
    pub(super) fn ran_window_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        match operation.operator()? {
            OperatorId::WM_WINDOW_FULLSCREEN_TOGGLE => {
                self.dialogs.window_commands.toggles_full_screen = true;

                Some(true)
            }
            OperatorId::SCREEN_SCREENSHOT => Some(self.asked_to_save_shot(None)),
            OperatorId::SCREEN_SCREENSHOT_AREA => {
                let hovered = self.entry.screen.hovered_area();
                let area = self.entry.screen.every_shown_area().find(|area| Some(area.id) == hovered)?.outer;

                Some(self.asked_to_save_shot(Some(area)))
            }
            _ => None,
        }
    }

    pub fn took_full_screen_toggle(&mut self) -> bool {
        std::mem::take(&mut self.dialogs.window_commands.toggles_full_screen)
    }

    fn asked_to_save_shot(&mut self, crop: Option<PointRect>) -> bool {
        self.closed_popups();

        let Ok((rgba, width_pixels, height_pixels)) = self.painted_shot() else { return false };
        let whole = WindowShot { rgba, width_pixels, height_pixels };
        let shot = match crop {
            Some(rect) => whole.cropped(rect, self.pixels_per_point),
            None => Some(whole),
        };

        if shot.is_none() {
            return false;
        }

        self.dialogs.window_commands.waiting_shot = shot;
        self.asked_file_select(FileSelectOperation::SaveScreenshot);

        true
    }

    pub(super) fn wrote_waiting_shot(&mut self, path: &str) -> bool {
        let Some(shot) = self.dialogs.window_commands.waiting_shot.take() else { return false };

        match written_shot(&shot.rgba, shot.width_pixels, shot.height_pixels, std::path::Path::new(path)) {
            Ok(()) => true,
            Err(error) => {
                println!("the screenshot could not be written to {path}: {error}");

                false
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn numbered_shot() -> WindowShot {
        let rgba = (0..16_u8).flat_map(|pixel| [pixel, 0, 0, 255]).collect();

        WindowShot { rgba, width_pixels: 4, height_pixels: 4 }
    }

    #[test]
    fn an_editor_s_shot_holds_only_its_own_pixels() {
        let shot = numbered_shot().cropped(PointRect::new(0.5, 1.0, 1.0, 1.0), 2.0);
        let reds: Option<Vec<u8>> = shot.map(|shot| shot.rgba.chunks_exact(4).map(|pixel| pixel[0]).collect());

        assert_eq!(reds, Some(vec![9, 10, 13, 14]));
    }

    #[test]
    fn a_place_outside_the_window_has_no_shot() {
        assert_eq!(numbered_shot().cropped(PointRect::new(9.0, 9.0, 2.0, 2.0), 1.0), None);
    }
}
