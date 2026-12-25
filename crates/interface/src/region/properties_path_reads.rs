use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::field_member::FieldMember;

use crate::tree::read_keys::reads_of_every_field;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct PathReader {
    member: FieldMember,
    path_index: u32,
}

#[derive(Clone, Debug, Default)]
pub struct PathReads {
    paths: Vec<String>,
    index_of_path: HashMap<String, u32>,
    keys_of_path: Vec<Vec<FieldKey>>,
    readers_of_key: HashMap<DataKey, Vec<PathReader>>,
    unresolved: Vec<u32>,
    resolved: bool,
    revision: u64,
}

impl PathReads {
    pub fn needs_resolving_for(&self, paths: &[String]) -> bool {
        !self.resolved || self.paths != paths
    }

    pub fn forget(&mut self) {
        self.resolved = false;
    }

    pub fn adopt(&mut self, resolved: Vec<(String, Vec<FieldKey>)>) {
        self.paths.clear();
        self.index_of_path.clear();
        self.keys_of_path.clear();
        self.readers_of_key.clear();
        self.unresolved.clear();

        for (index, (path, keys)) in resolved.into_iter().enumerate() {
            let path_index = u32::try_from(index).unwrap_or(u32::MAX);

            if keys.is_empty() {
                self.unresolved.push(path_index);
            }

            for key in &keys {
                self.readers_of_key.entry(key.key).or_default().push(PathReader { member: key.member, path_index });
            }

            self.index_of_path.insert(path.clone(), path_index);
            self.paths.push(path);
            self.keys_of_path.push(keys);
        }

        self.resolved = true;
        self.revision += 1;
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn keys_of(&self, path: &str) -> Vec<FieldKey> {
        let Some(keys) = self.index_of_path.get(path).and_then(|index| self.keys_of_path.get(*index as usize)) else {
            return Vec::new();
        };

        if keys.is_empty() {
            return reads_of_every_field().into_iter().map(FieldKey::whole).collect();
        }

        keys.clone()
    }

    pub fn paths_reached_by(&self, changed: &[FieldKey]) -> Vec<String> {
        let mut reached: BTreeSet<u32> = self.unresolved.iter().copied().collect();

        for written in changed {
            let Some(readers) = self.readers_of_key.get(&written.key) else { continue };

            reached.extend(
                readers.iter().filter(|reader| reader.member.overlaps(written.member)).map(|reader| reader.path_index),
            );
        }

        reached.into_iter().filter_map(|index| self.paths.get(index as usize).cloned()).collect()
    }
}
