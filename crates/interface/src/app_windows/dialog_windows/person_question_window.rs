use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const PERSON_QUESTION_WINDOW: &str = "person_question";
pub const QUESTION_TEXT: &str = "question.question";
pub const DENY_OPERATOR: &str = "question.deny";
pub const ALLOW_OPERATOR: &str = "question.allow";

const PERSON_QUESTION_FORM: &str = include_str!("../../../data/interface/forms/dialog_person_question.tsv");

pub fn person_question_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(PERSON_QUESTION_FORM, snapshot)
}
