use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::operator_connection::OperatorId;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::menu_list_spec::MenuRow;

const TITLE_SEPARATOR: &str = " / ";
const LISTED_AT_MOST: usize = 10;
const SEQUENCER_MENU_PREFIX: &str = "SEQUENCER_";
const BACKDROP_ZOOM_OUT: &str = "node.backimage_zoom.factor_0.8333333";
const STRIP_MIRROR_MENU: &str = "SEQUENCER_MT_strip_mirror";

const STRIP_MIRRORS: [(&str, &str); 4] = [
    ("transform.mirror.constraint_axis_0", "X Global"),
    ("transform.mirror.constraint_axis_1", "Y Global"),
    ("transform.mirror.constraint_axis_0.local", "X Local"),
    ("transform.mirror.constraint_axis_1.local", "Y Local"),
];

fn shows_first_title(menu: Option<&str>, key: &str, engine: &dyn SnapshotReads) -> Option<bool> {
    let shows_first = match OperatorId::from_idname(key)? {
        OperatorId::ANIM_SCENE_RANGE_FRAME => {
            let sequences = menu.is_some_and(|menu| menu.starts_with(SEQUENCER_MENU_PREFIX));
            let timing = if sequences { engine.sequencer_timing() } else { engine.scene_timing() };

            timing.is_some_and(|timing| timing.use_preview_range)
        }
        OperatorId::MARKER_MAKE_LINKS_SCENE | OperatorId::SEQUENCER_CHANGE_SCENE => {
            engine.data_block_rows(DataBlockKind::Scene).len() > LISTED_AT_MOST
        }
        OperatorId::SEQUENCER_MOVIECLIP_STRIP_ADD => engine.movie_clip_names().len() > LISTED_AT_MOST,
        OperatorId::SEQUENCER_MASK_STRIP_ADD => engine.masks().len() > LISTED_AT_MOST,
        OperatorId::NODE_BACKIMAGE_ZOOM | OperatorId::TRANSFORM_MIRROR => true,
        OperatorId::WM_SAVE_USERPREF | OperatorId::WM_READ_FACTORY_USERPREF => false,
        _ => return None,
    };

    Some(shows_first)
}

fn session_row(key: &str, label: &str) -> MenuRow {
    MenuRow {
        key: key.to_owned(),
        label: label.to_owned(),
        operation: PressedOperation::parsed(key).map(ChoiceMenuOperation::Session),
        ..MenuRow::default()
    }
}

fn rows_after(menu: Option<&str>, key: &str, second_title: &str) -> Vec<MenuRow> {
    match OperatorId::from_idname(key) {
        Some(OperatorId::NODE_BACKIMAGE_ZOOM) => vec![session_row(BACKDROP_ZOOM_OUT, second_title)],
        Some(OperatorId::TRANSFORM_MIRROR) if menu == Some(STRIP_MIRROR_MENU) => STRIP_MIRRORS
            .into_iter()
            .enumerate()
            .map(|(index, (key, label))| MenuRow { starts_group: index % 2 == 0, ..session_row(key, label) })
            .collect(),
        _ => Vec::new(),
    }
}

pub fn choose_row_titles(menu: Option<&str>, rows: &mut Vec<MenuRow>, engine: &dyn SnapshotReads) {
    let mut titled: Vec<MenuRow> = Vec::with_capacity(rows.len());

    for mut row in std::mem::take(rows) {
        let submenu = row.key.clone();

        choose_row_titles(Some(&submenu), &mut row.submenu, engine);

        let chosen = row.label.split_once(TITLE_SEPARATOR).zip(shows_first_title(menu, &row.key, engine));
        let Some(((first, second), shows_first)) = chosen else {
            titled.push(row);

            continue;
        };

        let added = rows_after(menu, &row.key, second);
        let label = if shows_first { first } else { second };

        row.label = label.to_owned();

        titled.push(row);
        titled.extend(added);
    }

    *rows = titled;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_strip_mirror_menu_adds_the_four_direct_mirrors_in_two_groups() {
        let rows = rows_after(Some(STRIP_MIRROR_MENU), OperatorId::TRANSFORM_MIRROR.idname(), "Mirror");

        assert_eq!(
            rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(),
            ["X Global", "Y Global", "X Local", "Y Local"]
        );
        assert_eq!(rows.iter().map(|row| row.starts_group).collect::<Vec<_>>(), [true, false, true, false]);
        assert!(rows.iter().all(|row| row.operation.is_some()));
    }

    #[test]
    fn the_backdrop_zoom_has_a_row_for_each_way() {
        let rows = rows_after(Some("NODE_MT_view"), OperatorId::NODE_BACKIMAGE_ZOOM.idname(), "Backdrop Zoom Out");

        assert_eq!(rows.len(), 1);
        assert_eq!((rows[0].key.as_str(), rows[0].label.as_str()), (BACKDROP_ZOOM_OUT, "Backdrop Zoom Out"));
    }
}
