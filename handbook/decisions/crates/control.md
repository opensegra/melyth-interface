# Decisions: crates/engine

## D-16820 · The add-cube edge proofs need an interface-free production JSON-RPC receiver
**Where:** crates/control/Cargo.toml, crates/control/src/control_pump.rs

C1 in [the target architecture](../../../apps/melyth/docs/architecture/TARGET-ARCHITECTURE.md)
puts MCP and JSON-RPC at the engine orchestrator. The MCP tool routes `object.add_cube` through
`MelythLink` to `control.sock`. The app drains that same socket with `poll_control`, then sends
engine requests to `answer_request`. The JSON-RPC cube test already calls `answer_request` in
`melyth-control`.

The locked Cargo graph for `melyth-control` reaches `melyth-interface` directly for window
requests and snapshots, and indirectly through `melyth-hosting` for the app-facing pump.
The existing MCP package graph excludes `melyth-interface`, but a proof that adds the real socket
receiver acquires both control dependencies. A fake socket reply can verify forwarding alone.

[#2380](https://github.com/opensegra/melyth/issues/2380) records the shared dependency blocker for
#2365. The slice leaves window requests with the app adapter and lets both headless proofs drive
the same engine dispatch as the app. Each proof must check the cube in the project, one undo
step and the published data keys. Inspect the dependency closure of each proof with
`cargo tree --locked -p <package> -e normal,dev` before measuring it with the #2354 baseline.

## D-21000 · The control socket and its token file live in io-core; engine-rpc only answers requests

**Where:** crates/control/src/control_pump.rs

R-3 lets only the io crates and the edges open files and sockets. When the JSON-RPC receiver was split
out of `melyth-control` (#2380) the Unix socket listener, its private token file and the random token
read went with it into `melyth-engine-rpc`, which answers engine requests and is not an io crate (#2675).
The listener, the token, the JSON-RPC envelope and the request and error types now live in
`melyth-io-core::rpc_server`, which every consumer (engine-rpc, control, the app, mcp's tests) already
reaches below it, so no edge goes upward and engine-rpc keeps only the method table. `melyth-control`
no longer re-exports engine-rpc's modules (R-6, #2676): the app and the tests import each item from the
crate that defines it.

## D-22187 · The control edge answers JSON-RPC on the engine it reaches through the host

**Where:** crates/control/src/control_pump.rs, crates/control/Cargo.toml, architecture.toml

2026-12-25 (#2259). The JSON-RPC edge decodes requests into the engine's own operations (`melyth-engine-rpc`), so it
needs the engine itself, not the interface's contract. Since the engine host (D-22112) owns the engine, the control
pump takes it from the host with `hosted_engine_of` once per drain and answers every request on it. `melyth-control`
therefore depends on `melyth-application` as a normal dependency. The rule: only an edge that speaks the engine's own
operations (JSON-RPC, MCP) reaches the engine through `hosted_engine_of`; interface code uses the contract.

## D-11439 · The Rust host answers the interface requests the control socket queues

**Where:** crates/control/src/control_pump.rs, apps/melyth/src/host_app_requests.rs, apps/melyth/src/host_application.rs

`melyth_session::app_request` puts every interface action — `ui`, `press`, `ui.set_value`,
`ui.type_text`, `ui.scroll_control`, `run_operator`, `ui.layout_faults`, `ui.inject_input` — on
`MelythEngine::app_requests` with a ticket, for the app to answer. The Swift app drained that queue
through `melyth_control_next_app_request`. The Rust host drained nothing, so every one of those calls
waited until the client gave up: the interface could not be read or driven from outside at all, and a
fault could only be found by a person clicking.

The host now drains the queue each turn and answers from the session it already holds. `ui` lists
every control from the areas' hit targets and the popup stack's, each with its id, role, the action
behind it, the operator or property it carries, whether it is enabled and its rect. `press` finds the
control by id, sends a move, press and release at its centre through the same path a click takes, and
replies with the ids that appeared and disappeared. `ui.layout_faults` reports shared ids, controls
with no id, controls outside the window and overlapping controls. Every reply carries the route the
event took, from `InterfaceScreen::route_of`, so a press that does nothing says where it stopped.

An action the host does not answer yet is refused by name at once. Nothing waits.
