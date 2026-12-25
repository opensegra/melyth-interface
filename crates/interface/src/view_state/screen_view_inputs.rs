use melyth_operators::select_core::engine::engine_snapshot::SnapshotRevision;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScreenViewInputs {
    pub snapshot: SnapshotRevision,
    pub project_epoch: u64,
    pub shelf_view: u64,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ScreenViewStamp {
    read: Option<ScreenViewInputs>,
}

impl ScreenViewStamp {
    pub fn is_stale(&self, inputs: &ScreenViewInputs) -> bool {
        self.read.as_ref() != Some(inputs)
    }

    pub fn note_read(&mut self, inputs: ScreenViewInputs) {
        self.read = Some(inputs);
    }
}
