use melyth_action_values::document::scene_data::{STEREO_LEFT_NAME, STEREO_RIGHT_NAME};
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::part_lists::CheckedRows;
use melyth_engine_session::scene_facts::SceneFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::properties_content::ListContent;
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

const STEREO_VIEWS: &str = "stereo_views";
pub const RENDER_VIEWS: &str = "views";
pub const LINE_SETS: &str = "linesets";
const VIEW_CHECK: &str = "render_view_use.";
const LINE_SET_CHECK: &str = "line_set_render.";

fn stereo_indices(views: &CheckedRows) -> Vec<usize> {
    let is_stereo = |name: &str| name == STEREO_LEFT_NAME || name == STEREO_RIGHT_NAME;

    views.rows.names.iter().enumerate().filter(|(_, name)| is_stereo(name)).map(|(index, _)| index).collect()
}

fn checked_list(listed: &CheckedRows, indices: &[usize], check: &str) -> ListContent {
    ListContent {
        rows: indices.iter().filter_map(|index| listed.rows.names.get(*index).cloned()).collect(),
        active: listed.rows.active.and_then(|active| indices.iter().position(|index| *index == active)),
        arrival: None,
        checks: indices.iter().map(|index| format!("{check}{index}")).collect(),
        icons: Vec::new(),
    }
}

pub fn scene_lists_of(scene: &SceneFacts) -> Vec<(String, ListContent)> {
    let views = &scene.render_views;
    let line_sets = &scene.freestyle_line_sets;
    let every_view: Vec<usize> = (0..views.rows.names.len()).collect();
    let every_line_set: Vec<usize> = (0..line_sets.rows.names.len()).collect();

    vec![
        (STEREO_VIEWS.to_owned(), checked_list(views, &stereo_indices(views), VIEW_CHECK)),
        (RENDER_VIEWS.to_owned(), checked_list(views, &every_view, VIEW_CHECK)),
        (LINE_SETS.to_owned(), checked_list(line_sets, &every_line_set, LINE_SET_CHECK)),
    ]
}

pub fn scene_list_rename(list: &str, index: usize, name: &str) -> Option<Action> {
    let name = Some(name.to_owned());

    Some(Action::Data(match list {
        RENDER_VIEWS => DataAction::SetRenderView { index, active: false, name, use_view: None },
        LINE_SETS => DataAction::SetFreestyleLineSet { index, active: false, name, show_render: None },
        _ => return None,
    }))
}

fn view_change(index: usize, active: bool, use_view: Option<bool>) -> DataAction {
    DataAction::SetRenderView { index, active, name: None, use_view }
}

fn line_set_change(index: usize, active: bool, show_render: Option<bool>) -> DataAction {
    DataAction::SetFreestyleLineSet { index, active, name: None, show_render }
}

pub fn scene_list_row_request(engine: &dyn SnapshotReads, list: &str, row: usize) -> Option<Action> {
    let change = match list {
        STEREO_VIEWS => view_change(*stereo_indices(&engine.scene_facts()?.render_views).get(row)?, true, None),
        RENDER_VIEWS => view_change(row, true, None),
        LINE_SETS => line_set_change(row, true, None),
        _ => return None,
    };

    Some(Action::Data(change))
}

fn check_row(scene: &SceneFacts, path: &str) -> Option<LiveProperty> {
    let (listed, index) = path
        .strip_prefix(VIEW_CHECK)
        .map(|index| (&scene.render_views, index))
        .or_else(|| path.strip_prefix(LINE_SET_CHECK).map(|index| (&scene.freestyle_line_sets, index)))?;
    let checked = *listed.checks.get(index.parse::<usize>().ok()?)?;

    Some(settable_row(ShownValue::Flag(checked), PropertyControl::Toggle))
}

pub fn scene_list_check_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if !path.starts_with(VIEW_CHECK) && !path.starts_with(LINE_SET_CHECK) {
        return None;
    }

    check_row(&engine.scene_facts()?, path)
}

pub fn scene_list_check_request(path: &str, shown: &ShownValue) -> Option<Action> {
    let ShownValue::Flag(checked) = shown else { return None };

    if let Some(index) = path.strip_prefix(VIEW_CHECK) {
        return Some(Action::Data(view_change(index.parse().ok()?, false, Some(*checked))));
    }

    let index = path.strip_prefix(LINE_SET_CHECK)?.parse().ok()?;

    Some(Action::Data(line_set_change(index, false, Some(*checked))))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_engine_session::part_lists::NamedRows;

    fn views() -> CheckedRows {
        CheckedRows {
            rows: NamedRows { names: ["extra", "left", "right"].map(str::to_owned).to_vec(), active: Some(2) },
            checks: vec![true, false, true],
        }
    }

    #[test]
    fn the_stereo_list_holds_only_the_two_eyes_and_keeps_their_own_checks() {
        let listed = checked_list(&views(), &stereo_indices(&views()), VIEW_CHECK);

        assert_eq!(listed.rows, ["left", "right"]);
        assert_eq!(listed.active, Some(1));
        assert_eq!(listed.checks, ["render_view_use.1", "render_view_use.2"]);
    }

    #[test]
    fn a_check_changes_one_view_and_leaves_the_active_one() {
        assert_eq!(
            scene_list_check_request("render_view_use.1", &ShownValue::Flag(true)),
            Some(Action::Data(view_change(1, false, Some(true))))
        );
        assert_eq!(
            scene_list_check_request("line_set_render.0", &ShownValue::Flag(false)),
            Some(Action::Data(line_set_change(0, false, Some(false))))
        );
        assert_eq!(scene_list_check_request("scene.name", &ShownValue::Flag(true)), None);
    }
}
