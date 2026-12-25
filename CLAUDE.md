# CLAUDE.md: melyth-interface (the app and its interface)

Melyth's app and interface: the retained tree, components, recorded panels, editors as parts, the window
renderer and the composition root. It reaches the engine in `../melyth-engine` only through the generated contract,
by path dependencies until #2697 (D-22189), so both
folders sit side by side.

## What this repository holds

- `apps/melyth`: the app. `src/engine_start.rs` is the composition root, the one place that starts the engine
  and downcasts the host.
- `crates/`: `interface`, `interface-orchestrator`, `interface-draw`, `screen`, `hosting`, `control`.
- `tools/`: `glyph-raster`, `interface-latency`, `interface-theme`, `repaint-sweep`, `ui-shots`.

## Architecture

1. **One retained tree per window** (`crates/interface`, `InterfaceTree`): `Window → Workspace → Area → Region →
   Panel → Layout → Widget`, each node with a stable id, read keys, a rectangle and revisions.
2. **Data keys:** each action publishes `(owner id, field)` keys; a prepared reverse index reaches only their
   readers. Nothing walks the tree or rebuilds a region.
3. **Generic components** (`ComponentKind`): stateless `measure`, `paint`, `hit` and `event → Intent`.
4. **Panels are data:** every row of every panel, menu, header bar and popover is loaded from the recorded tables
   (`../melyth-engine/crates/engine/reference-record/panels/` and `crates/interface/data/interface/panels/`).
   *Gate: `hand-built-rows`.*
5. **Retained renderer:** one surface per window, per-widget GPU ranges, damage-only drawing.
6. **Parts:** each editor prepares its draw data on its own worker and restarts alone.
7. **The engine is the server:** typed actions in through the contract, read-only snapshots out.

| Rank | Layer | What goes there |
|---|---|---|
| 9 | app and edges | `apps/melyth`, `control`: the only places JSON or file bytes exist |
| 8 | renderer | retained region painting, viewport layers |
| 7 | interface | `interface-tree`, components, panels (data), keymap tables, view state, editors as parts |
| 6 | interface orchestrator | gathering an operation's values from the snapshot and view state; open operations |

## Never

- `&mut Engine` in an interface crate, or an engine type reached outside the contract. *Gate: `repository-sides`.*
- A `PanelRow` built in code, a per-editor widget, a component with state, `LayoutNode` in new code.
- A control id or operator string matched during an event; input becomes `Intent { OperatorId, values }`.
- A branch on an area kind outside its owner; painting a whole draw list into a window.
- A main-thread wait.

## Priority, every turn

1. **Budgets:** every interaction under 1 ms, a window draw under 2 ms, heap peak under 130 MB. They are
   tests, split into one slice per part (D-11970). A worse measurement is fixed before new work.
2. **Architecture:** every line is placed by `apps/melyth/docs/architecture/TARGET-ARCHITECTURE.md`, in
   its working form, `.claude/rules/architecture.md`.
3. **The reference is a specification only.** Read its source from `../blender` (`MELYTH_REFERENCE`) and
   its behaviour from the record: operators in `../melyth-engine/crates/engine/reference-record/`, the interface in
   `apps/melyth/reference/record/` (D-21916). Never connect, copy, mirror or rebuild it in the repository.
4. **The newest decision of the person wins.** Record it in the owning rule file and a decision entry the
   same day. Delete the rule it replaces; never stack "superseded" notes.

## Working method (D-21618)

- One session writes everything itself. Start agents only when the person asks for them (`melyth-agents` skill).
- Work in a worktree on a branch from `origin/main`, never in the main checkout. One batch is one PR.
- Per batch:
  1. Write all the code and its tests.
  2. Run one `cargo clippy -j 2 --all-targets --keep-going --message-format=short -p <each changed crate>`.
     The result must be 0 errors and 0 warnings. Fix every error in one pass.
  3. Run the gates that cover the change (`../melyth-engine/tools/bin/gate <steps>`) and the `--check` of every generator
     whose output it touches.
  4. Run only the test programs and filters that the batch's issues name
     (`cargo test -j 2 -p <crate> --test <program> <filter>`).
  5. Commit, push, open the PR. Never merge it; the person merges.
- Never run a workspace-wide build or test, the whole gate or `xtask run` except in a run's final
  re-evaluation.
- Every bug fix comes with a regression test. Tests are pure code, never screenshots.

## The plan

`apps/melyth/docs/TRACER.md` (#2300) is the only plan.

## Done, per control (TRACER §9)

A passing test for every chain: presentation; interaction; engine with one undo step plus save and load;
back to the interface refreshing only the key readers; MCP and JSON-RPC. Its own budget proof. A decision
entry for each reference defect not repeated.

## Budgets

Every interaction under 1 ms, a window draw under 2 ms, heap peak under 130 MB.

## Commands

```bash
export PATH=/opt/homebrew/opt/rustup/bin:$PATH
cargo clippy -j 2 --all-targets --keep-going --message-format=short -p <crate>    # from melyth-interface/
cargo test -j 2 -p <crate> --test <program> <filter>
../melyth-engine/tools/bin/gate <step>
```

Both repositories build into `../melyth-engine/target` (`.cargo/config.toml`).

## Where detail lives

`.claude/rules/workflow.md` (always), `architecture.md` and `rust.md` (`crates/`, `apps/`, `tools/`), `handbook.md`
(`handbook/`). The gates, generators, ID blocks and skills are in `../melyth-engine`.
