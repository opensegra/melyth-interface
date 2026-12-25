use melyth_operators::session_preset_core::l16_reference_parts::{
    ReferenceFormatKind, ReferenceSheetViewKind, SheetSplitRegion, detect_reference_format,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReferenceSheetEditorState {
    pub source_path: String,
    pub format: Option<ReferenceFormatKind>,
    pub drag_anchor_norm: Option<[f32; 2]>,
    pub active_view: ReferenceSheetViewKind,
    pub boxes: Vec<SheetSplitRegion>,
}

impl ReferenceSheetEditorState {
    pub fn open(source_path: &str) -> Self {
        Self {
            source_path: source_path.to_owned(),
            format: detect_reference_format(source_path),
            drag_anchor_norm: None,
            active_view: ReferenceSheetViewKind::Front,
            boxes: Vec::new(),
        }
    }

    pub fn begin_drag(&mut self, xy_norm: [f32; 2]) {
        self.drag_anchor_norm = Some([xy_norm[0].clamp(0.0, 1.0), xy_norm[1].clamp(0.0, 1.0)]);
    }

    pub fn finish_drag(&mut self, xy_norm: [f32; 2], view: ReferenceSheetViewKind) -> Option<SheetSplitRegion> {
        let start = self.drag_anchor_norm.take()?;
        let end = [xy_norm[0].clamp(0.0, 1.0), xy_norm[1].clamp(0.0, 1.0)];
        let x = start[0].min(end[0]);
        let y = start[1].min(end[1]);
        let width = (start[0] - end[0]).abs();
        let height = (start[1] - end[1]).abs();
        if width < 0.02 || height < 0.02 {
            return None;
        }

        let region = SheetSplitRegion { view, rect_norm: [x, y, width, height] };

        self.boxes.push(region.clone());

        Some(region)
    }
}
