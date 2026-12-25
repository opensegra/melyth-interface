use std::ops::Range;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;

#[derive(Clone, Debug, Default, PartialEq)]
struct ShownRun {
    draws: Range<usize>,
    reads: Vec<FieldKey>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownReads {
    runs: Vec<ShownRun>,
}

impl ShownReads {
    pub fn record(&mut self, draws: Range<usize>, reads: &[DataKey]) {
        if draws.is_empty() || reads.is_empty() {
            return;
        }

        let mut keys: Vec<FieldKey> = reads.iter().copied().map(FieldKey::whole).collect();

        keys.sort_unstable();
        keys.dedup();
        self.runs.push(ShownRun { draws, reads: keys });
    }

    pub fn take(&mut self) -> ShownReads {
        std::mem::take(self)
    }

    pub fn is_empty(&self) -> bool {
        self.runs.is_empty()
    }

    pub fn run_holding(&self, drawn: usize) -> Option<usize> {
        let start = self.runs.partition_point(|run| run.draws.end <= drawn);

        self.runs[start..]
            .iter()
            .take_while(|run| run.draws.start <= drawn)
            .position(|run| run.draws.contains(&drawn))
            .map(|offset| start + offset)
    }

    pub fn reads_over(&self, draws: impl IntoIterator<Item = usize>) -> Vec<FieldKey> {
        let mut reads: Vec<FieldKey> = Vec::new();

        for drawn in draws {
            let start = self.runs.partition_point(|run| run.draws.end <= drawn);

            for run in self.runs[start..].iter().take_while(|run| run.draws.start <= drawn) {
                if run.draws.contains(&drawn) {
                    reads.extend_from_slice(&run.reads);
                }
            }
        }

        reads.sort_unstable();
        reads.dedup();

        reads
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tree::read_keys::{JOBS, PREFERENCES};

    #[test]
    fn a_draw_reads_the_keys_of_the_run_that_placed_it_and_no_other() {
        let mut shown = ShownReads::default();

        shown.record(0..2, &[JOBS]);
        shown.record(2..5, &[PREFERENCES]);

        assert_eq!(shown.reads_over([1]), vec![FieldKey::whole(JOBS)]);
        assert_eq!(shown.reads_over([3, 4]), vec![FieldKey::whole(PREFERENCES)]);
        assert!(shown.reads_over([5]).is_empty());
    }

    #[test]
    fn an_empty_run_or_a_run_with_no_keys_is_not_recorded() {
        let mut shown = ShownReads::default();

        shown.record(3..3, &[JOBS]);
        shown.record(0..2, &[]);

        assert!(shown.is_empty());
    }
}
