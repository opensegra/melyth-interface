# Decisions: crates/engine

## D-25 · Only the user's own account, holding the current token, can reach the endpoint
**Where:** crates/io-core/src/rpc_server.rs

The endpoint is a Unix socket, `control.sock`, in the folder the app passes in (Application Support).
`Server::start` sets that folder to `0700` and the socket to `0600`, so only the same user account
can open it. Each start writes a fresh token to `token` beside the socket, `0600`: 32 bytes from
`/dev/urandom`, hex-encoded. A token from an earlier run never works again.

The first message on every connection must be `hello` with that token. Anything else before it is
refused with `UNAUTHORISED` (`-32001`). The token is compared in constant time, so how long a
refusal takes does not tell a guesser how much of the token matched.

A socket left by a crashed run would make `bind` fail, so start removes it first. Stopping the
server removes both the socket and the token. (F-9)

## D-26 · Connections are served on threads; the project stays with the owner
**Where:** crates/io-core/src/rpc_server.rs

This crate only moves requests. One thread accepts, and each connection gets its own thread. Each
authenticated call becomes a `Request` queued for the owner, the app's main thread, which takes it
with `Server::try_recv` and answers with `Request::respond`. Nothing here touches the project, so
the engine, the GPU view and the user's own edits never share it across threads. The tests answer
from a separate thread for the same reason.

A connection waits at most 30 seconds (`ANSWER_TIMEOUT`) for the owner, then answers with an error.
The owner drains the queue on every display refresh, so the timeout only trips when the app is
stuck. If the client has gone by the time the owner answers, the answer is dropped.

Each connection reads with a 500 ms timeout so its thread notices a stop. A timeout mid-line keeps
what has arrived: the buffer is cleared only after a whole line has been answered.

The `client` name given in `hello` travels with every request and is recorded as the source of
that client's edits. (F-9)

## D-27 · The endpoint speaks JSON-RPC 2.0, one message per line
**Where:** crates/io-core/src/rpc_server.rs

Every message is one line of JSON-RPC 2.0. A request with no `id` is a notification and, per the
JSON-RPC spec, gets no answer. A line that is not JSON is answered with a parse error (`-32700`)
and a null id.

The standard error codes are used as defined. Melyth adds two in the spec's server range:
`UNAUTHORISED` (`-32001`, no `hello` or a wrong token) and `REJECTED` (`-32002`, the command
reached the engine and the engine refused it).

A Unix socket path is limited to 104 bytes on macOS, so the tests put their sockets under `/tmp`
rather than the longer per-user temporary folder. (F-9)

## D-237 · The endpoint wakes its owner when there is work, and nothing runs while it is idle
**Where:** crates/io-core/src/rpc_server.rs

**Why.** #352: with AI control on, the app ran a 60 Hz timer that made three engine calls a tick,
whether or not any client was connected. The accept thread slept 50 ms between non-blocking tries,
which is 20 more wakeups a second. A request could wait up to a frame for the timer, so a client
sending steps back to back got through about 30 a second.

**Shape.**
- **A wake pipe.** `Server::start` makes a socket pair. The client threads write one byte to it
  after queueing a request, and after a client says hello or leaves, since the app shows the count.
  The owner reads it through `wake_descriptor`.
- **The app waits on it.** `Engine` puts a `DispatchSourceRead` on that descriptor, on the main
  queue, in place of the timer. Its handler calls `melyth_control_poll`, which drains the pipe before
  answering. A poll that stops at the 64-request limit (D-45) writes a byte for itself, so the rest
  are answered on the next turn of the run loop.
- **The accept thread blocks** on `incoming()`. Dropping the server sets the stop flag, then
  connects once to its own socket to release the blocked accept.
- **Tested:** an idle server writes no wake. A hello and a request each write one, and the request
  is already queued when the owner wakes.

**Measured.** Release build, AI control on, new file, idle: CPU 1.6–2.0% before and 0.8–0.9%
after. A 10 s drag through the endpoint: 464 steps at 50% CPU, where 377 steps had taken 94% before
D-235 and D-237.

## D-1065 · A timed-out request says why
**Where:** crates/io-core/src/rpc_server.rs

**Why (#173).** Requests waited because the main thread was busy; the wake-driven poll already removed the timer, and a modal dialog was the remaining stall (fixed by direct runs).

**The rule.** The timeout reply names the method and the cause.

**Proved by:** Control tests.

## D-3368 · The endpoint writes each reply in one call
**Where:** crates/io-core/src/rpc_server.rs

A reply was written with `writeln!` straight to the socket, so `serde_json`'s formatter sent it in
many small writes, one or more per number. A 5.4 MB `uv_layout` reply for a 65k-triangle mesh took
630 ms of the app's CPU to send, against about 2 ms to build. The reply is now formatted into one
buffer and written with a single `write_all`. That costs one copy of the reply in memory while it
is sent, and nothing is held between messages.

## D-4982 · A screenshot says what each 3D view in it actually is
**Where:** crates/application, crates/actions/src/interface/interface_actions.rs

A picture of the window said nothing about what was in it, so a caller could not tell a finished
frame from one still accumulating, and a check passed or failed on the wrong image (#1692). Every
3D view in a shot now answers for itself: the shading drawn, the samples taken against the total,
whether it converged, whether material pipelines were still compiling, a refused shader's reason,
whether the frame came from the offscreen path because the window was covered, the view's size in
pixels and the camera it looks through. `melyth_view_capture_state` reads it from the view that
already knows all of it, and the reply to Save Screenshot carries one entry per view, with the
tool's own description telling a caller to read `converged` and `compiling_materials` first.

`covered` is the view's own record of how its last frame was drawn, set where the frame is drawn:
`render` clears it once a window frame is acquired and `render_offscreen` sets it. Nothing else can
tell afterwards which path a frame took.

Two parts of the issue needed no work. A render's samples against its total are already the Render
job's own progress, in samples, so the Render Result needs no second count. `view3d.screenshot`
renders its own offscreen frame to order rather than reading a live view, so it is always a finished
frame of its own and has nothing to report.

## D-5450 · Every capability built two ways declares its backends as data, in `melyth-control`
**Where:** crates/engine/src/control/backend_pairs.rs, crates/io-core/src/rpc_server.rs

Melyth reaches four capabilities two ways: movies and sound through the FFmpeg driver or the built-in
pure-Rust backend, denoising through Open Image Denoise or the classical filter, a glTF export's
packing through gltfpack or Melyth's own meshopt and Draco encoders, and scripts through the Python
driver alone. Each choice was decided at its own call site — `media_preferences`,
`CyclesRenderSettings.denoiser`, `GltfExportSettings.export_use_gltfpack` — so nothing said which
capability had a second backend, which one was the default, or what a script writes to change it,
and a new backend meant a new branch wherever that capability was reached (#1897).

`BackendPairList::declared()` is that list: per capability, each backend with the value a caller
writes to choose it and the driver it needs, which role is the default and why, and the action,
owner, setting and settings page the choice lives at. It is data, so a new backend is one more
entry, and `capabilities_with_one_backend` names what still has no pair.

The table lives in `melyth-control` because the control endpoint is what has to publish it: a script
or an AI client asks what backends exist before it chooses one. `melyth-control` depends on no other
crate, so the per-capability implementations keep their own crates and nothing has to depend on them
to read the list. When the Settings pages read it too, it moves to `packages/` under R-8; one
consumer keeps it with the endpoint.

## D-5451 · The declared default is the one each capability actually uses, and the one exception names itself
**Where:** crates/engine/src/control/backend_pairs.rs

#1897 asks for the default that is better for a first run on a clean machine, which is Melyth's own
wherever both backends exist, because it needs nothing installed. Denoising and glTF packing already
default that way. Movies and sound default to FFmpeg, because the built-in backend decodes no H.264,
H.265, ProRes, VP9 or AV1 (D-4533), so a first open of an ordinary movie would fail on a clean
machine with the built-in backend chosen.

The table records the default the code actually applies, never the one the rule would like, and the
media entry's reason names #1897 as what holds it: the measurement that issue asks for has not been
made, and `MediaBackendKind`'s `#[default]` in `melyth-io-media-core` is where it would change. A
test holds the rule the other way around — media is the only pair whose default is the adopted
driver, and it is the only one allowed to be, because it says why in its own reason.

## D-5684 · One function decides whether a backend can run here and what the person is shown about it
**Where:** crates/engine/src/control/backend_availability.rs, crates/mcp/src/backend_listing.rs

D-5450 declared the pairs and D-5452 published them as `melyth://backends`, but the merge of the declared
pairs with the driver list — which backend can run, and the sentence saying why not — was written in
`melyth-mcp`, where only an AI client could reach it. #1897 asks for the same thing on screen: the
setting the person can see and change, with an unavailable backend shown with its reason and never
swapped silently. Two merges would be two answers to one question (R-12), and a boundary crate is not
where a rule lives (R-4).

`shown_backend_choices` in `melyth-control` is that one merge: given the declared pairs, the driver list
Melyth last looked for and whatever choices are known, it returns a row per capability — each backend
with what it covers, whether it can run and the reason it cannot, the default and why, the role the
person chose, and the reason the backend actually in use cannot run. `melyth-mcp` now only decodes the
`drivers_refresh` reply into driver statuses and encodes those rows as JSON, from the same
`drivers_refresh` report the Drivers page is drawn from (D-5775), so the person and a script are never
told different things about a driver. A page that shows the backend choice itself — Settings ▸ System ▸
Media Backend, and whatever #1592's Drivers page chooses to show beside a driver — reads these rows
rather than merging the pairs with the driver report again; when a second crate reads them, R-8 moves
them to `packages/`.

## D-5685 · The listing names each capability's default, and only a caller that knows the person's choice reports it
**Where:** crates/engine/src/control/backend_availability.rs, crates/mcp/src/backend_listing.rs

A row's `chosen_role` is filled from the choices the caller passes in, and is `None` when the caller does
not know them. The backend choices are preferences, and preferences are not in the project state a
`read` path reaches, so the MCP server cannot learn what the person chose: it passes no choices, the
listing names each capability's default and says so in `how_to_choose`, and no row claims a choice it
cannot see. The app's own pages pass the preferences they hold and get the person's choice back.

Reporting the default as though it were the choice would be the silent swap #1897 forbids, in a reply
rather than in a decode. When a preferences read path arrives, the MCP server passes the choices it reads
and nothing else here changes.

## D-16820 · The add-cube edge proofs need an interface-free production JSON-RPC receiver
**Where:** crates/control/Cargo.toml, crates/control/src/control_pump.rs, crates/engine-rpc/src/rpc_methods.rs, crates/mcp/src/server.rs, crates/mcp/src/melyth_connection.rs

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

## D-18100 · A write's reply names the object it made as `id`, taken from the first created id

**Where:** crates/engine-rpc/src/rpc_replies.rs, crates/engine-rpc/src/client_requests.rs, crates/engine-rpc/src/rpc_methods.rs

The reply of every write is built once, by `performed_value`, from `Performed`. After the typed-ids rewrite it listed `created` but no `id`, so a plan step reading `$1/id`, a recipe replay, and the JSON-RPC and MCP add-cube proofs found nothing to use as the new object's id. The reply now carries `id`, the first entry of `created`, and omits it when the action created nothing. The first created id is the object, not its data, because a batch reports its added parts ahead of the data they use (the written-keys rule for `Batch`), so `id` and `created[0]` are one value. `created` stays for the actions that make several things.

**Proved by** `rpc_replies::tests::a_reply_names_the_first_created_id_as_id_and_a_reply_that_created_nothing_has_none`, and by the existing `a_write_replies_with_what_it_changed_and_the_undo_step_it_made`, `ten_steps_are_one_undo_step_and_a_step_uses_an_earlier_step_s_reply`, the `recipe_replay` tests and `object_add_cube_rpc`; no build or test run in the session that wrote it.

## D-18908 · Replay Recipe replies with its plan's answer, so a dry run says what it would change

**Where:** crates/engine-rpc/src/recipe_application.rs, crates/engine-rpc/tests/recipe_replay.rs

Replay Recipe runs the recipe's steps as a plan, and the plan's answer (`PlanReply`: `dry_run`, each step's reply, the checks and the changes, or for a dry run what would change) is what a client needs, above all from a dry run, which keeps nothing. `replay_recipe` turned that answer into `Performed::done()`, so a dry run's reply said nothing of what it would do (#2424). The recipe path is an edge (engine-rpc, layer 9), where JSON exists, so `start_or_apply_action_or_recipe` now returns `RecipeApplied`: an applied action as before, or a replay's plan answer, which the RPC encodes as it is. The typed `apply_recipe_action` keeps returning `Performed` for callers without the edge.

**Proved by** `a_saved_recipe_replays_the_recorded_changes_exactly_after_they_are_undone`; no build or test run in the session that wrote it.

## D-21000 · The control socket and its token file live in io-core; engine-rpc only answers requests

**Where:** crates/io-core/src/rpc_server.rs, crates/io-core/src/rpc_envelope.rs, crates/engine-rpc/src/control_edge.rs, crates/control/src/control_pump.rs, architecture.toml

R-3 lets only the io crates and the edges open files and sockets. When the JSON-RPC receiver was split
out of `melyth-control` (#2380) the Unix socket listener, its private token file and the random token
read went with it into `melyth-engine-rpc`, which answers engine requests and is not an io crate (#2675).
The listener, the token, the JSON-RPC envelope and the request and error types now live in
`melyth-io-core::rpc_server`, which every consumer (engine-rpc, control, the app, mcp's tests) already
reaches below it, so no edge goes upward and engine-rpc keeps only the method table. `melyth-control`
no longer re-exports engine-rpc's modules (R-6, #2676): the app and the tests import each item from the
crate that defines it.

## D-21001 · engine-rpc's tests do not link engine-library

**Where:** crates/engine-rpc/Cargo.toml, crates/engine-rpc/src/lib.rs, architecture.toml

`melyth-engine-library` only re-exports `melyth-application::session` and `melyth-mcp`; it registers
nothing, so `use melyth_engine_library as _;` in engine-rpc's tests linked a crate above engine-rpc and
changed no behaviour (the merge agent ran `object_add_cube_rpc` without it: 1 of 1). The test-only
upward edge the static-graph gate refused (#2663) is removed rather than listed.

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
