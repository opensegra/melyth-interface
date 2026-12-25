use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutlinerOwnSelection {
    pub uses_sync_select: bool,
    pub objects: BTreeSet<u64>,
    pub collections: BTreeSet<u64>,
    pub active_object: Option<u64>,
    pub active_collection: Option<u64>,
}
