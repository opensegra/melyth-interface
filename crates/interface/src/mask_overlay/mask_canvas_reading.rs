use melyth_action_values::mask::point_queries::{selected_points_median, selected_points_middle};
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::mask_overlay::mask_canvas_shown::MaskCanvasShown;
use crate::mask_overlay::mask_overlay_picture::{mask_overlay_picture, overlay_size};

pub fn mask_canvas_shown(engine: &dyn SnapshotReads, frame_size: Option<[u32; 2]>) -> MaskCanvasShown {
    let editing = engine.mask_editing();
    let frame = frame_size.filter(|size| size[0] > 0 && size[1] > 0);
    let drawing = frame.filter(|_| editing.show_spline).and_then(|size| engine.mask_drawing(size)).unwrap_or_default();
    let overlay = frame.filter(|_| editing.show_overlay).and_then(|size| {
        let size = overlay_size(size);
        let coverage = engine.mask_coverage(size)?;

        mask_overlay_picture(&coverage, size, editing.overlay_mode)
    });

    MaskCanvasShown {
        drawing,
        display_type: editing.display_type,
        shows_spline: editing.show_spline,
        shows_overlay: editing.show_overlay,
        overlay_mode: editing.overlay_mode,
        blend_factor: editing.blend_factor,
        overlay,
        selection_median: engine.edited_mask().and_then(selected_points_median).map(|median| median.to_array()),
        selection_middle: engine.edited_mask().and_then(selected_points_middle).map(|middle| middle.to_array()),
    }
}
