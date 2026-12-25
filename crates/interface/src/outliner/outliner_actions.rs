use melyth_action_values::assets::library::data::block_key::DataBlockKey;
use melyth_action_values::document::part::id::PartId;
use melyth_engine_session::snapshot_reads::SnapshotReads;

pub fn object_data_block(engine: &(impl SnapshotReads + ?Sized), object: PartId) -> Option<DataBlockKey> {
    let facts = engine.outliner_facts();
    let listed = facts.object(object)?.data.as_ref()?.listed();

    Some(DataBlockKey { kind: listed.kind.data_block_kind(), id: listed.id })
}
