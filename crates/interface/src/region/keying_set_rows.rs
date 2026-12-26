use melyth_action_values::animation_core_values::keying_set_operations::KeyingSetOperation;
use melyth_action_values::rigging::anim_data_scene_timing::SceneTiming;
use melyth_action_values::rigging::driver::keying_set::{ActiveKeyingSet, KeyingSet};
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::properties_content::ListContent;
use crate::region::live_property::LiveProperty;

pub const KEYING_SETS: &str = "keying_sets";
pub const KEYING_SET_PATHS: &str = "paths";
pub const ACTIVE_SCENE_SET_PATH: &str = "scene.keying_sets.active";
const ACTIVE_SET_PATH_PATH: &str = "scene.keying_sets.active.paths.active";

fn active_set_index(timing: &SceneTiming) -> Option<usize> {
    match timing.active_keying_set {
        ActiveKeyingSet::Scene(index) if index < timing.keying_sets.len() => Some(index),
        _ => None,
    }
}

fn active_set(timing: &SceneTiming) -> Option<&KeyingSet> {
    timing.keying_sets.get(active_set_index(timing)?)
}

fn active_path_index(set: &KeyingSet) -> Option<usize> {
    set.active_path.filter(|index| *index < set.paths.len())
}

fn row_list(rows: Vec<String>, active: Option<usize>) -> ListContent {
    ListContent { rows, active, arrival: None, checks: Vec::new(), icons: Vec::new() }
}

pub fn keying_set_lists_of(timing: &SceneTiming) -> Vec<(String, ListContent)> {
    let sets = timing.keying_sets.iter().map(|set| set.name.clone()).collect();
    let mut lists = vec![(KEYING_SETS.to_owned(), row_list(sets, active_set_index(timing)))];

    if let Some(set) = active_set(timing) {
        let paths = set.paths.iter().map(|path| path.path.clone()).collect();

        lists.push((KEYING_SET_PATHS.to_owned(), row_list(paths, active_path_index(set))));
    }

    lists
}

fn edit(operation: KeyingSetOperation) -> Action {
    Action::Animation(AnimationAction::EditKeyingSets { operation })
}

fn chosen_row(timing: &SceneTiming, list: &str, row: usize) -> Option<KeyingSetOperation> {
    match list {
        KEYING_SETS if row < timing.keying_sets.len() => {
            Some(KeyingSetOperation::SetActive { active: ActiveKeyingSet::Scene(row) })
        }
        KEYING_SET_PATHS if row < active_set(timing)?.paths.len() => {
            Some(KeyingSetOperation::SetActivePath { path_index: row })
        }
        _ => None,
    }
}

pub fn keying_set_row_request(engine: &dyn SnapshotReads, list: &str, row: usize) -> Option<Action> {
    chosen_row(engine.scene_timing()?, list, row).map(edit)
}

fn renamed_set(timing: &SceneTiming, index: usize, name: &str) -> Option<KeyingSetOperation> {
    let set = timing.keying_sets.get(index).filter(|_| active_set_index(timing) == Some(index))?;

    Some(KeyingSetOperation::Set { name: name.to_owned(), description: set.description.clone(), flags: set.flags })
}

pub fn keying_set_rename(engine: &dyn SnapshotReads, list: &str, index: usize, name: &str) -> Option<Action> {
    if list != KEYING_SETS {
        return None;
    }

    renamed_set(engine.scene_timing()?, index, name).map(edit)
}

fn presence(shown: bool) -> LiveProperty {
    LiveProperty {
        value: ShownValue::Flag(shown),
        control: Some(PropertyControl::Toggle),
        settable: false,
        arrives: None,
    }
}

pub fn keying_set_presence(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if path != ACTIVE_SET_PATH_PATH {
        return None;
    }

    Some(presence(active_set(engine.scene_timing()?).and_then(active_path_index).is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::content_panels::panels_with_content;
    use crate::panels::properties_content::PropertiesContent;
    use crate::region::melyth_region_scene_tab_roots::scene_tab_owner_roots;
    use crate::region::tab_layout::property_paths_of;
    use melyth_action_values::rigging::driver::keying_set::{
        KeyingFlags, KeyingSetGrouping, KeyingSetPath, object_type,
    };

    fn set_path(path: &str) -> KeyingSetPath {
        KeyingSetPath {
            id_type: object_type(),
            owner: None,
            path: path.to_owned(),
            index: None,
            grouping: KeyingSetGrouping::default(),
            group: String::new(),
            flags: KeyingFlags::default(),
        }
    }

    fn set(name: &str, paths: &[&str], active_path: Option<usize>) -> KeyingSet {
        KeyingSet {
            name: name.to_owned(),
            description: String::new(),
            paths: paths.iter().map(|path| set_path(path)).collect(),
            flags: KeyingFlags::default(),
            active_path,
        }
    }

    fn timing(active: ActiveKeyingSet) -> SceneTiming {
        SceneTiming {
            keying_sets: vec![set("Walk", &[], None), set("Face", &["location", "scale"], Some(1))],
            active_keying_set: active,
            ..SceneTiming::default()
        }
    }

    #[test]
    fn the_lists_show_every_set_and_the_paths_of_the_active_one() {
        let lists = keying_set_lists_of(&timing(ActiveKeyingSet::Scene(1)));

        assert_eq!(lists[0].0, KEYING_SETS);
        assert_eq!(lists[0].1.rows, ["Walk", "Face"]);
        assert_eq!(lists[0].1.active, Some(1));
        assert_eq!(lists[1].0, KEYING_SET_PATHS);
        assert_eq!(lists[1].1.rows, ["location", "scale"]);
        assert_eq!(lists[1].1.active, Some(1));
    }

    #[test]
    fn no_active_set_shows_no_paths() {
        let lists = keying_set_lists_of(&timing(ActiveKeyingSet::None));

        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].1.active, None);
    }

    #[test]
    fn a_row_press_chooses_the_set_or_the_path() {
        let shown = timing(ActiveKeyingSet::Scene(1));

        assert_eq!(
            chosen_row(&shown, KEYING_SETS, 0),
            Some(KeyingSetOperation::SetActive { active: ActiveKeyingSet::Scene(0) })
        );
        assert_eq!(chosen_row(&shown, KEYING_SET_PATHS, 0), Some(KeyingSetOperation::SetActivePath { path_index: 0 }));
        assert_eq!(chosen_row(&shown, KEYING_SET_PATHS, 2), None);
        assert_eq!(chosen_row(&shown, "linesets", 0), None);
    }

    #[test]
    fn only_the_active_set_is_renamed_and_keeps_its_flags() {
        let shown = timing(ActiveKeyingSet::Scene(1));

        assert!(renamed_set(&shown, 0, "Run").is_none());
        assert!(matches!(
            renamed_set(&shown, 1, "Run"),
            Some(KeyingSetOperation::Set { name, .. }) if name == "Run"
        ));
    }

    #[test]
    fn the_scene_tab_reads_the_active_set_its_path_and_the_preferences() {
        let content = PropertiesContent { owner_roots: scene_tab_owner_roots(None), ..PropertiesContent::default() };
        let paths = property_paths_of(&panels_with_content("scene", &content));

        for path in [
            "scene.keying_sets.active.bl_description",
            "scene.keying_sets.active.use_insertkey_needed",
            "scene.keying_sets.active.paths.active",
            "scene.keying_sets.active.paths.active.data_path",
            "scene.keying_sets.active.paths.active.id",
            "scene.keying_sets.active.paths.active.id_type",
            "Preferences.edit.use_visual_keying",
        ] {
            assert!(paths.iter().any(|shown| shown == path), "{path}");
        }
    }
}
