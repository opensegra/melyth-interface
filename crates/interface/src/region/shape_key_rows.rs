use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::import::shape_key_owner::ShapeKeyOwner;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::region::path_key_quoting::quoted;

fn data_block_key_of(owner: ShapeKeyOwner) -> DataBlockKey {
    match owner {
        ShapeKeyOwner::Mesh(mesh) => DataBlockKey { kind: DataBlockKind::Mesh, id: mesh.0 },
        ShapeKeyOwner::Curve(curve) => DataBlockKey { kind: DataBlockKind::Curve, id: curve.0 },
        ShapeKeyOwner::Lattice(lattice) => DataBlockKey { kind: DataBlockKind::Lattice, id: lattice.0 },
    }
}

pub fn vertex_group_names(engine: &dyn SnapshotReads, part: PartId) -> Vec<String> {
    engine.part_lists(part).vertex_groups.map(|groups| groups.names).unwrap_or_default()
}

pub fn shape_key_owner_roots(engine: &dyn SnapshotReads, part: PartId) -> Vec<(&'static str, String)> {
    let Some((owner, keys)) = engine.part_shape_keys(part) else { return Vec::new() };
    let Some(name) = engine.data_block_name(data_block_key_of(owner)) else { return Vec::new() };
    let root = format!("shape_keys[\"{}\"]", quoted(&name));
    let active =
        keys.keys.get(keys.active).map(|key| ("ShapeKey", format!("{root}.key_blocks[\"{}\"]", quoted(&key.name))));

    active.into_iter().chain([("Key", root)]).collect()
}
