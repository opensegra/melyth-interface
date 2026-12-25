use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const UNDO_STEPS_PATH: &str = "system.undo_steps";
pub const UNDO_MEMORY_LIMIT_PATH: &str = "system.undo_memory_limit";
pub const GLOBAL_UNDO_PATH: &str = "system.global_undo";
pub const TEXTURE_TIME_OUT_PATH: &str = "system.texture_time_out";
pub const TEXTURE_COLLECTION_RATE_PATH: &str = "system.texture_collection_rate";
pub const VBO_TIME_OUT_PATH: &str = "system.vbo_time_out";
pub const VBO_COLLECTION_RATE_PATH: &str = "system.vbo_collection_rate";
pub const STACK_LIMIT_PATH: &str = "system.geometry_nodes_stack_limit";
pub const MEDIA_BACKEND_PATH: &str = "system.media_backend";
pub const MEDIA_BACKEND_REASON_TEXT: &str = "system.media_backend_reason";
pub const FFMPEG_BACKEND: &str = "FFMPEG";
pub const NATIVE_BACKEND: &str = "NATIVE";

const SYSTEM_FORM: &str = include_str!("../../../data/interface/forms/preferences_system.tsv");

pub fn system_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(SYSTEM_FORM, snapshot)
}

#[cfg(test)]
mod tests {
    use crate::panels::panel_row::PanelRow;
    use melyth_interface_draw::layout_tree::PropertyControl;

    use super::*;

    fn backend_options(snapshot: &AppWindowSnapshot) -> Vec<(String, Option<String>)> {
        let body = system_page_layout(snapshot)
            .panels
            .into_iter()
            .find(|panel| panel.id == "system.media")
            .map(|panel| panel.body)
            .unwrap_or_default();

        body.iter()
            .filter_map(|node| match node {
                PanelRow::Property { control: PropertyControl::Choice { options, .. }, .. } => Some(options),
                _ => None,
            })
            .flatten()
            .map(|option| (option.identifier.clone(), option.arrives.clone()))
            .collect()
    }

    fn media_body_length(snapshot: &AppWindowSnapshot) -> usize {
        system_page_layout(snapshot)
            .panels
            .iter()
            .find(|panel| panel.id == "system.media")
            .map_or(0, |panel| panel.body.len())
    }

    #[test]
    fn the_media_backend_row_offers_both_backends_and_marks_the_one_that_cannot_run_with_its_reason() {
        let reason = "Needs the FFmpeg driver: it was not found";
        let installed = AppWindowSnapshot::default();
        let missing = AppWindowSnapshot::default().with_text(MEDIA_BACKEND_REASON_TEXT, reason);

        assert_eq!(
            backend_options(&installed),
            [(FFMPEG_BACKEND.to_owned(), None), (NATIVE_BACKEND.to_owned(), None)],
            "with the driver there, both backends are offered plainly"
        );
        assert_eq!(
            backend_options(&missing),
            [(FFMPEG_BACKEND.to_owned(), Some(reason.to_owned())), (NATIVE_BACKEND.to_owned(), None),],
            "the backend that cannot run carries its reason, and Melyth's own stays offered"
        );
        assert_eq!(media_body_length(&installed), 1, "no reason, no note");
        assert_eq!(
            media_body_length(&missing),
            3,
            "the choice, the reason and what to do about it, and nothing is chosen for the person"
        );
    }
}
