use super::*;
use std::path::PathBuf;
use std::process::Command;

use crate::component_shot::encoded_png;
use crate::host_window::write_pasteboard_png;
use melyth_action_values::grease_pencil::image::data::{ImageData, ImageId, ImageSource};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::rigging::volume_sequence::frame_file_path;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::raster::image_display::{DisplayChannels, display_bytes};
use melyth_hosting::ffi_screen::file_select_actions::{asked_file_select_near, located_path};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::region::image_form_requests::image_of_root;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::view_state::media_file_operation::MediaFileOperation;

const TILE_TOKEN: &str = "<UDIM>";
const FIRST_TILE: i32 = 1001;
const IMAGE_EDITOR_SETTING: &str = "PreferencesFilePaths.image_editor";
const FILE_OPENER: &str = "/usr/bin/open";
const PACKED_REPORT: &str = "Image is packed, unpack before editing";
const NO_PATH_REPORT: &str = "Image path not set";
const NOT_LAUNCHED_REPORT: &str =
    "Image editor could not be launched, ensure that the path in Preferences > File Paths is valid";

pub fn image_file_named(image: &ImageData) -> String {
    match image.source {
        ImageSource::Tiled => {
            let tile = image.tiles.get(image.active_tile).map_or(FIRST_TILE, |tile| tile.number);

            image.filepath.replace(TILE_TOKEN, &tile.to_string())
        }
        ImageSource::Sequence => frame_file_path(&image.filepath, image.frame_current),
        _ => image.filepath.clone(),
    }
}

impl InterfaceSession {
    pub(super) fn ran_image_host_operator(&mut self, operation: &PressedOperation) -> Option<bool> {
        let ran = match operation.operator()? {
            OperatorId::IMAGE_OPEN => return self.noted_image_open_area(),
            OperatorId::IMAGE_REPLACE => Ok(self.asked_replacement_image()),
            OperatorId::IMAGE_FILE_BROWSE => Ok(self.asked_form_image_file(operation)),
            OperatorId::IMAGE_SAVE_AS => Ok(self.asked_image_save(operation)),
            OperatorId::IMAGE_CLIPBOARD_COPY => self.copied_shown_image(),
            OperatorId::IMAGE_EXTERNAL_EDIT => self.edited_image_externally(),
            _ => return None,
        };

        if let Err(report) = &ran {
            self.entry.hosts.info_log.record(InfoReportKind::Error, report);
            self.refreshed_areas();
        }

        Some(ran.unwrap_or(false))
    }

    fn noted_image_open_area(&mut self) -> Option<bool> {
        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let area = self.entry.screen.every_shown_area().find(|area| area.id == area_id)?;
        let shows_images = area.typed_region::<ImageEditorRegion>().is_some();

        self.dialogs.image_open_area = self.shown_workspace().filter(|_| shows_images).map(|shown| (shown, area_id));

        None
    }

    pub(super) fn showed_opened_image(&mut self, image: u64) {
        let Some((workspace, area_id)) = self.dialogs.image_open_area.take() else { return };

        self.entry.hosts.shown_images.insert((workspace, area_id), image);
        self.entry.screen.forget_area_values(area_id);
        self.entry.screen.ask_area(area_id);
    }

    fn shown_image_path(&self) -> Option<(u64, String)> {
        let image = self.shown_image()?;
        let snapshot = self.melyth.engine.published_snapshot();
        let shown = snapshot.image(image)?;
        let filepath = if shown.filepath.is_empty() { shown.name.clone() } else { shown.filepath.clone() };

        Some((image.0, filepath))
    }

    fn asked_form_image_file(&mut self, operation: &PressedOperation) -> bool {
        let PressedOperation::Operator { choice, .. } = operation else { return false };
        let snapshot = self.melyth.engine.published_snapshot();
        let Some(image) = image_of_root(&*snapshot, &choice.text()) else { return false };
        let Some(filepath) = snapshot.image(ImageId(image)).map(|shown| shown.filepath.clone()) else { return false };

        self.asked_image_file(image, &filepath)
    }

    fn asked_replacement_image(&mut self) -> bool {
        let Some((image, filepath)) = self.shown_image_path() else { return false };

        self.asked_image_file(image, &filepath)
    }

    fn asked_image_file(&mut self, image: u64, filepath: &str) -> bool {
        let replacing = FileSelectOperation::Media(MediaFileOperation::ReplaceImage { image });

        asked_file_select_near(&mut self.melyth, replacing, filepath);

        true
    }

    fn asked_image_save(&mut self, operation: &PressedOperation) -> bool {
        let PressedOperation::Operator { choice, .. } = operation else { return false };
        let Some((image, filepath)) = self.shown_image_path() else { return false };

        let copy = choice.names(ChoiceWord::Copy);
        let saving = FileSelectOperation::Media(MediaFileOperation::SaveImageAs { image, copy });

        asked_file_select_near(&mut self.melyth, saving, &filepath);

        true
    }

    fn shown_image(&self) -> Option<ImageId> {
        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let area = self.entry.screen.every_shown_area().find(|area| area.id == area_id)?;
        let snapshot = area.typed_region::<ImageEditorRegion>()?.snapshot();

        snapshot.answered.shown_image.or(snapshot.picture.as_ref().map(|picture| picture.image)).map(ImageId)
    }

    fn copied_shown_image(&mut self) -> Result<bool, String> {
        let Some(image) = self.shown_image() else { return Ok(false) };
        let snapshot = self.melyth.engine.published_snapshot();
        let Some(buffer) = snapshot.image_pixels(image) else { return Ok(false) };

        let rgba = display_bytes(buffer, buffer.is_float(), DisplayChannels::ColorAlpha);
        let encoded = encoded_png(&rgba, buffer.width, buffer.height).map_err(|error| error.to_string())?;

        Ok(write_pasteboard_png(&encoded))
    }

    fn image_file(&mut self) -> Result<Option<PathBuf>, String> {
        let snapshot = self.melyth.engine.published_snapshot();
        let Some(image) = self.shown_image().and_then(|image| snapshot.image(image)) else { return Ok(None) };

        if !image.packed.is_empty() {
            return Err(PACKED_REPORT.to_owned());
        }
        if image.filepath.is_empty() {
            return Err(NO_PATH_REPORT.to_owned());
        }

        let file = located_path(self.melyth.engine.document_path(), &image_file_named(image));

        if !file.is_file() {
            return Err(format!("Image path '{}' not found, image may be packed or unsaved", file.display()));
        }

        Ok(Some(file))
    }

    fn edited_image_externally(&mut self) -> Result<bool, String> {
        let Some(file) = self.image_file()? else { return Ok(false) };
        let mut opener = Command::new(FILE_OPENER);

        if let ShownValue::Text(editor) = self.shown_preference(IMAGE_EDITOR_SETTING)
            && !editor.is_empty()
        {
            opener.arg("-a").arg(editor.trim_end_matches('/'));
        }

        opener.arg(file).spawn().map(|_| true).map_err(|_| NOT_LAUNCHED_REPORT.to_owned())
    }
}
