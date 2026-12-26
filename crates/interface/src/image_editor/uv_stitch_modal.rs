use melyth_actions::operator_ids::Action;
use melyth_actions_core::uv::uv_action::{UvAction, UvStitchMode};
use melyth_engine_session::uv_layout::UvStitchPreview;
use melyth_engine_session::uv_layout_request::StitchPreviewRequest;

use crate::hit_path::region_event::{KeyModifiers, RegionReply};
use crate::image_editor::canvas_gestures::CanvasGesture;
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_region::ImageEditorRegion;

const LIMIT_STEP: f32 = 0.01;
const SMALLEST_LIMIT: f32 = 0.01;

pub const STARTED_STITCH: StitchPreviewRequest = StitchPreviewRequest {
    use_limit: false,
    limit: 0.01,
    snap_islands: true,
    midpoint_snap: false,
    mode: None,
    static_island: 0,
    active_object_index: 0,
};

fn mode_of(preview: &UvStitchPreview) -> UvStitchMode {
    if preview.vertex_mode { UvStitchMode::Vertex } else { UvStitchMode::Edge }
}

fn step_limit(stitch: &mut StitchPreviewRequest, grows: bool) {
    let step = if grows { LIMIT_STEP } else { -LIMIT_STEP };

    stitch.limit = (stitch.limit + step).max(SMALLEST_LIMIT);
}

fn follow_key(
    stitch: &mut StitchPreviewRequest,
    preview: Option<&UvStitchPreview>,
    key: &str,
    modifiers: KeyModifiers,
) -> bool {
    match key {
        "=" | "+" if modifiers.option => step_limit(stitch, true),
        "-" if modifiers.option => step_limit(stitch, false),
        "l" => stitch.use_limit = !stitch.use_limit,
        "m" => stitch.midpoint_snap = !stitch.midpoint_snap,
        "s" => stitch.snap_islands = !stitch.snap_islands,
        "i" => {
            if let Some([object, island]) = preview.and_then(|shown| shown.next_island) {
                stitch.active_object_index = object;
                stitch.static_island = island;
            }
        }
        "tab" => {
            if let Some(shown) = preview {
                stitch.mode = Some(if shown.vertex_mode { UvStitchMode::Edge } else { UvStitchMode::Vertex });
            }
        }
        _ => return false,
    }

    true
}

pub fn stitched(stitch: &StitchPreviewRequest, preview: Option<&UvStitchPreview>) -> ImageEditorCommand {
    let [object, island] = preview.map_or([stitch.active_object_index, stitch.static_island], |shown| {
        [shown.active_object_index, shown.static_island]
    });

    ImageEditorCommand::Apply(Box::new(Action::Uv(UvAction::Stitch {
        use_limit: Some(stitch.use_limit),
        snap_islands: Some(stitch.snap_islands),
        limit: Some(stitch.limit),
        static_island: Some(island),
        active_object_index: Some(object),
        midpoint_snap: Some(stitch.midpoint_snap),
        clear_seams: None,
        mode: stitch.mode.or_else(|| preview.map(mode_of)),
    })))
}

impl ImageEditorRegion {
    pub fn stitch_request(&self) -> Option<StitchPreviewRequest> {
        match &self.gesture {
            Some(CanvasGesture::Stitch(stitch)) => Some(*stitch),
            _ => None,
        }
    }

    pub fn start_stitch(&mut self) {
        if self.snapshot.shows_uv_editing() && self.gesture.is_none() {
            self.gesture = Some(CanvasGesture::Stitch(STARTED_STITCH));
            self.forget_layout();
        }
    }

    pub fn end_stitch_without_preview(&mut self) {
        let asked = self.stitch_request();

        if asked.is_some() && self.snapshot.answered.stitch == asked && self.snapshot.uv_stitch.is_none() {
            self.gesture = None;
        }
    }

    pub fn press_stitch_key(&mut self, key: &str, modifiers: KeyModifiers) -> Option<RegionReply> {
        let Some(CanvasGesture::Stitch(stitch)) = &mut self.gesture else { return None };
        if !follow_key(stitch, self.snapshot.uv_stitch.as_ref(), key, modifiers) {
            return None;
        }

        self.forget_layout();

        Some(RegionReply { redraw: true, ..RegionReply::default() })
    }

    pub fn scroll_stitch_limit(&mut self, delta_y: f32) -> Option<RegionReply> {
        if !self.modifiers.option || delta_y == 0.0 {
            return None;
        }
        let Some(CanvasGesture::Stitch(stitch)) = &mut self.gesture else { return None };

        step_limit(stitch, delta_y > 0.0);
        self.forget_layout();

        Some(RegionReply { redraw: true, ..RegionReply::default() })
    }
}
