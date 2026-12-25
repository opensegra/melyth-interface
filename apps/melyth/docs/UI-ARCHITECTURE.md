# Melyth's interface and engine architecture: design, evaluation and benchmarks

Written 2026-12-09, before any of it is built, for decision by the person. Every figure names how it was
measured. "Prototype" means a standalone benchmark of the design's algorithm, run with `rustc -O --edition 2021 <file>` (the prototype files were deleted on 2026-12-15); it is evidence for the design, not the implementation.

## 1. What was measured before designing

**The reference (one background copy, `redraw_timer`, 2560×1600 Retina):**

| Main area editor | Region redraw, CPU ms | Whole window, CPU ms |
|---|---:|---:|
| 3D viewport | 1.13 | 23.77 (first, shaders warming) |
| Properties | 0.06 | 1.15 |
| Outliner | 0.24 | 0.97 |
| Shader nodes | 0.35 | 2.32 |
| Image | 0.36 | 1.67 |
| Preferences | 0.01 | 3.67 |

The reference is **not slow to draw**. Its cost is memory: 716 MB at rest, 514 MB of it GPU. Its window
surfaces alone are 103 MB: three in flight, 16-bit float, at 2560×1600 (3 × 32.8 MB = 98 MB computed).
Every region also draws into its own offscreen buffer. A redraw is always a whole region: its blocks are
thrown away and rebuilt by running the panels' Python `draw()` again (`ED_region_tag_redraw`); one
property change redraws whole regions in several editors through notifier categories. It has 50 button
types (`ButtonType`, `UI_interface_c.hh:539`).

**Melyth's interface today (`main`, surveyed file by file):**
- a fixed hierarchy of typed structs (18 editor kinds in one enum), not a component tree; 3 generic
  components exist; the planned `interface-components` package does not;
- one global revision counter; 15 call sites throw away the whole window's painting;
- every paint rebuilds every GPU instance of the window (144 bytes each) and uploads the whole buffer;
- release builds abort on panic; no worker threads; no watchdog;
- the Rust host has windows, events, menus and Metal layers, but not text input and IME, clipboard,
  drag and drop, accessibility, the save panel or a display link — the deleted Swift host (D-11971) did those;
- at rest 165–209 MB against a 70 MB ceiling and the 130 MB invariant.

So the earlier work missed its benchmarks for a structural reason: it re-derives and repaints far more
than a change touches, and nothing in it is isolated.

## 2. The tree

One retained tree per window, in an arena of plain nodes (no pointers, no per-node allocation):

```
Window ─ Workspace ─ Area ─ Region ─ Panel ─ Layout (row / column / split / box / grid / flow) ─ Widget
                                  └─ Viewport layer (3D, image, node canvas: drawn by its own renderer)
```

Each node holds: a stable id (index + generation), kind, parent / first child / next sibling, a handle to
its props (plain data), the data keys it reads, its laid-out rectangle, three revisions (content, layout,
paint), its range in the region's instance buffer, its hit shape, and the **part** it belongs to.
Prototype size: 48 bytes per node.

**Data keys.** The engine publishes, after every action, the set of keys it changed: (owner id, field).
A prepared reverse index maps each key to the nodes that read it (invariant 3). Nothing walks the tree to
find what changed.

## 3. The components

One generic component per kind of control, each a pure function of its props and its state:
`measure(props, constraints) → size`, `paint(props, rect, state) → instances`, `hit(props, rect) → shape`,
`event(props, state, event) → intent`. Components own no state; widget state (hover, press, focus, edit
text) lives in the node. The reference's 50 button types fold into these kinds:

| Component | Covers the reference's |
|---|---|
| Button, IconButton, MenuButton | But, ButMenu, Pulldown, Popover, Extra |
| Toggle (check, icon, push) | Toggle, ToggleN, IconToggle, IconToggleN, ButToggle, Checkbox, CheckboxN |
| ChoiceRow, ChoiceMenu, SearchMenu | Row, Menu, SearchMenu |
| NumberField, Slider | Num, NumSlider |
| TextField | Text, TextBox |
| ColourSwatch, ColourWheel, ColourCube, ColourRamp | Color, HsvCircle, HsvCube, ColorBand |
| CurveEditor, ProfileEditor, VectorBall | Curve, CurveProfile, Unitvec |
| ListView, TreeView, GridView | ListBox, ListRow, ViewItem, PreviewTile |
| Picture, Histogram, Waveform, Vectorscope, TrackPreview | Image, Histogram, Waveform, Vectorscope, TrackPreview |
| Label, Separator, Spacer, Grip, Decorator, Progress | Label, Sepr, SeprLine, SeprSpacer, Grip, Decorator, Progress |
| KeyCapture | KeyEvent, HotkeyEvent |
| Tab, ScrollBar, PanelHeader | Tab, Scroll, Roundbox |
| NodeSocket | NodeSocket |

**Panels are data.** A panel is a declarative description: rows of components bound to data keys, with
conditions on data keys (what the reference's Python `draw()` decides at run time). Descriptions are
generated from the reference's panels and checked against its finished interface recorded in every
fixture state. A condition flip rebuilds only that panel.

## 4. Invalidation: the blast radius

| What changed | What is redone | Prototype cost (2,000 / 20,000 / 200,000 widgets) |
|---|---|---|
| a value, same size (number, toggle, colour) | the reading widgets' instances, rewritten in place | 0.14 / 0.39–0.44 / 1.9 µs |
| hover, press, focus | that widget's instances | same path |
| a value that changes a widget's size, or a panel's condition | that panel, then positions below it in the region; only moved widgets repainted | 4.3 / 25–26 / 241–245 µs |
| scroll | the region's translation uniform; no instance rewritten | — |
| resize of an area | that area's regions laid out | — |
| for comparison: the reference's model, the whole region rebuilt | every widget of the region | 24–25 / 93–96 / 1,492–1,524 µs |

Cold build, layout and paint of the whole window: 0.26–0.28 / 2.39–2.51 / 27–28 ms. Memory of the tree
plus its instances: 752 bytes per widget (48-byte nodes, 40-byte instances, ~18 instances per widget) —
**1.5 MB for 2,000 widgets**. The tree is not where memory goes.

## 5. Rendering

- **One interface surface per window**, see-through, with viewport layers under it (already D-11427).
  No offscreen buffer per region.
- **8-bit sRGB interface surface; 16-bit float only on a viewport layer that shows HDR content.**
  At 2560×1600 one surface is 16.4 MB at 8 bits and 32.8 MB at 16 bits; two in flight are 32.8 MB or
  65.5 MB. This single choice is half of the memory budget (section 8). Proposed decision, replacing
  D-11713 for the interface layer.
- **At most two drawables in flight** (Melyth already asks for a frame latency of 1).
- **Instances retained per region** in one GPU buffer with a stable range per widget; a change writes only
  its range; the frame draws only inside the union of damaged rectangles; no damage, no present.
- **One glyph atlas and one icon atlas per process**, shared by all regions (today there are two glyph
  atlases). Pictures and previews live in a budget with eviction when no region shows them (the reference
  keeps ~150 MB of asset previews after its browser closes).

## 6. Parts, isolation and restart

A **part** is an editor in an area, or a service (previews, file listing, thumbnails). Every node belongs
to one part. The engine is the server; parts are its clients — the same relation as the Dock to the
window server, which is why `killall Dock` restores the Dock without losing anything.

- Each part prepares its draw data **on its own worker**; the main thread only applies finished results,
  composes and presents (invariant 6).
- **Panic:** caught at the part boundary (`catch_unwind`); the part is restarted; the others keep
  drawing. Requires `panic = "unwind"` in release (today `abort`). Proposed decision.
- **Hang:** a part that misses its deadline is abandoned: its generation is bumped so a late result is
  ignored, and a fresh worker restarts it.
- **GPU fault:** each part's GPU work runs in its own error scope; its resources are dropped and recreated.
- **Restart** = drop the part's state and GPU resources and rebuild from the engine's snapshot plus the
  part's saved view state (scroll, selection, open panels). The person can also restart a part by hand
  (a menu entry and a shortcut), like `killall Dock`.
- **The limit, stated plainly:** a thread that is deadlocked or spins without checking its cancel flag
  cannot be killed inside a process, only abandoned. So part code is written to be cancellable and never
  holds a lock another part needs; the last resort is restarting the whole interface process while the
  engine's state survives through its journal.

**Prototype (5 parts, main loop at 120 Hz for 600 frames, one panic and one hang injected at a time, then
two at once):** every faulty part was detected (panic on the next frame, hang at its 50 ms deadline) and
restored in 10.4 ms; the main thread's worst work in any frame was 42 µs; the other parts never stopped
drawing. The same program built with `panic = "abort"` died on the first panic (exit 134).

## 6a. Engine isolation (approved by the person 2026-12-09)

The engine is built on the same principle as the interface parts: a failure stays where it happened.

- **Evaluation is a job.** Modifiers, geometry nodes, simulation steps, viewport drawing, importers and
  renders are pure work: data in, result out. Each runs as its own job, per object or per node tree,
  behind a panic boundary and a deadline. A failed job leaves that object in a visible "failed — retry"
  state; every other object, the scene and the interface carry on. (In the reference a crashing modifier
  takes down the whole application.)
- **Every action is a transaction.** An action applies its commands one by one and records each; if it
  fails halfway, the recorded commands are reverted in reverse order and the project is exactly as it was
  before the action. Melyth already applies every action as commands with undo (D-1054, D-11723), so the
  revert uses the same records.
- **The journal.** Finished actions are journaled, so even a restart of the whole process reopens exactly
  where the person was.
- **Rejected: the engine in its own process.** It would copy or serialise data between processes
  (invariant 2) and hold a second copy of the scene (invariant 7).

**Prototype (engine isolation):**

| Measured | Result |
|---|---|
| 64 objects × 32,000 points, plain vs each job isolated (panic boundary + deadline) | 2.83 ms vs 2.60 ms: no measurable cost |
| one modifier panics, one hangs | 62 of 64 evaluated; the two named ("panicked", "missed its deadline"); done at the 100 ms deadline |
| action failing at 75%: 10 / 1,000 / 100,000 commands | undone to a project identical to before (hash) in 39 µs / 68 µs / 2.4 ms |
| the same action succeeding | 0.6 µs / 17 µs / 1.6 ms |

## 6b. Render resume (approved by the person 2026-12-09)

A render that fails, crashes or is stopped continues **exactly** where it stopped, and the finished image
is identical to one that never stopped.

**Why it is exact in Melyth:** every sample is drawn from a fixed scrambled Sobol sequence keyed by
pixel and sample number (`crates/render/src/pathtrace_core/path_sampling.wgsl`), and the path tracer
already counts from a `first_sample` (`path_tracer.rs:673`). Continuing at sample N draws exactly the
samples an uninterrupted render would have.

**A checkpoint holds:** the film's accumulated buffers (already read back by `path_film_readback.rs`),
the samples done, the adaptive-sampling state and the path-guiding training state; for an animation,
the frames finished. It is written atomically (write, then rename) **off the render thread, on a time
interval**, so the work lost is at most one interval. The person can also stop a render on purpose and
resume it later.

**Prototype (render resume, 960×540, 64 samples, checkpoint every 8):**

| Measured | Result |
|---|---|
| uninterrupted, no checkpoints | 1,928 ms |
| uninterrupted, 8 checkpoints of 7.9 MB | 2,011 ms (+4.3%), 13.3 ms per checkpoint |
| killed for real at sample 37 (exit 134), resumed | from sample 32; checkpoint loaded in 2.6 ms; **image bit-identical** to the uninterrupted one |
| killed before the first checkpoint | starts from 0; image identical |

At 4K a checkpoint is 133 MB, so checkpoints are taken by time (for example every 30 s) and written by a
background thread, keeping the cost under 1%. **To measure on the real path tracer:** read-back time of the
film and the size of the guiding state.

## 7. GPU and process measurements

`crates/interface/examples/interface/render_interface_painter/partial_update_bench.rs`, Metal on this Mac, run twice:

| Footprint of one process | MB | Added |
|---|---:|---:|
| the process alone | 1.3 | |
| with a wgpu device | 23 | +22 |
| plus two 2560×1600 8-bit surfaces, drawn into | 71 | +48 (32.8 by arithmetic; the rest is very likely the driver's one-time allocations on the first draw, since this pair was drawn first) |
| plus two 2560×1600 16-bit float surfaces | 134 | +63 (65.5 by arithmetic) |

| Per change (200 changes averaged) | Bytes uploaded | CPU ms | Change to GPU done, ms |
|---|---:|---:|---:|
| 2,000 widgets, today's model (whole window rebuilt, 144-byte instances) | 5,184,000 | 0.67–0.69 | 1.14–1.20 |
| 2,000 widgets, proposed (one widget's range, 40-byte instances) | 720 | 0.035 | 0.23–0.27 |
| 20,000 widgets, today's model | 51,840,000 | 6.1–6.6 | 9.1–9.8 |
| 20,000 widgets, proposed | 720 | 0.031 | 0.20–0.21 |

Today's model grows with the window and breaks the 1 ms budget around 2,000 widgets; the proposed model is
flat. **Process isolation is rejected by measurement:** every process holding a GPU device costs 23 MB
before drawing anything, so five isolated parts would cost 115 MB.

## 8. The memory budget (130 MB peak, invariant 7)

| Item | 8-bit design | 16-bit float | How known |
|---|---:|---:|---|
| Process with its wgpu device | 23 MB | 23 MB | measured |
| Interface surfaces, two, 2560×1600 | 33–48 MB | 63–66 MB | measured and arithmetic |
| One 3D viewport layer, 2359×1338, two | 25 MB | 50 MB | arithmetic |
| Glyph and icon atlases, one each | ~5 MB | ~5 MB | `glyph_atlas.rs` limits |
| Tree and instances, 2,000 widgets | 1.5 MB | 1.5 MB | prototype |
| **Before any scene data** | **88–103 MB** | **142–146 MB** | |
| Left for engine data at the 130 MB peak | 27–42 MB | none | |

**Verdict:** the 130 MB peak is reachable only with 8-bit interface and viewport surfaces when no HDR is
shown, which is why that is the default. With 16-bit surfaces the fixed costs alone exceed 130 MB. The
engine's own share (209 MB at rest today, 70 MB ceiling) must come down to the 27–42 MB left, so the
engine's memory work is part of the benchmark, not after it.

## 9. What Melyth lacks, and what it is built from

| Needed | Today | Built from |
|---|---|---|
| Generic node and component types | absent (fixed structs, 3 components) | section 2–3; the 156 `lay_out_*` functions fold into components |
| Revisions per data key | one global counter | engine change sets (section 2) |
| Retained instances, damage rectangles | whole window per paint | section 5 |
| Panels as data, checked against the record | per-editor Rust code | generated from the reference's panels |
| Spatial hit index, prepared keymap live set | linear scans, per-press `HashSet` | section 3 |
| Parts, workers, isolation, restart | none | section 6 |
| Host: IME, clipboard, drag and drop, accessibility, save panel, display link | the deleted Swift host only | the Rust host in `apps/melyth` |

## 10. Decisions: fixed, or the person's preference

| Choice | Fixed or preference | Why |
|---|---|---|
| Interface surface 8-bit or 16-bit float | **preference**, default 8-bit | a real trade: 16-bit gives smoother gradients and HDR colour; 8-bit saves 32.8 MB at 2560×1600; switching is a cheap surface reconfigure; the default must meet 130 MB |
| Preview memory budget | **preference**, default within the budget | more previews kept means faster browsing and more memory |
| Render checkpoint interval | **preference**, default by time | shorter loses less work on a failure, costs more writes |
| `panic = "unwind"` in release | **fixed** | isolation is impossible without it (the prototype under `abort` died on the first panic); its binary-size and speed cost is measured before it lands |
| Panels as data | **fixed** | internal; it is how exactness and speed are reached |
| Parts restart automatically on a panic or hang | **fixed**, plus a "restart this editor" command for the person | the Dock idea; none of the reference's editors survive a crash |
| Engine jobs isolated, actions transactional | **fixed** | approved by the person 2026-12-09 |
| Render resume | **fixed** | approved by the person 2026-12-09 |
