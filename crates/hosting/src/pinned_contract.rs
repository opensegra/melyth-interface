use melyth_engine_session::contract_schema_hash::CONTRACT_SCHEMA_HASH;

pub const PINNED_SCHEMA_HASH: u64 = 0x1a0d_69fe_e132_ceff;

const _: () = assert!(
    PINNED_SCHEMA_HASH == CONTRACT_SCHEMA_HASH,
    "the engine's contract is not the one this interface pins. Adopt the change, then pin its CONTRACT_SCHEMA_HASH"
);
