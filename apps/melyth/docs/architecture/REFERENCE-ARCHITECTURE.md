# The reference application's architecture, measured (2026-12-12)

Figures from `python3 tools/architecture-measure/measure_reference.py apps/blender/source/blender
apps/melyth/docs/architecture/reference-measured.md` (text matches per call kind; the per-area table is in that
file).

## 1. Size

3,672 C/C++ files, 2,365,715 lines; 2,409 files include engine headers. Python interface: 122 files in
`scripts/startup` with 726 Panel, Menu, Header and UIList classes.

## 2. Its systems

| System | Directory | What it does | Melyth's counterpart |
|---|---|---|---|
| Data | `makesdna` | plain structs for every data block | `crates/document-tools*` (the project model) |
| Property layer | `makesrna` (193 K lines) | names every field, get/set, 337 update callbacks | property paths (`properties-property-tools`) and actions |
| Kernel | `blenkernel` (321 K) | operations on data | engine crates (modeling, editing, geometry, …) |
| Evaluation | `depsgraph`, `modifiers`, `nodes`, `geometry` | evaluated scene | `crates/nodes*`, `modifiers*`, `nodes*` |
| Operators | `editors/*` + `windowmanager` | 2,192 registrations: poll, invoke, exec, modal | the engine orchestrator's named functions |
| Window manager | `windowmanager` (54 K) | events, keymaps, operators, notifiers, files | Melyth's app loop, keymaps, interface orchestrator |
| Interface | `editors/interface`, `editors/screen`, `space_*` | widgets, regions, 80 C panel registrations, 179 region draw callbacks | retained tree, components, panels as data |
| Python interface | `scripts/startup/bl_ui` | 726 interface classes reading `bpy` | panels as data generated from the interface record |
| Drawing | `draw` (117 K), `gpu` (68 K) | viewport and region drawing | retained renderer, viewport layer, `render*` |
| Undo and files | `editors/undo`, `blenloader` | memfile undo, `.blend` | `project/history/action_transaction.rs`, `io*` |

## 3. How it is wired

event → keymap → operator (`poll`, `invoke`, `exec`, `modal`) → kernel calls (26,274) → depsgraph tag
(2,150) → notifier (2,770) → regions redraw (179 draw callbacks) → panels (80 C, 726 Python) lay out by
reading the property layer → widgets. A widget edit writes the property layer directly (677 property
writes) → update callback (337) → depsgraph tag → notifier. Undo (236 calls) and files (1,148 calls) go
to their own systems. The interface reads data directly: 5,716 context reads, kernel calls from every
editor.

## 4. Where it differs from Melyth's architecture

- A notifier is a broad category ("the scene changed"); Melyth publishes the exact changed data keys.
- Its panels re-run their Python `draw()` on every redraw; Melyth's panels are data whose conditions
  are data keys.
- Its interface writes data directly; in Melyth every change is a typed action through the engine
  orchestrator, one undo step.
- Its interface and engine share one address space and call each other freely (2,409 files include
  engine headers); Melyth's interface and engine meet only at the orchestrators.
