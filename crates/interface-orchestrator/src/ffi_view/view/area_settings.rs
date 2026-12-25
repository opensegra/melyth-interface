use crate::ffi_view::view::view_core::View;
use melyth_action_values::document::part::id::PartId;
use melyth_engine_view::view_core::area_view_settings::{LocalCameraSettings, QuadViewSettings, ViewLockSettings};

impl View {
    pub fn note_settings_changed(&mut self) {
        self.settings_revision += 1;
    }

    pub fn lock_settings_shown(&self) -> ViewLockSettings {
        ViewLockSettings {
            object_id: self.lock.object.map(|part| part.0),
            to_cursor: self.lock.cursor,
            rotation: self.lock.rotation,
            camera_to_view: self.through.locks_camera,
        }
    }

    pub fn set_local_camera_settings(&mut self, settings: LocalCameraSettings) {
        self.local_camera_settings = settings;
        self.set_local_camera(settings.shown_camera().map(PartId));
        self.note_settings_changed();
    }

    pub fn set_quad_view(&mut self, settings: QuadViewSettings) {
        if self.quad_view != settings {
            self.quad_view = settings;
            self.note_settings_changed();
        }
    }

    pub fn set_lock_settings(&mut self, settings: ViewLockSettings) {
        self.set_camera_lock(settings.camera_to_view);
        self.set_lock(settings.object_id.map(PartId), settings.to_cursor, settings.rotation);
    }
}
