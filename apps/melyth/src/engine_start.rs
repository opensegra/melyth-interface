use std::path::Path;

use melyth_application::engine_connection::{accept_contract_schema, connect_application_engine};
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_control::interface_window_areas::answer_interface_window_area;
use melyth_engine_rpc::control_edge::ControlEdge;
use melyth_engine_rpc::control_pump::{self, poll_control, start_control};
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::interface_orchestrator::operator_calls::prepare_operators;
use melyth_hosting::pinned_contract::PINNED_SCHEMA_HASH;
use melyth_interface::operations::operator_routes::OperatorHost;
use melyth_json_edge::rpc_server::RpcError;
use melyth_operators::action_context::WindowView;

const NO_HOSTED_ENGINE: &str = "the app holds no engine that a control server can serve";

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

#[derive(Default)]
pub struct EngineControl {
    edge: ControlEdge,
}

impl EngineControl {
    pub fn start(&mut self, melyth: &mut MelythEngine, dir: &Path) -> std::io::Result<()> {
        let Some(engine) = hosted_engine_of(melyth.engine.as_mut()) else {
            return Err(std::io::Error::other(NO_HOSTED_ENGINE));
        };

        start_control(engine, &mut self.edge, dir)
    }

    pub fn poll(&mut self, melyth: &mut MelythEngine) -> bool {
        let MelythEngine { engine, views, .. } = melyth;
        let Some(engine) = hosted_engine_of(engine.as_mut()) else { return false };
        let window = views.values().next().map(|view| WindowView { gpu: view.gpu(), camera: view.camera });

        poll_control(engine, window, &mut self.edge, answer_interface_window_area)
    }

    pub fn next_app_request(&mut self) -> Option<(u64, serde_json::Value)> {
        control_pump::next_app_request(&mut self.edge)
    }

    pub fn answer_app_request(
        &mut self,
        melyth: &mut MelythEngine,
        ticket: u64,
        answer: Result<serde_json::Value, RpcError>,
    ) {
        let Some(engine) = hosted_engine_of(melyth.engine.as_mut()) else { return };

        control_pump::answer_app_request(engine, &mut self.edge, ticket, answer);
    }
}
