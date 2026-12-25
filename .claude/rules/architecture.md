---
paths:
  - "crates/**"
  - "apps/melyth/**"
  - "tools/**"
---
# Architecture: place every line before writing it

Working form of `apps/melyth/docs/architecture/TARGET-ARCHITECTURE.md`. Write new code to the target, never
to the old pattern beside it.

## The benchmark is a hard cap

1 ms per interaction, 2 ms per window draw, 130 MB heap peak. A piece of the architecture counts only when a
heavy CPU-bound slice test (dense meshes, modifier stacks, large scenes, large interfaces, bakes) is inside
the cap. A trivial case such as adding a cube proves nothing.

## The layers: name only what is below

| Rank | Layer | What goes there |
|---|---|---|
| 9 | app and edges | `apps/melyth`, `mcp`, `control`, `io-*`: the only places JSON or file bytes exist |
| 8 | renderer | retained region painting, viewport layers |
| 7 | interface | `interface-tree`, components, panels (data), keymap tables, view state, editors as parts |
| 6 | interface orchestrator | gathering an operation's values from the snapshot and view state; open (modal) operations |
| 5 | engine orchestrator | one function per operation, `perform(values) -> Performed`; availability; snapshot publication |
| 4 | engine | `Engine` of private parts; action application |
| 3 | evaluation and jobs | evaluated outputs keyed by the data keys they read; isolated jobs |
| 2 | document | data-block stores with typed ids; commands with inverses and written keys; the transaction |
| 1 | kernels | pure functions over typed inputs: geometry, mesh, curve, modeling, animation, physics, render |
| 0 | vocabulary | `data-keys`, `action-performed`, `operator-connection`, `action-values`, `project-values`, `actions` |

## Where does this line go?

| You are writing | It goes | Its shape |
|---|---|---|
| maths, geometry, an algorithm | a kernel (1) | pure function; never sees `Engine`, a transaction or the interface |
| a value an action carries | the vocabulary (0) | a plain type; never defined in a kernel or engine crate |
| a change to the project | a `Command` (2) | carries its inverse and the keys it writes; applied only through the transaction |
| something derived | an evaluated output (3) | declares the keys it reads; recomputed only when one changes |
| long work | an isolated job (3) | deadline and panic boundary; finishes as a `Performed` |
| a user-facing operation | the engine orchestrator (5) | `fn <operation>(engine, Values) -> Result<Performed, _>` |
| gathering values from context | the interface orchestrator (6) | reads the snapshot and view state; never `&mut Engine` |
| a control on screen | panel data (7) | component kind, field, operation and a compiled `Condition` |
| a new kind of control | a component (7) | stateless `measure` / `paint` / `hit` / `event -> Intent` |
| view state | the interface (7) | never a field of `Engine` |
| JSON, RPC, MCP, file bytes | an edge (9) | translates to the same operations |

## Never

- A dependency on an equal or higher rank.
- A write to the project outside a `Command` applied through the transaction.
- An id found by linear search, or a bare `u64` id in a new API.
- A cache without a budget that is released when nothing shows it.
- Re-deriving what did not change: walking every object, refreshing every area, rebuilding a region or
  the whole window. Changes arrive as data keys and reach only their readers.
- `&mut Engine` in an interface crate; interface state in the engine.
- JSON between parts of the application; an operation, field or condition as a string.
- `LayoutNode` or a per-editor widget in new code; a widget without its read keys; a component with state.
- A `PanelRow` built in code. Every row of every panel, menu, header bar and popover is loaded from the recorded
  panel tables (`crates/interface/src/panels/`) and drawn by a generic component; an editor only supplies values.
  *Gate: `hand-built-rows`.*
- Loosening a slice's budget, a test's comparison, or adding a line to a `known` list (they only shrink).
- A crossing between engine, interface and site outside the contract and the shared GPU packages
  (`[repositories] shared-packages`: `melyth-render`, `melyth-render-core`): a dependency, an import, a module
  only the interface reads, a repository path, a decision or a gate spanning two repositories. The shared
  packages are not the contract; wgpu stays out of the contract. *Gate: `repository-sides`.*
- A branch on an area kind (`ScreenEditor`, `AreaFamily`) outside its owner. *Gate: `area-kind-branching`.*
- Painting a whole draw list into a window (`paint_whole_list` outside the painter); a window paints through its `RetainedRegion`. *Gate: `whole-window-painting`.*
- A wait for evaluation or a sleep outside a test. *Gate: `source-rules` (`evaluation-wait`).*

## Settled design answers

- Ranks are per crate. A dependency on an equal or higher rank is a violation; fix it by moving the shared
  concept down, never by re-ranking.
- Value types live in layer 0 (`action-values`, `project-values`). The action crates depend only on layer 0.
- One type per concept, placed by who uses it (D-21655). A type only the interface uses lives in the interface
  and is never in an engine crate. A type the engine and the interface both need is defined once, in the engine,
  and reaches the interface only through the contract crate generated from the engine's own types (a client
  generated from its service's description, #2704); never a copy on either side. The generated contract is
  compiled Rust called in process: no serialisation, no schema read at run time, no added latency. Check where
  each type is imported from; one name can exist in many crates.
- The three repositories are folders side by side, each with its own git history (D-22212): `maker` (engine,
  contract, shared packages, engine and connection tools, gates), `melyth-interface` (app, interface crates,
  interface tools) and `melyth-site` (site). Until #2697 the interface reaches `maker` only by path dependencies.
  The two new repositories go on GitHub only when the person says so.
- After the split each repository's `CLAUDE.md` holds that repository's target architecture itself, read on
  every call; a separate architecture document is a reference, never the rule (D-21656).
- JSON: keep the `Serialize`, `Deserialize` and `JsonSchema` derives. Use `json!` only in edge-crate tests,
  glTF and xtask. `serde_json` is never a normal dependency of an engine crate (D-12340).
- Typed presses: input becomes `Intent { OperatorId, values }`. No control id or operator string is matched
  during an event.
- An editor is its own part only with its worker. One part per reference `SpaceType`, with a typed mode enum
  it owns (node, graph, file, image editors). Never re-match a kind at call sites or match a name string.
- Evaluation runs off the main thread. The viewport shows the last finished result. Tests wait for the
  job's `Performed` (`Engine::wait_for_evaluation`); the main thread never waits.
- Regions move onto the tree as one whole. Done when `LayoutNode` has 0 uses.
- "Mapped" means an owner on the target architecture. An owner in old code does not count.
- Short `use` imports at the top of the file; never inline `melyth_x::a::b::Type`. Generators too.

## How it is checked

The compiler first: private fields, the transaction's write token, typed ids, `Performed`'s private fields,
`add_widget`'s read keys, exhaustive matches over `Action` and `OperatorId`. Then the gates:
`architecture` (crossings and cycles), `static-graph`, `control-path-json`, `control-id-matching`,
`layout-nodes`, `hand-built-rows`, `repository-sides`, `area-kind-branching`, `whole-window-painting`,
`project-mutation`, `one-type-per-concept`, `source-rules`. `architecture-score` fails on any heavy slice over its
budget. `xtask architecture-graph` and
`architecture-score` (the heavy slices) compile the engine, so they run only in a run's final re-evaluation.
