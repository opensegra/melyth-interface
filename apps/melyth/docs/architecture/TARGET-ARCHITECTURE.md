# Melyth's architecture: the target, proven on heavy slices (2026-12-13)

Melyth's own architecture: the engine, the retained interface, the interface around it, and how they
coordinate. It is built only from Melyth's code and Melyth's measurements. It is not a design on paper:
a piece belongs to the target only when a heavy, CPU-bound slice test shows it reaching the benchmark,
and each part's score out of 10 is the number of its criteria whose slice test passes.

**The benchmark** (invariant 7, a hard cap, not a goal): every interaction under 1 ms, a window draw
under 2 ms, the heap's peak under 130 MB. Each slice measures time and the heap's peak together, with
Melyth's counting allocator (`crates/foundation`).

The working form, which loads for every session writing code, is `.claude/rules/architecture.md`.

## 0. What the code is today (measured 2026-12-13)

Every figure has the command that produced it beside it, run on `claude/arch-foundations-f0e9c7`.

### The engine

| Finding | Figure | Command |
|---|---|---|
| `Engine` is one struct of public fields | 110 fields: document and history 8, evaluated data and caches 17, jobs 2, clipboards 14, preferences 11, open tool sessions 14, **interface and view state 31**, services 13 | `awk '/^pub struct Engine \{/,/^\}/' crates/operators` |
| Writes that bypass the command layer | **341** direct writes to `engine.project` in 25 crates (editing-sculpt-core 40, session-physics-tools 38, session-clip-core 32, …, interface-region-content 9) | `rg` for assignments and mutating calls on `engine.project.*`, tests excluded |
| Ids found by linear search | **531** `.iter().find(\|x\| x.id == …)` in 236 files | `rg -c '\.iter(_mut)?\(\)\s*\.(find\|position)\(\|[a-z_]+\|\s*[a-z_]+\.id\s*=='` |
| Evaluation trigger | 183 calls of `refresh_solved_meshes()` in 131 files; the refresh visits every object and clones each one's inputs (lattice, points, shape keys, curve) to compare them | `rg -c 'refresh_solved_meshes\(\)'`; `crates/nodes/src/evaluate_constrained_core/solved_meshes/refresh.rs:60-140` |
| Change tracking | three project-wide counters (`revision`, `geometry_revision`, `animation_revision`) plus the per-action written keys (`Performed.changed`) | `crates/document-tools/src/model/project_new.rs:722-755` |
| Action results | typed: `apply_action` returns `Result<Performed, SessionError>`; the changed keys are private and filled from the recorded writes | `crates/actions-core/src/action_performed/performed.rs` |
| Failure isolation | each object's modifier stack is a job behind a panic boundary and a deadline | `crates/nodes/src/evaluate_constrained_core/stack_job.rs` |

### The interface and the retained tree

| Finding | Figure | Command |
|---|---|---|
| The retained tree exists and is fast | used only by `interface-seams` (the two bars) | `rg -l 'InterfaceTree<\|InterfaceTree::'` |
| The old layout still builds the regions | `LayoutNode` named 1,535 times: interface-panels 511, interface-app-windows 305, interface-scene-tabs 277, interface-layout 105, interface-region 104, interface-viewport-chrome 97, … | `rg -c -w LayoutNode` by crate |
| Panels | 51 data files, 33,834 lines, with **585 conditions written as strings** (`$fit_type == "FIXED_COUNT"`) evaluated at draw time | `crates/interface/data/*.tsv` |
| Components | a kind tag (36 kinds) with no per-kind measure, paint, hit or event | `crates/interface/src/components/component_kind.rs` |
| What the app paints | every window, panel, child window and shot through one `RetainedRegion` per window (`RetainedWindow::paint_retained`); a whole draw list is painted only by the painter's own tests | `apps/melyth/src/interface_session/painting.rs`, `crates/interface/src/render_interface_region/retained_window.rs` |

### Coordination

| Finding | Figure | Command |
|---|---|---|
| Changed keys are thrown away | the app reads `engine.published.take()` only as "something changed" | `apps/melyth/src/interface_session.rs:732` |
| One global interface revision | any engine change bumps `interface_revision`; then `refresh_shown_values` re-derives **every shown area** from the engine and `composed()` rebuilds the **whole window's draw list** | `crates/hosting/src/ffi_screen/melyth_screen_refresh.rs:68`, `crates/interface/src/screen/screen_state.rs:202` |
| Melyth's own app runs through the bridge crates | `apps/melyth` depends on 5 `ffi-*` crates; popups cross as JSON | `apps/melyth/Cargo.toml`, `crates/hosting/src/ffi_screen/melyth_screen_commands.rs` |
| Operations | `engine-orchestrator` is 125 lines that hand every operator to `app-operators` (24,593 lines, `&mut Engine` named 2,111 times); `interface-orchestrator` depends on 3 bridge crates | `wc -l`, `rg -c '&mut Engine\b'` |
| Known crossings | 286: 231 from the bridge crates, 55 from Melyth's own (interface-region-content 37, the app 13, …) | `architecture.toml [boundary] known` |
| The vocabulary sits too high | the 27 action crates depend on 53 kernel and model crates (mesh 12, curve 11, geometry 11, modeling 11, project 11, …), so anything naming an action pulls in kernels | `architecture.toml` depends lists |
| JSON on the control path | 5,072 uses in 419 files outside the JSON-RPC, MCP and file edges (the ratchet's baseline) | `./target/debug/xtask control-path-json` |

### Memory

| Finding | Figure | Where |
|---|---|---|
| The app at rest, last recorded | 209 MB for a new file at idle (ceiling 70 MB, floor 35 MB) | `handbook/generated/memory.md`, `memory-budget.toml` |
| The interface tree | under 800 bytes per widget and 40 bytes of index per widget at 20,000 widgets | `crates/interface/tests/interface/tree/blast_radius.rs` |

## 1. The design

Ten layers, each allowed to name only layers below it. Everything an interaction touches is prepared
before it, changes travel as typed data keys, and only what reads a changed key is redone.

```
 9  app and edges            apps/melyth · mcp · control (JSON-RPC) · io-* (files)       JSON only here
 8  renderer                 render-interface-painter (retained regions) · viewport layers
 7  interface                interface-tree · interface-components · panels (data) · keymap
                             · interface-state (view state) · editors as isolated parts
 6  interface orchestrator   one function per offered operation: gathers values from the
                             snapshot and view state · open (modal) operations
 5  engine orchestrator      one function per operation: perform(values) -> Performed
                             · availability · snapshot publication
 4  engine                   Engine of private parts · action application (session-*)
 3  evaluation and jobs      evaluation keyed by data keys · isolated jobs (panic, deadline)
 2  document                 stores of data blocks (typed ids) · commands with inverses and
                             written keys · the transaction, the only writer
 1  kernels                  geometry, mesh, curve, modeling, modifiers, animation, physics,
                             render kernels: pure functions over typed inputs
 0  vocabulary               data-keys · action-performed · operator-connection (OperatorId)
                             · action-values · project-values · actions (Action, Read)
```

Down: typed `Action`, `Read` and `Intent { OperatorId, values }`. Up: `Performed { changed, created,
removed, reports }` and an immutable `Snapshot`. Nothing else crosses a layer.

### 1.1 The engine (layers 2–5)

- **E1. One writer.** `Project`'s fields become private to the document crates. A write is a `Command`
  applied through `Transaction`, whose constructor needs a `WriteToken` only the engine orchestrator can
  make. The transaction records each command's inverse and its written keys
  (`command_written_keys.rs`), commits one undo step, and reverts everything on an error or a drop.
  The 341 direct writes become commands; the compiler lists every one when the fields go private.
- **E2. Typed ids, O(1).** Each data-block kind lives in a `Store<T>`, a slot arena addressed by
  `Id<T>` (index and generation). A stale id is detected, never followed. The 531 linear searches become
  indexed reads.
- **E3. The engine is parts.** `Engine { document, history, evaluated, jobs, tools, clipboards,
  preferences, services }`, each a private struct in its own crate. The 31 interface and view-state
  fields leave the engine for `interface-state` (layer 7).
- **E4. Evaluation keyed by data keys.** Each evaluated output (an object's mesh, its world matrix, a
  material's program) records the keys it read. A commit marks the readers of `Performed.changed`
  stale; only stale outputs are recomputed, each as an isolated job on the worker pool. Nothing
  visits every object and nothing clones inputs to compare them. One call site starts evaluation:
  after a commit, never at 183 places.
- **E5. Snapshots.** After each commit and each finished evaluation the engine publishes
  `Snapshot { revision, document, evaluated }` whose stores share every unchanged block with the
  previous one (`Arc` per block). Reads return `&T`; the interface never locks and never holds
  `&mut Engine`.
- **E6. Memory by construction.** Every cache sits in a budget and is released when nothing shows it
  (evaluated meshes of hidden objects, previews, wire edges, volume grids). The engine holds one copy
  of each large buffer; a snapshot shares it. The heap's peak on every heavy slice stays under 130 MB.

### 1.2 The retained interface (layer 7)

- **R1. One tree per window holds every region**, not only the bars: `Window → Workspace → Area →
  Region → Panel → Layout → Widget`, with viewport layers under areas. The 1,535 `LayoutNode` uses
  become tree builders.
- **R2. Readers by key.** `add_widget` takes the keys a widget reads. The reverse index maps a changed
  key to its readers; a value change rewrites only their instances, a size change lays out one panel,
  scrolling moves a uniform.
- **R3. Panels are data.** Each panel is generated `PanelSpec` rows (component, field, operation,
  `Condition`). The 585 string conditions become compiled `Condition`s over data keys; a flip rebuilds
  only that panel.
- **R4. Hit testing on the tree.** Each region keeps a hit grid rebuilt with its layout revision,
  visibility included.
- **R5. Memory.** Under 800 bytes and 40 bytes of index per widget (measured today at 20,000
  widgets).

### 1.3 The interface (layers 6–8)

- **I1. Components.** One stateless component per kind: `measure`, `paint`, `hit`, `event -> Intent`.
  Node state (hover, press, focus, edit text) lives in the tree.
- **I2. The retained renderer for every region.** Each region's instances sit in one GPU buffer with a
  stable range per widget; a change uploads its range and draws inside its damage; a frame with no
  damage uploads and presents nothing. The whole-window draw list goes.
- **I3. Prepared input.** Keymaps are tables built at load (input → `Intent { OperatorId, values }`);
  no string is matched during an event.
- **I4. Editors are parts.** Each editor area prepares its draw data on its own worker
  (`crates/engine`), restarts alone from the latest snapshot and its saved view state, and the
  main thread only applies finished results.
- **I5. View state belongs to the interface** (`interface-state`): cameras, scroll, open panels,
  outliner expansion, editor-local selections, the last operation. Saved in the project's interface
  section by the file edge, not in the document's undo.

### 1.4 Coordination

- **C1. One path.** Event → keymap table and hit grid → component → `Intent` → interface orchestrator
  (gathers values from the snapshot and view state) → engine orchestrator (`perform`) → transaction →
  `Performed`. Edges (MCP, JSON-RPC, files, scripts) enter at the engine orchestrator.
- **C2. Keys back to readers.** `Performed.changed` goes to `tree.apply_change_set`: only the reading
  widgets change, and only their damage is drawn. The global `interface_revision` and the refresh of
  every shown area go.
- **C3. The app owns no bridge.** `apps/melyth` depends on no `ffi-*` crate; its popups are typed.
- **C4. The main thread never waits.** Evaluation, render, import, export, previews and bakes run as
  isolated jobs; a finished job is applied as a `Performed` and its keys travel the same path.
- **C5. Undo, redo, scripts, AI and collaboration** are callers of the same operations and reach the
  interface by the same path as a click.

## 2. How you know it is followed: the compiler first, then the gate

| Rule | Enforced by | Kind |
|---|---|---|
| A layer names only lower layers | `architecture.toml` gains `[layers]` (a rank per crate); `xtask architecture` fails a dependency on an equal or higher rank; Cargo refuses any crate not declared | compiler + gate |
| Only the transaction writes | `Project` and data-block fields `pub(crate)`; `Transaction::new(WriteToken)`, the token's constructor private to the engine orchestrator | compiler |
| Ids are typed and checked | `Id<T>` newtype; no public API takes a bare `u64` id | compiler |
| An action answers only its outcome and keys | `Performed`'s fields private, filled from recorded writes (done) | compiler |
| The interface never holds `&mut Engine` | interface crates depend on the snapshot crate and the interface orchestrator only; `Snapshot` exposes `&T` | compiler |
| Every widget says what it reads | `add_widget(.., read_keys)` has no default (done) | compiler |
| Every action and operator has its test | generated tests `match` `Action` and `OperatorId` exhaustively, so a new variant without a test does not compile | compiler |
| Components are stateless | `[stateless]` gate (passes) | gate |
| No JSON on a control path | `control-path-json` ratchet: 5,072 known, may only shrink (passes) | gate |
| No known crossing is added | `[boundary] known` may only shrink: 286 today | gate |
| The benchmark holds | the heavy slices (§3) run on every build; a slice over its time or over 130 MB fails the gate | gate |
| The score | `xtask architecture-score` reads the slice results and prints each part out of 10 | gate output |
| The rating | `xtask architecture-rating` counts 21 patterns across the parts, scores each out of 10 and fails when a count rises or the score falls (`architecture-rating.tsv`) | gate |

## 3. The proof: heavy slices

Each criterion is proven by a heavy, CPU-bound test, never by a trivial case. The score of a part is
the number of its criteria whose test passes.

| Part | # | Criterion | Slice test | Status |
|---|---|---|---|---|
| Engine | 1 | An action answers typed, never JSON | whole-workspace build | passes |
| Engine | 2 | Every action publishes exactly the keys it wrote | `crates/application/tests/application/session/published_keys.rs`: every action variant | running |
| Engine | 3 | Only changed objects are evaluated again | `crates/nodes/tests/engine_editing/evaluate_constrained_core/incremental_evaluation.rs`: 64 cubes at subdivision 5, one moved, one re-subdivided | running |
| Engine | 4 | A refresh with nothing changed is under 1 ms | the same slice | running |
| Engine | 5 | Moving every vertex of a dense mesh is under 1 ms a step, heap under 130 MB | `crates/hosting/tests/hosting/session/architecture_slices.rs`: 256×128 sphere, 40 steps | running |
| Engine | 6 | A failing object fails alone | `stack_isolation.rs`: 64 cubes at subdivision 5, one panicking, one hanging | running |
| Engine | 7 | Only the transaction writes | compile: `Project` fields private | to build (E1) |
| Engine | 8 | Ids are typed, found in O(1) | slice: 10,000 objects, a lookup under 1 µs | to build (E2) |
| Engine | 9 | The engine is private parts, no interface state | compile | to build (E3) |
| Engine | 10 | Snapshot publication costs only changed blocks | slice: 1,000 subdivided objects, one moved, publication under 0.1 ms, no copy of unchanged blocks | to build (E5) |
| Retained tree | 1–6 | Readers by key; value change under 1 µs; size change lays out one panel; under 800 B a widget; under 40 B of index a widget; removal reports its blast radius | `crates/interface/tests/interface/tree/blast_radius.rs`: 2,000 and 20,000 widgets | passes |
| Retained tree | 7 | Every region is on the tree | count of `LayoutNode` = 0 | to build (R1) |
| Retained tree | 8 | Panels are data with compiled conditions | slice: properties of a 1,000-object scene, one condition flip rebuilds one panel | to build (R3) |
| Retained tree | 9 | Hit testing on the tree | slice: 20,000 widgets, a hit under 1 µs, correct after a visibility change | to build (R4) |
| Retained tree | 10 | Scrolling moves a uniform | slice: 20,000-row outliner scrolled, nothing laid out | to build |
| Interface | 1 | Components hold no state | `[stateless]` gate | passes |
| Interface | 2 | One change draws only its damage, pixel-equal to a full repaint | `crates/interface/tests/interface/render_interface_painter/retained_region_painting.rs`: 2,000 and 20,000 widgets | running |
| Interface | 3 | An idle frame uploads and presents nothing | the same test | running |
| Interface | 4 | 900 rows are collected under 2 ms | `collect_budget.rs` | running |
| Interface | 5 | Components measure, paint, hit and event per kind | compile: every `ComponentKind` matched | to build (I1) |
| Interface | 6 | Every region drawn by the retained renderer | the app's frame path names no whole-window list | to build (I2) |
| Interface | 7 | No string matched during an event | slice: 10,000 key events through the tables, each under 1 µs | to build (I3) |
| Interface | 8 | An editor fails and restarts alone | slice: a panicking editor part beside a drawing one | to build (I4) |
| Interface | 9 | View state outside the engine | compile | to build (I5) |
| Interface | 10 | A heavy window draws under 2 ms | slice: outliner and properties of a 1,000-object scene, the whole window drawn | to build |
| Coordination | 1 | Operations are typed ids | `operator_boundary` gate | passes |
| Coordination | 2 | Moving one of 1,000 subdivided objects reaches only its readers within 1 ms, heap under 130 MB | `architecture_slices.rs`: 1,000 objects, 6,000 widgets | running |
| Coordination | 3 | No JSON on a control path | `control-path-json` at 0 outside the edges | 5,072 left |
| Coordination | 4 | One path between interface and engine | `[boundary] known` at 0 | 286 left |
| Coordination | 5 | A finished job publishes its keys | slice: a cloth bake of 250 frames publishes and reaches readers | built, to measure |
| Coordination | 6 | The main thread stays under 1 ms while a bake runs | slice: interactions during the bake | to build (C4) |
| Coordination | 7 | Undo and redo reach only readers | slice: undo of a 1,000-object move | to build |
| Coordination | 8 | The interface orchestrator gathers values | compile: interface crates name no engine crate | to build (C1) |
| Coordination | 9 | A modal operation reverts on cancel | slice: a 2-second drag on a dense mesh, cancelled, project identical | to build |
| Coordination | 10 | The app owns no bridge | `apps/melyth` names no `ffi-*` crate | to build (C3) |

## 4. The work, as issues

Each issue is done when its slice test passes and its compile rule holds. None of them is a rewrite:
crates move down or up, fields become private, and the two loops that re-derive everything go.

1. **Layers in `architecture.toml`.** Add `[layers]` ranks and the gate that refuses an upward
   dependency. Done when `xtask architecture` checks every crate's rank.
2. **The vocabulary moves down.** The value types the 27 action crates take from 53 kernel and model
   crates move into `action-values` and `project-values`, so layer 0 names no kernel. Done when the
   action crates depend only on layer 0. Removes 19 of the 55 crossings in Melyth's own crates.
3. **One writer.** `Project` fields private; the 341 direct writes become commands; `Transaction` with
   `WriteToken`. Done when the workspace builds with the fields private and `published_keys` passes.
4. **Typed ids.** `Store<T>` and `Id<T>`; the 531 linear searches become indexed reads. Done when the
   10,000-object lookup slice passes.
5. **Evaluation keyed by data keys.** Done when `incremental_evaluation` passes: nothing changed under
   1 ms, one change re-evaluates only its object.
6. **The engine as parts; view state out.** The 31 interface fields move to `interface-state`; the
   other 71 into private parts. Done when no interface crate names `Engine`'s fields.
7. **Snapshots.** Done when the snapshot slice passes and no interface crate takes `&mut Engine`.
8. **Keys to readers in the app.** Replace `interface_revision` and `refresh_shown_values` with
   `apply_change_set`. Done when the coordination slice passes in the app's own frame path.
9. **Every region on the tree, panels as data.** Done when `LayoutNode` has 0 uses and the condition
   slice passes.
10. **The retained renderer for the window.** Done when the heavy-window slice draws under 2 ms.
11. **Operations in the orchestrators.** Move the operator code out of `app-operators` into the engine
    orchestrator (engine work) and the interface orchestrator (value gathering), and remove the
    orchestrators' bridge dependencies. Done when `apps/melyth` names no `ffi-*` crate.
12. **Jobs never block the main thread.** Done when the bake slice holds interactions under 1 ms.
13. **The score.** `xtask architecture-score` and the slices on every build. Done when the gate prints
    each part out of 10.
