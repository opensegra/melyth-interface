use super::*;
use melyth_action_values::grease_pencil::image::data::ImageId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_screen::file_select_actions::{asked_file_select_of, begun_file_select};
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::view_state::file_select_operation::FileSelectReply;
use melyth_interface::view_state::media_file_operation::MediaFileOperation;

impl InterfaceSession {
    pub(super) fn asked_file_select(&mut self, operation: FileSelectOperation) {
        asked_file_select_of(&mut self.melyth, operation);
    }

    pub fn wanted_file_select_title(&self) -> Option<String> {
        self.melyth.file_select_wanted.as_ref().map(|request| request.operation.title())
    }

    pub fn asked_wanted_file_select(&mut self) {
        if self.melyth.file_select_wanted.is_none() {
            return;
        }
        if self.panel.is_some() {
            self.melyth.file_select_wanted = None;

            return;
        }

        self.ask_for_panel(ScreenEditor::FileBrowser { assets: false });
    }

    pub fn began_wanted_file_select(&mut self) {
        let Some(request) = self.melyth.file_select_wanted.take() else { return };
        let Some(panel) = self.panel.as_mut() else { return };

        if begun_file_select(panel, request, &self.melyth.used_file_formats) {
            self.panel_refreshed();
        }
    }

    fn gave_opened_block_to_pointer(&mut self, operator: OperatorId, pointer: &str, created: Option<u64>) {
        let snapshot = self.melyth.engine.published_snapshot();
        let name = match operator {
            OperatorId::IMAGE_OPEN => {
                created.and_then(|image| snapshot.image(ImageId(image))).map(|image| image.name.clone())
            }
            OperatorId::CLIP_OPEN => snapshot.editors_movie_clip().map(|clip| clip.name.clone()),
            _ => None,
        };
        let Some(name) = name else { return };

        if let Some(action) = property_action_of(&*snapshot, pointer, &ShownValue::Text(name), None) {
            self.applied_reported_action(action);
        }
    }

    pub fn finished_file_select(&mut self) -> bool {
        let Some(reply) = self.panel.as_mut().and_then(|panel| panel.hosts.file_select_reply.take()) else {
            return false;
        };

        if let FileSelectReply::Executed {
            operation: FileSelectOperation::OpenProject | FileSelectOperation::SaveProjectAs,
            paths,
            applied: true,
            ..
        } = &reply
            && let Some(path) = paths.first()
        {
            self.noted_recent_file(path);
        }

        if let FileSelectReply::Executed { operation: FileSelectOperation::SaveScreenshot, paths, .. } = &reply
            && let Some(path) = paths.first()
        {
            self.wrote_waiting_shot(path);
        }

        if let FileSelectReply::Executed {
            operation: FileSelectOperation::Media(MediaFileOperation::OpenImages),
            applied: true,
            created,
            ..
        } = &reply
            && let Some(image) = created.first()
        {
            self.showed_opened_image(*image);
        }

        if let FileSelectReply::Executed {
            operation: FileSelectOperation::Media(MediaFileOperation::OpenIntoPointer { operator, pointer }),
            applied: true,
            created,
            ..
        } = &reply
        {
            self.gave_opened_block_to_pointer(*operator, pointer, created.first().copied());
        }

        if let FileSelectReply::Executed {
            operation: FileSelectOperation::Media(MediaFileOperation::OpenSound),
            applied: true,
            paths,
            ..
        } = &reply
            && let Some(path) = paths.first()
        {
            self.gave_opened_sound_to_strip(path);
        }

        if let FileSelectReply::Executed { operation: FileSelectOperation::Media(media), paths, .. } = &reply
            && let Some(path) = paths.first()
        {
            self.ran_keymap_file(media, path);
        }

        self.refreshed_areas();

        true
    }
}
