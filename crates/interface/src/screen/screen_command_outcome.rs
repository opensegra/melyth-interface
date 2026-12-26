use crate::hit_path::drag_payload::DragPayload;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::CursorShape;
use crate::region::melyth_region_file_open::FileOpenRequest;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;

pub struct StartedDrag {
    pub payload: DragPayload,
    pub from: PointRect,
    pub area: i64,
}

pub struct PreferenceSet {
    pub area: i64,
    pub path: String,
    pub value: ShownValue,
}

#[derive(Default)]
pub struct CommandOutcome {
    pub engine_changed: bool,
    pub cursor: CursorShape,
    pub hides_cursor: bool,
    pub operator: Option<(PressedOperation, i64)>,
    pub workspace_shown: Option<String>,
    pub drag: Option<StartedDrag>,
    pub clipboard: Option<String>,
    pub paste_area: Option<i64>,
    pub file_open: Option<i64>,
    pub cache_file_open: Option<(i64, FileOpenRequest)>,
    pub preference_sets: Vec<PreferenceSet>,
    pub editor_type_menu: Option<(i64, PointRect)>,
}

impl CommandOutcome {
    pub fn adopt_applied(&mut self, applied: bool, operation: &PressedOperation, area: i64) {
        self.engine_changed |= applied;
        if !applied {
            self.operator = Some((operation.clone(), area));
        }
    }
}
