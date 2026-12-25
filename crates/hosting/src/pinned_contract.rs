use melyth_engine_session::contract_schema_hash::CONTRACT_SCHEMA_HASH;

pub const PINNED_SCHEMA_HASH: u64 = 0xe285_746c_96d9_6cb5;

const _: () = assert!(
    PINNED_SCHEMA_HASH == CONTRACT_SCHEMA_HASH,
    "the engine's contract is not the one this interface pins. Adopt the change, then pin its CONTRACT_SCHEMA_HASH"
);
