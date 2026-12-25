use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

pub const PROPOSAL_WINDOW: &str = "proposal";
pub const TITLE_TEXT: &str = "proposal.title";
pub const SUMMARY_TEXT: &str = "proposal.summary";
pub const PARTS_LIST: &str = "proposal.parts";
pub const REASONS_LIST: &str = "proposal.reasons";
pub const PART_PATH_PREFIX: &str = "proposal.part.";
pub const ROUGH_OUTLINE_SUFFIX: &str = ".rough";
pub const DISMISS_OPERATOR: &str = "proposal.dismiss";
pub const ADD_OPERATOR: &str = "proposal.add";
pub const TITLE_PICTURE: u64 = 1;
const PART_TITLE_PREFIX: &str = "proposal.part_title.";
const REASON_TEXT_PREFIX: &str = "proposal.reason.";
const ADD_TITLE_TEXT: &str = "proposal.add_title";
const ANY_CHOSEN_PATH: &str = "proposal.any_chosen";
const ROUGH_OUTLINE_NOTE: &str = "  \u{b7}  rough outline";

const PROPOSAL_FORM: &str = include_str!("../../../data/interface/forms/dialog_proposal.tsv");

fn add_title(chosen: usize, offered: usize) -> String {
    match chosen {
        _ if chosen == offered => "Add All Parts".to_owned(),
        1 => "Add 1 Part".to_owned(),
        _ => format!("Add {chosen} Parts"),
    }
}

pub fn proposal_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let parts = snapshot.list(PARTS_LIST);
    let chosen = parts.iter().filter(|part| snapshot.flag(&format!("{PART_PATH_PREFIX}{}", part.id))).count();
    let mut shown = snapshot
        .clone()
        .with_text(ADD_TITLE_TEXT, &add_title(chosen, parts.len()))
        .with_value(ANY_CHOSEN_PATH, ShownValue::Flag(chosen > 0));

    for part in parts {
        let mut title = part.label.clone();

        if snapshot.flag(&format!("{PART_PATH_PREFIX}{}{ROUGH_OUTLINE_SUFFIX}", part.id)) {
            title.push_str(ROUGH_OUTLINE_NOTE);
        }

        shown = shown.with_text(&format!("{PART_TITLE_PREFIX}{}", part.id), &title);

        if let Some(reason) = snapshot.listed_entry(REASONS_LIST, &part.id).filter(|reason| !reason.label.is_empty()) {
            shown = shown.with_text(&format!("{REASON_TEXT_PREFIX}{}", part.id), &reason.label);
        }
    }

    form_of_table(PROPOSAL_FORM, &shown)
}
