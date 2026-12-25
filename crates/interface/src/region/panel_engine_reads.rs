use crate::view_state::shown_changes::ShownChanges;
use melyth_action_values::data_keys::key_field::FieldKey;

#[derive(Clone, Debug, Default)]
enum ResolvedReads {
    #[default]
    Pending,
    EveryChange,
    Keys(Vec<FieldKey>),
}

#[derive(Clone, Debug, Default)]
pub struct PanelEngineReads {
    reads: ResolvedReads,
    read_through: Option<u64>,
}

impl PanelEngineReads {
    pub fn forget(&mut self) {
        self.reads = ResolvedReads::Pending;
        self.read_through = None;
    }

    pub fn adopt(&mut self, resolved: Option<Vec<FieldKey>>) {
        self.reads = match resolved {
            Some(mut reads) => {
                reads.sort_unstable();
                reads.dedup();

                ResolvedReads::Keys(reads)
            }
            None => ResolvedReads::EveryChange,
        };
    }

    pub fn reached_since(&self, changes: &ShownChanges) -> bool {
        let (ResolvedReads::Keys(reads), Some(read_through)) = (&self.reads, self.read_through) else { return true };
        let Some(changed) = changes.keys_since(read_through) else { return true };

        changed.iter().any(|written| reads.iter().any(|read| read.reaches(*written)))
    }

    pub fn note_read_through(&mut self, latest: u64) {
        self.read_through = Some(latest);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::data_keys::DataKey;
    use melyth_action_values::data_keys::data_field::DataField;

    #[test]
    fn panels_reread_only_when_a_written_key_reaches_what_they_read() {
        let mut reads = PanelEngineReads::default();
        let mut changes = ShownChanges::default();

        reads.adopt(Some(vec![FieldKey::whole(DataKey::of(4, DataField::Modifiers))]));
        reads.note_read_through(changes.latest());
        changes.deliver(vec![DataKey::of(4, DataField::Name)]);

        assert!(!reads.reached_since(&changes));

        changes.deliver(vec![DataKey::of(4, DataField::Modifiers)]);

        assert!(reads.reached_since(&changes));
    }
}
