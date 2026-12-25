use std::sync::Arc;

use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::screen::part_region::PartRegion;

pub type ReadOfSnapshot = Arc<dyn Fn(&EngineSnapshot, &mut dyn PartRegion) + Send + Sync>;

#[derive(Clone)]
pub struct SnapshotRead {
    kind: &'static str,
    engine: Arc<EngineSnapshot>,
    read: ReadOfSnapshot,
}

impl SnapshotRead {
    pub fn new(
        kind: &'static str,
        engine: Arc<EngineSnapshot>,
        read: impl Fn(&EngineSnapshot, &mut dyn PartRegion) + Send + Sync + 'static,
    ) -> SnapshotRead {
        SnapshotRead { kind, engine, read: Arc::new(read) }
    }

    pub fn apply_to(&self, region: &mut dyn PartRegion) {
        (self.read)(&self.engine, region);
    }
}

#[derive(Clone, Default)]
pub struct PendingReads {
    reads: Vec<SnapshotRead>,
    sent: usize,
}

impl PendingReads {
    pub fn is_empty(&self) -> bool {
        self.reads.is_empty()
    }

    pub fn queue(&mut self, read: SnapshotRead) {
        if let Some(index) = self.reads.iter().position(|held| held.kind == read.kind) {
            self.reads.remove(index);

            if index < self.sent {
                self.sent -= 1;
            }
        }

        self.reads.push(read);
    }

    pub fn sent_with_ask(&mut self) -> Vec<SnapshotRead> {
        self.sent = self.reads.len();

        self.reads.clone()
    }

    pub fn adopted(&mut self) {
        self.reads.drain(..self.sent.min(self.reads.len()));
        self.sent = 0;
    }

    pub fn discarded(&mut self) {
        self.sent = 0;
    }
}
