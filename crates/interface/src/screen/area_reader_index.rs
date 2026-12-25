use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;

use crate::screen::screen_area::ScreenArea;
use crate::screen::window_tree::WindowTree;
use crate::tree::read_keys::reads_reaching;

#[derive(Debug)]
pub struct AreaReaders {
    by_region_key: HashMap<DataKey, Vec<i64>>,
    unread: BTreeSet<i64>,
    stale: bool,
}

impl Default for AreaReaders {
    fn default() -> Self {
        AreaReaders { by_region_key: HashMap::new(), unread: BTreeSet::new(), stale: true }
    }
}

impl AreaReaders {
    pub fn of_areas<'area>(areas: impl Iterator<Item = &'area ScreenArea>) -> AreaReaders {
        let mut by_region_key: HashMap<DataKey, Vec<i64>> = HashMap::new();
        let mut unread = BTreeSet::new();

        for area in areas {
            if area.read_revision.is_none() || !area.widget_tree().is_built() {
                unread.insert(area.id);
            }

            for read in area.widget_tree().region_reads() {
                let readers = by_region_key.entry(*read).or_default();

                if readers.last() != Some(&area.id) {
                    readers.push(area.id);
                }
            }
        }

        AreaReaders { by_region_key, unread, stale: false }
    }

    pub fn is_stale(&self) -> bool {
        self.stale
    }

    pub fn mark_stale(&mut self) {
        self.stale = true;
    }

    pub fn mark_read(&mut self, area_id: i64) {
        self.unread.remove(&area_id);
    }

    pub fn areas_reached_by<Key: Into<DataKey> + Copy>(&self, changed: &[Key], window: &WindowTree) -> BTreeSet<i64> {
        let changed: Vec<DataKey> = changed.iter().map(|key| (*key).into()).collect();
        let mut reached: BTreeSet<i64> = self.unread.clone();

        reached.extend(window.areas_reading(&changed));

        for key in &changed {
            for read in reads_reaching(*key) {
                if let Some(areas) = self.by_region_key.get(&read) {
                    reached.extend(areas.iter().copied());
                }
            }
        }

        reached
    }
}
