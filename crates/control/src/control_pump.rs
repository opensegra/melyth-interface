use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use melyth_engine_rpc::client_log::ClientLogEngine;
use melyth_engine_rpc::client_requests::rpc_error;
use melyth_engine_rpc::control_edge::ControlEdge;
use melyth_engine_rpc::job_waits::{self as job_records};
use melyth_engine_rpc::person_questions::{self};
use melyth_engine_rpc::rpc_methods;
use melyth_json_edge::rpc_server::{REQUESTS_PER_DRAIN, RpcError, Server, code};
use melyth_operators::session_align_core::client_admission::ClientAdmissionEngine;

use melyth_operators::select_core::engine::engine_core::Engine;

use melyth_action_wire::python_module::melyth_module_files;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;
use melyth_operators::action_context::WindowView;
use melyth_operators::session_align_core::client_admission::Permission;
use melyth_operators::session_script_core::script_running::provide_melyth_module;

pub fn first_window_view(views: &BTreeMap<u32, View>) -> Option<WindowView<'_>> {
    views.values().next().map(|view| WindowView { gpu: view.gpu(), camera: view.camera })
}

pub fn start_control(edge: &mut ControlEdge, dir: &Path) -> std::io::Result<()> {
    provide_melyth_module(melyth_module_files());

    edge.control = None;
    edge.control = Some(Server::start(dir)?);

    Ok(())
}

pub fn poll_control(engine: &mut Engine, views: &BTreeMap<u32, View>, edge: &mut ControlEdge) -> bool {
    let mut changed = false;
    let mut answered = 0;

    if let Some(server) = edge.control.as_ref() {
        server.drain_wakes();
    }

    for late in edge.questions.expired(Instant::now()) {
        let answer = Err(rpc_error(person_questions::unanswered(&late.question.method)));

        engine.record_client_request(&late.request.client, &late.request.method, &late.request.params, &answer);
        late.request.respond(answer);
    }

    while answered < REQUESTS_PER_DRAIN {
        let Some(request) = edge.control.as_ref().and_then(|server| server.try_recv()) else { break };

        answered += 1;

        if let Some(question) = person_questions::person_question(&request.method, &request.params, &request.client) {
            if person_questions::asks_in_client(&request.params) {
                let answer = Err(rpc_error(person_questions::needed(&question)));

                engine.record_client_request(&request.client, &request.method, &request.params, &answer);
                request.respond(answer);
            } else {
                edge.questions.hold(question, request, Instant::now());
            }

            continue;
        }

        if let Some((job, seconds)) = job_records::held_wait(engine, &request.method, &request.params) {
            edge.job_waits.hold(request, job, seconds, Instant::now());

            continue;
        }

        if let Some(decoded) = rpc_methods::app_request(engine, &request.method, &request.params, &request.client) {
            match decoded {
                Ok(_) if let Some(refusal) = edge.questions.refusing_input(&request.method) => {
                    let answer = Err(rpc_error(refusal));

                    engine.record_client_request(&request.client, &request.method, &request.params, &answer);
                    request.respond(answer);
                }
                Ok(action) => {
                    edge.next_ticket += 1;
                    edge.app_requests.push_back((edge.next_ticket, action));
                    edge.awaiting_app.insert(edge.next_ticket, request);
                }
                Err(error) => request.respond(Err(error)),
            }

            continue;
        }

        if let Some(answer) = answered_window_area(engine, &request.method, &request.params, &request.client) {
            engine.record_client_request(&request.client, &request.method, &request.params, &answer);
            request.respond(answer);

            continue;
        }

        let window = first_window_view(views);
        let (answer, touched) =
            rpc_methods::answer_request(engine, window, &request.method, &request.params, &request.client);

        engine.record_client_request(&request.client, &request.method, &request.params, &answer);
        changed |= touched;
        request.respond(answer);
    }

    release_job_waits(engine, views, edge);

    if answered == REQUESTS_PER_DRAIN
        && let Some(server) = edge.control.as_ref()
    {
        server.wake_again();
    }

    changed
}

const INTERFACE_REQUEST_METHOD: &str = "interface_request";

const MALFORMED_REQUEST_KIND: &str = "malformed_command";

fn answered_window_area(
    engine: &mut Engine,
    method: &str,
    params: &serde_json::Value,
    client: &str,
) -> Option<Result<serde_json::Value, RpcError>> {
    if method != INTERFACE_REQUEST_METHOD {
        return None;
    }

    let area = params.get("area").and_then(serde_json::Value::as_str)?;
    let request = params.get("request").cloned().unwrap_or(serde_json::Value::Null);
    let answered = crate::interface_window_areas::answer_interface_window_area(area, request)?;
    let admitted = engine.admit_client(client, Permission::Read).map_err(rpc_error);

    let answered =
        answered.map_err(|error| RpcError::new(code::REJECTED, error.to_string()).with_kind(MALFORMED_REQUEST_KIND));

    Some(admitted.and(answered))
}

pub fn release_job_waits(engine: &mut Engine, views: &BTreeMap<u32, View>, edge: &mut ControlEdge) {
    for request in edge.job_waits.due(engine, Instant::now()) {
        let window = first_window_view(views);
        let (answer, _) =
            rpc_methods::answer_request(engine, window, &request.method, &request.params, &request.client);

        engine.record_client_request(&request.client, &request.method, &request.params, &answer);
        request.respond(answer);
    }
}

pub fn next_app_request(edge: &mut ControlEdge) -> Option<(u64, serde_json::Value)> {
    edge.app_requests.pop_front()
}

pub fn answer_app_request(
    engine: &mut Engine,
    edge: &mut ControlEdge,
    ticket: u64,
    answer: Result<serde_json::Value, RpcError>,
) {
    let Some(request) = edge.awaiting_app.remove(&ticket) else {
        return;
    };

    engine.record_client_request(&request.client, &request.method, &request.params, &answer);
    request.respond(answer);
}
