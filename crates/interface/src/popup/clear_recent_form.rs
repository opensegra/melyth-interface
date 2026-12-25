use crate::popup::form_rows::{FormButton, FormOption, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const DIALOG_TITLE: &str = "Clear Recent Files List";
const DIALOG_WIDTH_POINTS: f32 = 300.0;
const REMOVE_KEY: &str = "clear_recent.remove";
const CANCEL_KEY: &str = "clear_recent.cancel";
const CONFIRM_KEY: &str = "clear_recent.confirm";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RecentFilesRemoved {
    #[default]
    All,
    Missing,
}

impl RecentFilesRemoved {
    pub const ALL: [RecentFilesRemoved; 2] = [Self::All, Self::Missing];

    pub fn identifier(self) -> &'static str {
        match self {
            Self::All => "ALL",
            Self::Missing => "MISSING",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::All => "All Items",
            Self::Missing => "Items Not Found",
        }
    }

    pub fn of_pick(control_id: &str, picked: &PickedValue) -> Option<RecentFilesRemoved> {
        let PickedValue::Choice(chosen) = picked else { return None };

        Self::ALL.into_iter().find(|removed| control_id == REMOVE_KEY && removed.identifier() == chosen)
    }

    pub fn kept_files(self, recent_files: &[String], exists: impl Fn(&str) -> bool) -> Vec<String> {
        match self {
            Self::All => Vec::new(),
            Self::Missing => recent_files.iter().filter(|path| exists(path)).cloned().collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClearRecentAnswer {
    Cancel,
    Confirm,
}

impl ClearRecentAnswer {
    pub const ALL: [ClearRecentAnswer; 2] = [Self::Cancel, Self::Confirm];

    pub fn control_id(self) -> &'static str {
        match self {
            Self::Cancel => CANCEL_KEY,
            Self::Confirm => CONFIRM_KEY,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Cancel => "Cancel",
            Self::Confirm => "Remove",
        }
    }

    pub fn of_control(control_id: &str) -> Option<ClearRecentAnswer> {
        Self::ALL.into_iter().find(|answer| answer.control_id() == control_id)
    }
}

pub fn clear_recent_form() -> FormSpec {
    let options = RecentFilesRemoved::ALL
        .into_iter()
        .map(|removed| FormOption {
            identifier: removed.identifier().to_owned(),
            label: removed.label().to_owned(),
            enabled: true,
        })
        .collect();
    let buttons = ClearRecentAnswer::ALL
        .into_iter()
        .map(|answer| FormButton {
            key: answer.control_id().to_owned(),
            label: answer.label().to_owned(),
            enabled: true,
            default: answer == ClearRecentAnswer::Confirm,
            closes: true,
            disabled_while: None,
        })
        .collect();

    FormSpec {
        title: Some(DIALOG_TITLE.to_owned()),
        rows: vec![
            FormRow::Separator,
            FormRow::Choice {
                key: REMOVE_KEY.to_owned(),
                label: Some("Remove".to_owned()),
                options,
                current: RecentFilesRemoved::default().identifier().to_owned(),
                segmented: true,
                enabled: true,
            },
            FormRow::Separator,
            FormRow::Buttons { buttons },
        ],
        width_points: Some(DIALOG_WIDTH_POINTS),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recent_files() -> Vec<String> {
        vec!["/work/kept.melyth".to_owned(), "/work/gone.melyth".to_owned()]
    }

    #[test]
    fn removing_every_item_leaves_an_empty_list() {
        assert!(RecentFilesRemoved::All.kept_files(&recent_files(), |_| true).is_empty());
    }

    #[test]
    fn removing_the_missing_items_keeps_the_files_that_exist() {
        let kept = RecentFilesRemoved::Missing.kept_files(&recent_files(), |path| path.ends_with("kept.melyth"));

        assert_eq!(kept, ["/work/kept.melyth"]);
    }

    #[test]
    fn a_pick_reads_back_as_what_is_removed() {
        for removed in RecentFilesRemoved::ALL {
            let picked = PickedValue::Choice(removed.identifier().to_owned());

            assert_eq!(RecentFilesRemoved::of_pick(REMOVE_KEY, &picked), Some(removed));
            assert_eq!(RecentFilesRemoved::of_pick(CONFIRM_KEY, &picked), None);
        }
    }
}
