use crate::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const CHECK_VIEWS_WINDOW: &str = "check_views";
pub const SUMMARY_TEXT: &str = "check.summary";
pub const LEGEND_LIST: &str = "check.legend";
pub const VIEWS_LIST: &str = "check.views";
pub const LINES_LIST_PREFIX: &str = "check.lines.";
pub const SCORE_TEXT_PREFIX: &str = "check.score.";
pub const SCORE_PICTURE_PREFIX: &str = "check.score_picture.";
pub const PICTURE_WIDTH_PREFIX: &str = "check.picture_width.";
pub const PICTURE_HEIGHT_PREFIX: &str = "check.picture_height.";
pub const RUNNING_PATH: &str = "check.running";
pub const PROGRESS_PATH: &str = "check.progress";
pub const CHECK_AGAIN_OPERATOR: &str = "check.again";
pub const STOP_OPERATOR: &str = "check.stop";
pub const DONE_OPERATOR: &str = "check.done";
const CARD_WIDTH_PREFIX: &str = "check.card_width.";
const CARD_HEIGHT_PREFIX: &str = "check.card_height.";
const SCORE_PICTURE_ID_PREFIX: &str = "check.score_picture_id.";
const CARD_PICTURE_WIDTH_POINTS: f32 = 220.0;
const CARD_PICTURE_TALLEST_POINTS: f32 = 300.0;

const CHECK_VIEWS_FORM: &str = include_str!("../../../data/interface/forms/dialog_check_views.tsv");

fn card_picture_size(check: &ListedEntry, snapshot: &AppWindowSnapshot) -> Option<(f32, f32)> {
    let width = snapshot.number(&format!("{PICTURE_WIDTH_PREFIX}{}", check.id))?;
    let height = snapshot.number(&format!("{PICTURE_HEIGHT_PREFIX}{}", check.id))?;
    if check.picture == 0 || width <= 0.0 {
        return None;
    }

    let shown_height = (CARD_PICTURE_WIDTH_POINTS * (height / width) as f32).min(CARD_PICTURE_TALLEST_POINTS);
    let shown_width = shown_height * (width / height) as f32;

    Some((shown_width, shown_height))
}

pub fn check_views_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let mut shown = snapshot.clone();

    for check in snapshot.list(VIEWS_LIST) {
        if let Some((width, height)) = card_picture_size(check, snapshot) {
            shown = shown
                .with_text(&format!("{CARD_WIDTH_PREFIX}{}", check.id), &width.to_string())
                .with_text(&format!("{CARD_HEIGHT_PREFIX}{}", check.id), &height.to_string());
        }

        let score_picture = snapshot.number(&format!("{SCORE_PICTURE_PREFIX}{}", check.id)).unwrap_or_default();

        if score_picture > 0.0 {
            shown =
                shown.with_text(&format!("{SCORE_PICTURE_ID_PREFIX}{}", check.id), &(score_picture as u64).to_string());
        }
    }

    form_of_table(CHECK_VIEWS_FORM, &shown)
}
