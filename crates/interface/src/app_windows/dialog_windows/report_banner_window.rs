use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const REPORT_BANNER_WINDOW: &str = "report_banner";
pub const BANNER_TEXT: &str = "banner.text";
pub const BANNER_KIND_TEXT: &str = "banner.kind";
pub const BANNER_PICTURE_PATH: &str = "banner.picture";
pub const OPEN_INFO_LOG_OPERATOR: &str = "banner.open_info_log";
pub const BANNER_TOOLTIP: &str = "Open the Info log (\u{2318}-click copies the report)";
const BANNER_PICTURE_TEXT: &str = "banner.picture_id";

const REPORT_BANNER_FORM: &str = include_str!("../../../data/interface/forms/dialog_report_banner.tsv");

pub fn report_banner_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let shown_picture = snapshot.number(BANNER_PICTURE_PATH).unwrap_or_default();
    let shown = match shown_picture > 0.0 {
        true => snapshot.clone().with_text(BANNER_PICTURE_TEXT, &(shown_picture as u64).to_string()),
        false => snapshot.clone(),
    };

    form_of_table(REPORT_BANNER_FORM, &shown)
}
