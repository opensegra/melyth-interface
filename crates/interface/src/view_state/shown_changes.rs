use std::collections::VecDeque;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::data_keys::data_owner::INTERFACE_OWNER;

const KEPT_CHANGES: usize = 4096;

#[derive(Clone, Debug, Default)]
pub struct ShownChanges {
    delivered_through: u64,
    forgotten_through: u64,
    recent: VecDeque<(u64, FieldKey)>,
}

impl ShownChanges {
    pub fn deliver<Key: Into<FieldKey>>(&mut self, published: Vec<Key>) -> bool {
        let delivered = !published.is_empty();

        for key in published.into_iter().map(Into::into) {
            self.delivered_through += 1;
            self.recent.push_back((self.delivered_through, key));

            if self.recent.len() > KEPT_CHANGES
                && let Some((number, _)) = self.recent.pop_front()
            {
                self.forgotten_through = number;
            }
        }

        delivered
    }

    pub fn latest(&self) -> u64 {
        self.delivered_through
    }

    pub fn keys_since(&self, read_through: u64) -> Option<Vec<FieldKey>> {
        if read_through < self.forgotten_through {
            return None;
        }

        let mut keys: Vec<FieldKey> =
            self.recent.iter().rev().take_while(|(number, _)| *number > read_through).map(|(_, key)| *key).collect();

        keys.sort_unstable();
        keys.dedup();

        Some(keys)
    }

    pub fn reaches_reader(&self, read_through: Option<u64>, reads: impl Fn(FieldKey) -> bool) -> bool {
        let Some(read_through) = read_through else { return true };

        if read_through < self.forgotten_through {
            return true;
        }

        self.recent.iter().rev().take_while(|(number, _)| *number > read_through).any(|(_, key)| reads(*key))
    }
}

pub fn interface_change_key() -> DataKey {
    DataKey::of(INTERFACE_OWNER, DataField::Interface)
}
