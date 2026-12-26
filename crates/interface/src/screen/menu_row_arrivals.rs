use melyth_actions::operator_names::app_shell_operators::arrival_of;

use crate::panels::recorded_tables::RecordedRowRule;

const ARRIVED_ROWS: [&str; 22] = [
    "file.select_all.deselect",
    "file.select_all.invert",
    "file.select_all.select",
    "file.select_box",
    "file.view_selected",
    "nla.duplicate_linked_move",
    "nla.duplicate_move",
    "nla.previewrange_set",
    "nla.view_all",
    "nla.view_frame",
    "nla.view_selected",
    "object.convert.greasepencil",
    "object.make_links_data.effects",
    "poselib.create_pose_asset",
    "render.opengl.animation.sequencer",
    "render.opengl.sequencer",
    "sequencer.view_zoom_ratio",
    "template.node_operator_asset_root_items",
    "transform.transform.mask_shrinkfatten",
    "view2d.zoom_border",
    "view3d.transform_gizmo_set.scale_translate_rotate",
    "wm.tool_set_by_id",
];

pub fn row_arrival(row: &RecordedRowRule) -> Option<String> {
    if ARRIVED_ROWS.binary_search(&row.key.to_lowercase().as_str()).is_ok() {
        return None;
    }

    row.arrives.clone().or_else(|| arrival_of(&row.key))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::pressed_operation::PressedOperation;

    #[test]
    fn the_arrived_rows_stay_in_order_for_the_search() {
        assert!(ARRIVED_ROWS.is_sorted());
    }

    #[test]
    fn every_arrived_row_names_an_operation_the_application_runs() {
        for key in ARRIVED_ROWS {
            assert!(PressedOperation::parsed(key).is_some(), "{key}");
        }
    }
}
