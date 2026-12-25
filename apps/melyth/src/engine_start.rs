use melyth_application::engine_connection::{accept_contract_schema, connect_application_engine};
use melyth_application::engine_host::started_engine_host;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::interface_orchestrator::operator_calls::prepare_operators;
use melyth_hosting::pinned_contract::PINNED_SCHEMA_HASH;
use melyth_interface::operations::operator_routes::OperatorHost;

pub fn started_melyth_engine(physical_memory_bytes: u64) -> Result<MelythEngine, EngineSessionError> {
    accept_contract_schema(PINNED_SCHEMA_HASH)?;
    connect_application_engine()?;
    prepare_operators(OperatorHost::Melyth);

    Ok(MelythEngine::started(started_engine_host(physical_memory_bytes)))
}

pub fn connected_melyth_engine() -> Result<MelythEngine, EngineSessionError> {
    accept_contract_schema(PINNED_SCHEMA_HASH)?;
    connect_application_engine()?;

    Ok(MelythEngine::started(started_engine_host(0)))
}
