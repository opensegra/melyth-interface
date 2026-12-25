use melyth_action_values::assets::library::data::block_key::DataBlockKey;
use melyth_action_values::document::part::id::PartId;
use melyth_operators::editing_scene_core::outliner_view_facts::OutlinerViewFactsEngine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

pub fn object_data_block(engine: &(impl EngineReads + ?Sized), object: PartId) -> Option<DataBlockKey> {
    let facts = engine.outliner_facts();
    let listed = facts.object(object)?.data.as_ref()?.listed();

    Some(DataBlockKey { kind: listed.kind.data_block_kind(), id: listed.id })
}
