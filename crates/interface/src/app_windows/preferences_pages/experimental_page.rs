use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::panels::panel_row::RegionLayout;

const EXPERIMENTAL_FORM: &str = include_str!("../../../data/interface/forms/preferences_experimental.tsv");

pub fn experimental_page_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_table(EXPERIMENTAL_FORM, snapshot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_experimental_row_names_the_issue_that_delivers_the_feature_itself() {
        let drawn = experimental_page_layout(&AppWindowSnapshot::default());

        assert_eq!(drawn.panels.len(), 2, "space_userpref.py:3150-:3151 registers two experimental panels");
        assert_eq!(drawn.panels[0].body.len(), 3);
        assert_eq!(drawn.panels[1].body.len(), 2);
        assert!(
            drawn.panels.iter().flat_map(|panel| &panel.body).all(|row| matches!(
                row,
                crate::panels::panel_row::PanelRow::Tooltip { text, .. } if text.contains('#')
            )),
            "a row waits on an issue, never on nothing"
        );
    }
}
