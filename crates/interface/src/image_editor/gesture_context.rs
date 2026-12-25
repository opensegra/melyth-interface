use crate::hit_path::region_event::KeyModifiers;

use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::uv_modal::PICK_RADIUS_POINTS;

pub const BOX_THRESHOLD_POINTS: f32 = 3.0;
pub const GESTURE_BASE: u64 = 3 << 46;

pub struct GestureContext<'context> {
    pub snapshot: &'context ImageEditorSnapshot,
    pub settings: &'context mut ImageAreaSettings,
    pub view: ImageViewTransform,
    pub modifiers: KeyModifiers,
    pub gesture_count: &'context mut u64,
    pub shows_node_gizmo: bool,
    pub area_key: &'context str,
}

impl GestureContext<'_> {
    pub fn next_gesture(&mut self) -> u64 {
        *self.gesture_count += 1;

        GESTURE_BASE + *self.gesture_count
    }

    pub fn pick_radius(&self) -> f32 {
        PICK_RADIUS_POINTS / self.view.image_rect().width.max(1.0)
    }

    pub fn subtracts(&self) -> bool {
        self.modifiers.control || self.modifiers.command
    }
}
