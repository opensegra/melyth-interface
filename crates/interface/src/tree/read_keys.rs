use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::data_owner::{
    ACTIVE_SCENE_OWNER, HISTORY_OWNER, INTERFACE_OWNER, JOBS_OWNER, LOCAL_OWNERS_START, PREFERENCES_OWNER,
    PRODUCTION_OWNER, PROJECT_OWNER, VIEW_OWNER, WORKSPACES_OWNER,
};

pub const ANY_BLOCK_OWNER: u64 = LOCAL_OWNERS_START - 1;
pub const ANY_OWNER: u64 = LOCAL_OWNERS_START - 2;
const NAMED_OWNERS_START: u64 = PRODUCTION_OWNER;

pub const fn any_block(field: DataField) -> DataKey {
    DataKey::of(ANY_BLOCK_OWNER, field)
}

pub const fn any_owner(field: DataField) -> DataKey {
    DataKey::of(ANY_OWNER, field)
}

fn is_block_key(key: DataKey) -> bool {
    key.owner_id < ANY_OWNER
}

pub fn is_local_key(key: DataKey) -> bool {
    (LOCAL_OWNERS_START..NAMED_OWNERS_START).contains(&key.owner_id)
}

pub fn read_matches(read: DataKey, changed: DataKey) -> bool {
    if read.field != changed.field {
        return false;
    }

    match read.owner_id {
        ANY_OWNER => !is_local_key(changed),
        ANY_BLOCK_OWNER => is_block_key(changed),
        owner => owner == changed.owner_id,
    }
}

pub fn reads_reaching(changed: DataKey) -> [DataKey; 3] {
    if is_local_key(changed) {
        return [changed; 3];
    }

    let field_number = changed.field;
    let block_read = match is_block_key(changed) {
        true => DataKey { owner_id: ANY_BLOCK_OWNER, field: field_number },
        false => changed,
    };

    [changed, block_read, DataKey { owner_id: ANY_OWNER, field: field_number }]
}

pub const INTERFACE_STATE: DataKey = DataKey::of(INTERFACE_OWNER, DataField::Interface);
pub const VIEW_STATE: DataKey = DataKey::of(VIEW_OWNER, DataField::ViewState);
pub const PREFERENCES: DataKey = DataKey::of(PREFERENCES_OWNER, DataField::Preferences);
pub const PROJECT_MODE: DataKey = DataKey::of(PROJECT_OWNER, DataField::Mode);
pub const ACTIVE_OBJECT: DataKey = DataKey::of(ACTIVE_SCENE_OWNER, DataField::Active);
pub const SCENE_SELECTION: DataKey = DataKey::of(ACTIVE_SCENE_OWNER, DataField::Selection);
pub const TOOL_SETTINGS: DataKey = DataKey::of(PROJECT_OWNER, DataField::ToolSettings);
pub const PAINT_MODES: DataKey = DataKey::of(PROJECT_OWNER, DataField::PaintModes);
pub const SCENE_FRAME: DataKey = DataKey::of(ACTIVE_SCENE_OWNER, DataField::Frame);
pub const SCENE_TIMING: DataKey = DataKey::of(ACTIVE_SCENE_OWNER, DataField::Timing);
pub const UNDO_HISTORY: DataKey = DataKey::of(HISTORY_OWNER, DataField::UndoHistory);
pub const JOBS: DataKey = DataKey::of(JOBS_OWNER, DataField::Jobs);
pub const HINTS: DataKey = DataKey::of(INTERFACE_OWNER, DataField::Hints);
pub const WORKSPACES: DataKey = DataKey::of(WORKSPACES_OWNER, DataField::Workspaces);
pub const ACTIVE_WORKSPACE: DataKey = DataKey::of(WORKSPACES_OWNER, DataField::ActiveWorkspace);

pub const EDITOR_CHOICE_READS: [DataKey; 1] = [INTERFACE_STATE];
pub const MODE_READS: [DataKey; 3] = [PROJECT_MODE, ACTIVE_OBJECT, INTERFACE_STATE];
pub const TOOL_READS: [DataKey; 5] = [PROJECT_MODE, ACTIVE_OBJECT, TOOL_SETTINGS, PAINT_MODES, INTERFACE_STATE];
pub const VIEW_READS: [DataKey; 2] = [VIEW_STATE, INTERFACE_STATE];
pub const FRAME_READS: [DataKey; 3] = [SCENE_FRAME, SCENE_TIMING, INTERFACE_STATE];
pub const LOG_READS: [DataKey; 4] = [UNDO_HISTORY, JOBS, HINTS, INTERFACE_STATE];
pub const WORKSPACE_READS: [DataKey; 3] = [WORKSPACES, ACTIVE_WORKSPACE, INTERFACE_STATE];
pub const PREFERENCES_READS: [DataKey; 2] = [PREFERENCES, INTERFACE_STATE];

pub const SELECTION_FIELDS: [DataField; 2] = [DataField::Selection, DataField::Active];

pub const OBJECT_FIELDS: [DataField; 16] = [
    DataField::Exists,
    DataField::Name,
    DataField::Selection,
    DataField::Active,
    DataField::Parent,
    DataField::Hidden,
    DataField::Transform,
    DataField::Rotation,
    DataField::DeltaTransform,
    DataField::TransformLocks,
    DataField::Origin,
    DataField::Mode,
    DataField::ObjectData,
    DataField::Modifiers,
    DataField::Constraints,
    DataField::Display,
];

pub const GEOMETRY_FIELDS: [DataField; 10] = [
    DataField::Mesh,
    DataField::PointPositions,
    DataField::VertexMasks,
    DataField::Shape,
    DataField::Sculpt,
    DataField::TextureMesh,
    DataField::Volume,
    DataField::RestPosition,
    DataField::Source,
    DataField::DataTransform,
];

pub const OUTLINER_FIELDS: [DataField; 41] = [
    DataField::Exists,
    DataField::Name,
    DataField::Contents,
    DataField::Selection,
    DataField::Active,
    DataField::Order,
    DataField::Parent,
    DataField::ParentRelation,
    DataField::Hidden,
    DataField::Unselectable,
    DataField::DisabledInViewports,
    DataField::DisabledInRenders,
    DataField::Holdout,
    DataField::IndirectOnly,
    DataField::Excluded,
    DataField::Locked,
    DataField::ObjectData,
    DataField::Modifiers,
    DataField::Constraints,
    DataField::Pose,
    DataField::Skeleton,
    DataField::MaterialSlots,
    DataField::Materials,
    DataField::Collections,
    DataField::Objects,
    DataField::FakeUser,
    DataField::Asset,
    DataField::ColorTag,
    DataField::Mode,
    DataField::Libraries,
    DataField::Scenes,
    DataField::ActiveScene,
    DataField::ViewLayers,
    DataField::ActiveViewLayer,
    DataField::ActiveCollection,
    DataField::CollectionSelection,
    DataField::SceneCollectionObjects,
    DataField::StoredSceneObjects,
    DataField::ShaderEffects,
    DataField::Physics,
    DataField::Timing,
];

pub const ANIMATION_FIELDS: [DataField; 9] = [
    DataField::CustomProperties,
    DataField::Pose,
    DataField::Transform,
    DataField::Rotation,
    DataField::Contents,
    DataField::Name,
    DataField::Hidden,
    DataField::MotionPath,
    DataField::MotionPathSettings,
];

pub const NODE_FIELDS: [DataField; 9] = [
    DataField::CustomProperties,
    DataField::Contents,
    DataField::Materials,
    DataField::MaterialSlots,
    DataField::Modifiers,
    DataField::Name,
    DataField::Exists,
    DataField::CompositingNodes,
    DataField::TextureNodeGroups,
];

pub const IMAGE_FIELDS: [DataField; 9] = [
    DataField::Contents,
    DataField::Source,
    DataField::Name,
    DataField::Exists,
    DataField::Preview,
    DataField::File,
    DataField::Mesh,
    DataField::TextureMesh,
    DataField::MaskEditing,
];

pub const ASSET_FIELDS: [DataField; 7] = [
    DataField::Asset,
    DataField::Name,
    DataField::Exists,
    DataField::Preview,
    DataField::FakeUser,
    DataField::Libraries,
    DataField::File,
];

pub const MEDIA_FIELDS: [DataField; 8] = [
    DataField::SequenceEditor,
    DataField::Frame,
    DataField::Timing,
    DataField::RenderViews,
    DataField::Render,
    DataField::MovieClips,
    DataField::ActiveClip,
    DataField::MaskEditing,
];

pub const REFERENCE_FIELDS: [DataField; 7] = [
    DataField::Contents,
    DataField::Source,
    DataField::Name,
    DataField::Exists,
    DataField::Skeleton,
    DataField::Pose,
    DataField::Placement,
];

pub const TEXT_FIELDS: [DataField; 3] = [DataField::Contents, DataField::Name, DataField::Exists];

pub fn reads_of_fields(fields: &[DataField], with: &[DataKey]) -> Vec<DataKey> {
    let mut reads: Vec<DataKey> = fields.iter().map(|field| any_owner(*field)).collect();

    reads.extend_from_slice(with);
    reads.sort_unstable();
    reads.dedup();

    reads
}

pub fn reads_of_every_field() -> Vec<DataKey> {
    DataField::ALL_CASES.iter().map(|field| any_owner(*field)).collect()
}

pub fn joined_reads(sets: &[&[DataKey]]) -> Vec<DataKey> {
    let mut reads: Vec<DataKey> = sets.iter().flat_map(|set| set.iter().copied()).collect();

    reads.sort_unstable();
    reads.dedup();

    reads
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wildcard_read_of_a_data_field_reaches_no_local_owner() {
        let local = DataKey::of(LOCAL_OWNERS_START + 1, DataField::Transform);
        let block = DataKey::of(7, DataField::Transform);

        assert!(!read_matches(any_owner(DataField::Transform), local));
        assert!(!read_matches(any_block(DataField::Transform), local));
        assert!(read_matches(local, local));
        assert!(read_matches(any_owner(DataField::Transform), block));
        assert!(read_matches(any_owner(DataField::Mode), PROJECT_MODE));
        assert_eq!(reads_reaching(local), [local; 3]);
        assert!(reads_reaching(block).contains(&any_owner(DataField::Transform)));
        assert!(!is_local_key(PROJECT_MODE) && !is_local_key(VIEW_STATE) && !is_local_key(block));
    }
}
