use std::collections::HashMap;
use std::sync::LazyLock;

const PRESET_LISTS: &str = include_str!("../../data/interface/panels/preset_lists.tsv");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BundledPreset {
    pub key: &'static str,
    pub name: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PresetList {
    pub title: &'static str,
    pub presets: Vec<BundledPreset>,
}

static LISTS: LazyLock<HashMap<&'static str, PresetList>> = LazyLock::new(|| {
    let mut lists: HashMap<&'static str, PresetList> = HashMap::new();

    for line in PRESET_LISTS.lines() {
        let columns: Vec<&'static str> = line.split('\t').collect();
        let [panel, title, key, name] = columns[..] else { continue };
        let list = lists.entry(panel).or_insert_with(|| PresetList { title, presets: Vec::new() });

        if !key.is_empty() {
            list.presets.push(BundledPreset { key, name });
        }
    }

    lists
});

pub fn preset_list_of(panel: &str) -> Option<&'static PresetList> {
    LISTS.get(panel)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_key_names_the_panel_that_lists_it() {
        for (panel, list) in LISTS.iter() {
            let prefix = format!("preset.{panel}.");

            assert!(list.presets.iter().all(|preset| preset.key.starts_with(&prefix)), "{panel}");
        }
    }

    #[test]
    fn frame_rates_are_listed_by_number_and_custom_comes_last() {
        let list = preset_list_of("RENDER_MT_framerate_presets");
        let names: Vec<&str> =
            list.map(|list| list.presets.iter().map(|preset| preset.name).collect()).unwrap_or_default();

        assert_eq!(names.first(), Some(&"6"));
        assert_eq!(names.last(), Some(&"Custom"));
    }

    #[test]
    fn node_colours_have_a_list_without_bundled_presets() {
        assert!(preset_list_of("NODE_PT_node_color_presets").is_some_and(|list| list.presets.is_empty()));
    }
}
