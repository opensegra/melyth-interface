# The tracer work: map the reference whole, then build it on Melyth's architecture

The plan, tracked by #2300 (the person, 2026-12-14 and 2026-12-15). It is the only plan.

The reference is a specification only:
- its source, read from `../blender` (`MELYTH_REFERENCE`, v5.2.2);
- its recorded behaviour, in `apps/melyth/reference/record/`.

Nothing of it is connected, mirrored, copied into the repository or rebuilt. The connected app, its bridge and
`blender-ui` were deleted on 2026-12-15 so that no work can route through them again.

## 0. The principle

**When every piece of the reference's code is mapped onto Melyth's architecture, the result cannot differ.**
- The only exceptions are the places where Melyth's architecture deliberately does something differently, each one
  a decision entry.
- So the tracer is a mapping and tracing plan: it is never done by comparing pictures and never by tuning until a
  screen looks right.
- Correctness comes from the mapping being complete, and from tests that run the mapped code.

The order below is fixed. Each step finishes before the next starts.

## 1. The architecture graph and its gate (first)

Melyth's architecture is a graph, and a gate checks that the code follows it. A score that counts names is not
proof (#2305).

Build `xtask architecture-graph`. It produces one directed acyclic graph (DAG) of Melyth, read from the typed code
(registries, the retained tree's builders, the operation table, the command kinds, the data-key fields, the
evaluation jobs), never from source text. Its nodes and edges:

| Layer | Nodes | Edges |
|---|---|---|
| Retained UI | window → workspace → area → region → panel → layout → widget; each widget's component kind | a widget **reads** its data keys; a widget **produces** a typed operation |
| Engine | typed operation → engine function → `Command` → data key; evaluated output → the keys it reads | an operation **writes** through commands; a command **publishes** keys; an evaluation **reads** keys |
| Coordination | data key → reverse index → reading widgets; part → its worker | a published key **reaches** its readers; a part **runs** on its worker |

The gate fails when the code breaks the architecture:
- a cycle anywhere;
- an edge against the layer ranks (`.claude/rules/architecture.md`);
- a widget with no read keys;
- a project write outside a `Command`;
- an operation whose published keys differ from the keys its commands write;
- a key with no route to its readers, or a refresh that reaches a node that does not read the key;
- an evaluation that reads every part instead of its keys;
- a main-thread wait on a job;
- an editor that is not its own part.

Alongside the static graph, heavy slice tests walk the real path and measure it, before merge (§6):
- widgets touched per change;
- instance bytes uploaded per frame;
- areas visited per turn;
- milliseconds per interaction and per draw;
- the heap's peak.

Any figure over budget fails the gate (1 ms, 2 ms, 130 MB). The graph is written to
`apps/melyth/docs/map/melyth-graph.tsv` so the mapping (§4) can point into it.

## 2. Fix #2301 to #2305 (second)

These are the gaps found by checking the running app. The graph gate of §1 is what proves them closed.
- **#2301:** every region of `apps/melyth` built on `InterfaceTree`.
- **#2302:** painting through `RetainedRegion`, damage only.
- **#2303:** published keys reach only the widgets that read them; no refresh by area kind; no redraw of every
  viewport after any event.
- **#2304:** evaluation by dependency, never a walk of every part; the main thread never waits on a job.
- **#2305:** the rating measured from the graph and the slices, not from names.

With them:
- **#2297:** the heavy slices within budget.
- **The test JSON:** one shared typed-`Action` test helper replaces the per-file JSON helpers in
  `crates/application/tests`. JSON stays only at JSON-RPC, MCP, file formats and the edge crates.
- **Editors as parts (#2300):** each reference `SpaceType` is its own part, with its own state, view state, panels,
  handling and worker; its modes (NODE_EDITOR: shader, geometry, compositor, texture; GRAPH_EDITOR: graph, drivers;
  FILE_BROWSER: file, asset; IMAGE_EDITOR: image, UV) are a typed mode enum the part owns. It is never a generic
  container whose kind is matched again at every call site, and never matched by a string.

## 3. The graph of the reference (third)

Before anything is mapped, build the reference's own graph from its source, so the work knows where to start and
how each piece maps. It is written to `apps/melyth/docs/map/reference-graph.tsv` (split by editor, each file under
1,000 lines), with nodes and edges of the same kinds as Melyth's graph in §1:
- **Editors:** every `SpaceType` (about 20 live) and its modes → regions → panels, menus, headers, popovers.
- **Layout:** each `draw()` → layout containers → the calls that place widgets.
- **Widgets:** each button with its type and the property or operator it binds.
- **Operators:** `poll`, `invoke`, `modal`, `exec` and every helper they call, down to the data each one reads and
  writes.
- **Properties:** the RNA setter and update callback, and the dependency tags they raise.
- **Evaluation:** the depsgraph relations, modifiers, nodes, constraints, drivers and animation.
- **Back to the interface:** the notifiers and redraw tags that bring the change back to the screen.

`tools/control-map/trace_controls.py` is the start: it lists the reference's 8,100 drawn controls. Extend it into
the graph builder; it reads the reference from `MELYTH_REFERENCE`.

### 3.1 The reference's interface toolkit

The reference uses no UI package. Its interface is its own toolkit:
- `source/blender/editors/interface`: 34 files, about 87,500 lines;
- windowing through its own GHOST layer;
- no imgui, Qt, GTK or similar in `extern/`.

Its building blocks, counted in 5.2.2:
- **49 button types:** `ButtonType` in `UI_interface_c.hh`;
- **76 layout templates** exposed to its scripts (`template_*` in `rna_ui_api.cc`);
- **8 layout containers:** row, column, split, box, grid_flow, column_flow, menu_pie, panel.

Melyth has 36 generic component kinds (`crates/interface/src/components/component_kind.rs`), and
`reference_button_roles.rs` maps button types to them.

The tracer counts every button type and template the reference actually draws, and maps each one to a generic
component:
- an existing component when it fits;
- otherwise a new generic component, used everywhere.

A component is never written for one editor. The count of kinds, and which are still missing, is part of the
tracking (§5).

## 4. Classify and map every piece (fourth)

Every node of the reference graph is classified, then mapped onto Melyth's graph.

**Classification:**
- **UI only:** layout, view state, drawing, navigation, hover, scrolling. It maps to panel data, components, the
  retained tree and view state. Nothing reaches the engine.
- **UI and engine:** an operator or a property edit, with its evaluation and its way back to the screen. It maps
  through every layer: widget → typed operation → engine function → commands → keys → evaluation → readers.
- **Engine only:** evaluation, file formats, render. It maps to kernels, commands, evaluated outputs and jobs.

A feature whose classification shows a new kind of control is the place to add a generic component (§3.1).

**Mapping:** each reference node gets its Melyth owner, using the table in `.claude/rules/architecture.md`:
- a typed operation and its engine function;
- its commands and the data keys it publishes;
- a panel row as data;
- a generic component;
- a retained-tree node;
- an evaluated output;
- a part and its worker.

Where Melyth's architecture deliberately differs (no global context lookups, no string dispatch, no JSON on the
control path, no redraw of whole regions, no per-editor widgets, the budgets), the mapping records the difference
and its decision entry. Behaviour still matches the reference. A reference defect is not repeated and gets its own
decision entry.

## 5. Track how much is mapped, then write the code

The mapping is tracked as data: `apps/melyth/docs/map/mapping-<editor>.tsv`, each file under 1,000 lines. One row
per reference node:
- `node`;
- `kind`: UI only, UI and engine, or engine only;
- `reference_chain`: `file:line` in call order;
- `reference_reads`, `reference_writes`;
- `melyth_owner`;
- `melyth_chain`: `file:line`;
- `component`;
- `decision`;
- `state`: mapped, written, proved.

`apps/melyth/docs/map/mapping-summary.md` is regenerated from these files. It reports, per editor and in total:
- the count of nodes mapped, written and proved;
- the generic component kinds needed and still missing;
- the measured pace.

**All of a pass's code is mapped before any of it is written.** When the mapping is complete, its code is written
wholesale through every layer at once: interface, engine and their coordination. There is no check, build or test
run while mapping or writing.

The passes follow what a person meets, one editor group each:
1. The splash, the top bar and the status bar.
2. The 3D viewport in Object Mode, with its gizmos and tools.
3. The viewport's other modes.
4. Properties.
5. The Outliner.
6. The timeline and the animation editors.
7. The node editors.
8. The remaining editors.

## 6. The check comes last

Only when a pass's code and its tests are mapped and written, in this order (D-16860):
1. One check of each changed crate: `cargo check -j 2 -p <crate> --all-targets --keep-going`.
2. Every error fixed in one pass.
3. The no-build gates alone, from `./target/debug/xtask`.
4. The PR opens. No build and no test run. Slice measurements are taken before merge; an architecture slice
   merges only if its measurement shows a benefit, not a cost.

Tests are pure code: Rust, headless, no window, no GPU and **never a screenshot**. A picture proves nothing about
a chain. Tests are generated from the mapping and the record, one data-driven binary per kind, never one
hand-written file per control:

| Test | Checks |
|---|---|
| Presentation | The region's retained tree, built from panel data in a recorded state, holds the control with the reference's label, kind, enabled state and value text. For a gizmo or overlay: its prepared draw data. |
| Interaction | The control's event produces the typed operation. `Performed.changed` holds the expected keys, the project holds the reference's values, and only the readers of those keys are invalidated. |
| Engine | The calculation against the reference's numbers, with evaluation, one undo step and save and load. |
| MCP and JSON-RPC | The same action through the tool gives the same keys and values. |

Expected values come from the record, or from a headless background run of the reference (the `reference-probe`
skill). Its comparison rules are `tools/control-map/operator_verdicts.py`.

**The tracer gate:** a node marked proved must have a passing test for every chain it touches. A ratchet lets the
count of proved nodes only rise, and the graph gate (§1) must pass.

## 7. Rules that hold throughout

- Latency, memory and the architecture come first: 1 ms per interaction, 2 ms per window draw, a 130 MB heap peak,
  every line placed by `architecture/TARGET-ARCHITECTURE.md`. A piece that cannot be built within them gets a
  decision entry, never a shortcut.
- Generic components only; a new kind of control is a new generic component used everywhere.
- Every editor is its own part. Every change reaches only its readers. Nothing walks the project or the tree.
- No comparison with pictures, no screenshots as evidence, and nothing reported working from reading code alone.
- `-j 2`; each worktree uses its own `target/`; no build and no test run (§6). Under 14 GB of free disk, prune
  the crate cache's entries unused for 2 hours (standing approval).
- The needed gate steps run alone; never the whole gate.
- The main agent deploys small agents part by part, each in its own worktree with files no other task touches;
  they write code and tests and never build (the person, 2026-12-17, #2300). Never touch another session's worktree.
- Commits carry no co-author line and no mention of AI. Stage by name.
- Every figure reported is measured, with the command that produced it.
