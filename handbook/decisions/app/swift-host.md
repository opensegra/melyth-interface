# Decisions: the Swift host (deleted)

## D-11971 · The Swift host is deleted; the apps are Melyth's own and the connected reference app
**Where:** apps/melyth

The person, 2026-12-09: "deleting the swift would be a better thing ... only keep the app which are
necessary, like the Melyth and the Blender." `apps/macos` (1,254 files, about 300 k lines) is deleted on
the transition branch, ahead of Part 6, instead of being kept until Rust's own host replaces it. The
transition (`apps/melyth/docs/TRANSITION.md`) is the only plan; its §7 question 3 is answered by this entry:
the Swift host is gone from this branch now, and Part 6 builds the Rust host without it.

Every earlier decision whose code lived only in `apps/macos` names this page in its `**Where:**` line:
the constraint it records described Swift code that no longer exists, and binds nothing until a part
brings the behaviour back in Rust, where it is decided again against the interface record (D-11969).

The tooling that still reads `apps/macos` (the Swift mirror generators, the Swift format, design,
input-source and pointer-row gates, `tools/bin/melyth`, `run.sh`) is removed or repointed in its own
change; until then those gate steps fail by construction, not by a defect in the code they check.

## D-11975 · The tooling stops reading Swift; what only the Swift host drew arrives with #2241
**Where:** tools/xtask/src/gate_run/run_order.rs, tools/xtask/src/main.rs, tools/blender-inventory/arrivals.toml, reference-parity-baseline.json, handbook/operator-controls.toml

The gate steps that existed only for `apps/macos` are deleted with their commands: `swift format
lint`, the Swift build, relink and client and workspace checks, `swift-actions`, `mirror-types`,
`design`, `input`, `controls`, `shell-decisions`, the C-module import check, `app` and `release`, the
Xcode string catalogue and its Crowdin file, and the Swift phases tool. The steps that checked Swift
and Rust keep their Rust half: `brand`, `drawn-glyphs`, `punctuation`, `naming`, `sizes`, `phases`,
`ffi-json-keys`, `arrivals` and `done`. The generators that wrote Swift beside a table keep the table:
`blender-menus` and `blender-panels` write `crates/interface*`, and
`operator-descriptions` becomes `tool-tables`, which writes the two `crates/operators` tables. The
launchers (`tools/bin/melyth`, `melyth-agent`, `record-operators`) and the background copy build
`apps/melyth`.

Sixty rows of `handbook/operator-controls.toml` named Swift files as what drew their control; they are
removed, and 22 reference operators and 12 menu properties that only those files reached are no longer
drawn. They are not hidden: each names #2241 in `arrivals.toml`, so its row shows disabled, and
`reference-parity-baseline.json` holds the 22 operators by area. They come back with the part that
owns their editor (`apps/melyth/docs/TRANSITION.md`): Part 2, the 3D view's `view3d.cursor3d`,
`interactive_add`, `rotate`, `ruler_add`, `select`, `smoothview`, `view_center_pick`,
`gizmogroup.gizmo_tweak` and `object.geometry_node_tree_copy_assign`; Part 3, `mesh.polybuild_face_at_cursor`,
`brush.stencil_control` and `paintcurve.cursor`; Part 4, `outliner.lib_relocate` and the twelve
animation-editor and file-browser menu properties; Part 6, `screen.area_join`, `screen.edge_merge`,
`file.filepath_drop`, `ui.drop_color`, `ui.drop_material`, `ui.drop_name`, `wm.drop_blend_file`,
`wm.lib_reload` and `wm.lib_relocate`. Each part lowers the baseline as it delivers them.

## D-42 · run.sh forces the relink and ships the MCP adapter inside the app
**Where:** handbook/decisions/app/swift-host.md

`apps/macos/run.sh` builds the engine and the shell, wraps them in `Melyth.app` and opens it. It
needs only the Xcode Command Line Tools (Swift 6, the macOS 26 SDK) and Rust; `CONFIG` picks the
Swift configuration and `NO_OPEN=1` skips opening the app.

- SwiftPM does not know the app depends on `libmelyth_ffi.a`, so when only Rust changed it would skip
  the link and ship the previous engine. The script deletes the built executable first to force
  the link.
- The icon is drawn by `Icon/make-icon.swift`; the `.icns` is regenerated only when that script is
  newer than it.
- `melyth-mcp` is copied into `Contents/MacOS`, so its path is stable for `claude mcp add`.
- The bundle is recreated on every run, so the script re-registers it with Launch Services;
  otherwise the Dock keeps showing a stale icon. (F-9)

## D-915 · Timing checks measure the thread's CPU time, the fastest of several runs
**Where:** handbook/decisions/app/swift-host.md

**Why.** #851: `MelythWorkspaceChecks` timed the menu search index once, by the wall clock, and
failed a gate at 20.4 ms. The same tree measured 1.2, 19.4 and 1.8 ms straight after. With up to
seven sessions building on this Mac, a load average of 10 to 30 is usual, and one wall-clock sample
of a 1–2 ms task measures how long the thread waited to be scheduled, not what the code costs. It
is the shape #587 (D-620) and #805 removed elsewhere.

**One measurement for every timing check.** `fastestThreadCPUTime(runs:of:)` runs the work several
times and keeps the least CPU time the calling thread spent on it
(`clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID)`):
- **CPU time leaves out preemption.** A thread that waits for a core accrues none, so the
  scheduler drops out of the number.
- **The fastest run leaves out what CPU time still counts**: cache and frequency effects of a
  busy machine. A real regression raises every run, so the fastest still shows it.
- The keymap parse (D-620) and the Outliner tree (D-578) took the fastest of three wall-clock runs,
  each with its own copy of the loop. Both use the helper now, so the three checks measure one way.

**What it guards.** The index still has a 20 ms budget, about ten times its cost. It now takes the
fastest of five runs. Under a load average of 20, five runs of the whole checks binary read 1.6 to
2.2 ms. With `MenuSearchIndex.entries(under:)` made to walk its menus fifteen times, it read
30.6 ms and failed. Doubling the walk, as the issue suggested, stays far under the budget, so a
change that only doubles the index is not something this check catches.

## D-1102 · Melyth runs with malloc's large-block cache off
**Where:** handbook/decisions/app/swift-host.md

**Why (#343).** On macOS 26 the system allocator keeps freed blocks over about 1 MB mapped and dirty,
so they stay in the footprint. Typical cases are a decoded image row buffer, an encoded screenshot
and a read-back frame. `malloc_zone_pressure_relief` returns them on earlier systems; here it
returns 0 and frees nothing (measured with a standalone program: 60 MB freed stayed at 60 MB).

After one window screenshot, a copy with two 12 MP references held 77 MB of these blocks
("MALLOC_LARGE (empty)" in `vmmap`). Its footprint went from 137 MB to 225 MB and stayed there.

**What.** `run.sh` writes `LSEnvironment` `MallocLargeCache=0` into the app's Info.plist, so
LaunchServices starts every Melyth with it, however it is opened. A freed large block goes back to
the system at once. The same window screenshot now leaves the footprint at 138 MB, and four
off-screen views add nothing (+8 MB before).

**Cost.** A large allocation maps fresh pages instead of reusing cached ones. A 10 s drag at 60
transforms a second used the same CPU either way (5.06 s against 5.05 s), and its slowest step was
8.6 ms against 15.0 ms.

## D-1211 · Check programs keep their settings in fixed suites, cleared when a run starts and ends
**Where:** handbook/decisions/app/swift-host.md

**Why.** The workspace checks named twelve settings suites after their process id
(`melyth.workspace.regions.<pid>` and so on) and emptied only some of them at the end.
`removePersistentDomain` empties a suite but leaves its file, so every run added up to twelve files
to ~/Library/Preferences: 5,488 had piled up by 2026-10-12.

**What.** Each suite has a fixed name, `melyth.workspace.<part>`, listed once in `CheckSuites`, and the
program clears every one before the checks and again after them. A run therefore leaves at most one
empty file per suite, the same twelve every time, as the client checks already did with their fixed
`melyth.checks.*` suites. A fixed name is safe because one session works on the repository at a time
(R-19); a crashed run's settings are cleared by the next run's start. The leftover per-process files
were deleted once by hand.

**Proved by:** two runs of the workspace checks, passing, with the count of `melyth.workspace.*` files in
~/Library/Preferences unchanged between them, and the suites empty afterwards.

## D-2415 · A generated Swift case that would start with a digit takes a leading underscore
**Where:** handbook/decisions/app/swift-host.md

USDZ Texture Downsampling's values are `256` to `4096`, which are not Swift identifiers. The
generator writes them `_256`, keeping the raw value as the text.

## D-2608 · The Group Sockets panel is built in
**Where:** handbook/decisions/app/swift-host.md

The reference registers Group Sockets in C, so the panel inventory, which reads Python panels,
cannot see it. It is added to the Group tab between Group and Animation, in the reference's order.

## D-2790 · A parameter typed as a plain TaggedOperation gets one of its variants as its example
**Where:** handbook/decisions/app/swift-host.md

The curve mapping and color ramp edits (D-2774) are mapped to Swift's plain `TaggedOperation`,
because their hand-written Swift enums build one through `.operation`. The generated action example
then used `TaggedOperation.example`, which is no curve edit at all, so the client checks' "every
action example is accepted by the engine" failed for both with `malformed_action`. Any parameter
whose Swift type is `TaggedOperation` now gets the same example as the named tagged operations:
the first variant that needs only its tag, otherwise the variant with the fewest plain fields.
That gives Delete Selected on a node's curve mapping and Add Stop for a ramp. Both decode, and the
engine answers them as it would any edit.

## D-2968 · The action enum's switches get a larger exhaustiveness budget
**Where:** handbook/decisions/app/swift-host.md

`MelythAction` passed about seven hundred cases with L10, and Swift stopped proving the generated
`name` and `encode` switches exhaustive ("unable to check that this switch is exhaustive in reasonable
time"). Adding a `default` arm showed the check does finish when given the time, because the compiler
then reported the arm unreachable, which the warnings-as-errors build refuses. So MelythEngineClient
raises the frontend's switch-checking threshold instead of weakening the generated switches: every
case stays listed, a missing one is still a compile error, and only that target pays the extra checking time.

## D-3716 · A dictionary entry too long for one file is split between its array's elements
**Where:** handbook/decisions/app/swift-host.md

The splitter cut a generated dictionary only between its keys, so one key whose value outgrew the
file limit stayed whole. The Render tab's panels passed 1,000 lines in L12, and the sizes gate
refused the part holding them. When a dictionary's values are arrays, an entry longer than the limit
is now split between its elements into parts under the same key. The merged table joins those parts
with `+`, in order, so the tab reads exactly as one entry did. Dictionaries whose values are not
arrays keep their whole entries.

## D-4579 · Headless "open, run, render" parses its steps in the app, and the loop belongs to the action registry
**Where:** handbook/decisions/app/swift-host.md

R10.2's first version applies a JSON list of registry actions in order and saves. The parser was
planned for the production actions and was built in the app instead, where the command line that
supplies the list already is: `HeadlessActionList` reads the JSON, `HeadlessArguments` turns the
command line into a run's steps, and `HeadlessRunner` applies each one. Running each step through
`apply_action`, stopping at the first error with its index, and rendering through `render_animation`
belong to `session-action-core`, as planned. There is no `crates/actions`.

## D-4988 · A published object type a mirrored type points at must be declared in Swift
**Where:** handbook/decisions/app/swift-host.md

The mirror used to render the types it could map and say nothing about the rest, so a published
type that gained a shape the generator did not understand simply left the Swift mirror, and the
app kept compiling against a type that no longer carried the field. `mirror-types` now walks every
Swift type the mirror declares, collects the definitions its fields point at, and fails on any
that carries fields of its own and is not declared: the gate speaks where the type was lost
rather than where it is later missed.

- **A scalar newtype is not a loss.** `PartId` and the other id types are published as integers
  and crossed as `UInt64`, with no named Swift type to declare.
- **A string enum is not a loss either.** An enum the generator does not name crosses as `String`,
  so the value reaches the screen; naming those enums is the drift check's own work, not this one's.
- **Still open:** this check is by type, not by field. A single property dropped from a type the
  mirror does declare still passes, which is the rest of #1882.

## D-5719 · A ratchet counts the decisions the Swift shell makes, so "the shell only draws and wires" is checked
**Where:** handbook/decisions/app/swift-host.md

**Why.** R-3 and R-5 put every decision in Rust: one typed `Action`, one owner per boundary, the shell
drawing what the engine decided. Nothing held it. A sentence, a threshold, a sort order or a table
written in Swift is invisible to every gate the repository has, and #1768 asks for the claim to be
enforced rather than asserted.

**The rule.** `cargo xtask shell-decisions` scans every `.swift` file under `apps/macos/Sources` and
counts six constructs, one finding per occurrence:

1. a user-facing string literal — one holding a space or ending in `…`, `:` or `?`, and assigned,
   passed or returned — except a literal that is only an argument to `Localization.string` or
   `Localization.filled`, a path or identifier literal, a `#selector`, key-path or `UserDefaults` key,
   or a literal inside `#if DEBUG`;
2. a branch on an engine or mirrored enum: a `switch`, `if case` or `guard case` whose subject names a
   type declared in `MelythInterfaceRequests`, unless every arm's body is a single expression naming an
   AppKit, Core Graphics, Foundation or SwiftUI symbol;
3. a numeric literal other than 0, 1, -1 or 2, outside a `MelythDesign` token declaration;
4. a format specifier: `%.`, `%0`, `%d`, `%u`, `%@`, or a `.formatted(` call;
5. an ordering or filtering of engine data — `.sorted(`, `.filter(`, `.first(where:`, `.min(by:`,
   `.max(by:`, `.reduce(` — where the receiver names engine or mirrored data, and not on a platform
   collection such as `NSApp.windows` or `NSMenu.items`;
6. a collection literal of three or more string literals or tuples of them, because that is a table,
   and a table is Rust's or a generator's.

Whole files are exempt: anything whose first three lines say `@generated` or "Do not edit", the
generators' outputs (`PropertyDefinitions*`, `ToolFallbackTable.swift`, `OperatorDescriptions*`,
`ToolDescriptions.swift`, `BlenderMenus/`, `BlenderPanels/`, the generated folders of
`MelythInterfaceRequests` and `MelythEngineClient`), and `MelythWorkspaceChecks/` and
`MelythEngineClientChecks/`, where asserting expected values is the point. `MelythPreferences/` is
counted for format specifiers only, since its literals are `UserDefaults` keys. In `MelythDesign` only a
token declaration — a `let` of a `CGFloat`, `Color`, `Font` or `Size` — is exempt from rule 3; the rest
of the target is scanned.

It is a ratchet of the same shape as `naming-baseline.json`: a map from path to count, an entry may
only fall, a path absent from the baseline must be clean, and removing a file removes its entry. The
counts are per file and nothing is aggregated, so one file improves without touching another, and the
gate prints its three worst files on every run so the trend reads from the log. It is registered beside
the other source gates, before the handbook step, which puts it in D-5710's cheap stage.

**Two deliberate non-goals.** It does not judge whether a decision is a "platform" one: rules 2 and 6
do that structurally through their exemptions, because a judgement call cannot be a gate. And it counts
constructs, not lines, because `WorkspaceLayouts` is 145 lines of dictionaries with almost no decisions
while `MainMenuBar` is 136 lines of nearly nothing else.

**How it reads Swift.** It is a lexical scanner, not a Swift parser, so three rules are approximations
and are stated as such: rule 2 takes a `switch` whose subject text names a mirrored type, because a
subject's type cannot be inferred without one; rule 5 likewise requires the receiver text to name
mirrored data, which makes its count a floor rather than a total; and the mirrored type list is read
from `mirror-types-baseline.json`, the generated inventory the `mirror-types` gate already maintains,
rather than from a second parse of the mirror. Multi-line `"""` literals are read as ordinary lines.

**Still to measure:** there is no baseline file yet, and that is deliberate — `lower_baseline` takes the
current count for every path when no baseline exists, so the first `target/debug/xtask shell-decisions
--update` writes today's counts in full, which is what the rule asks for. Until that run the gate fails,
and the per-file counts are unknown: 1,010 Swift files are in scope and none of the six rules has been
counted on them.

## D-5850 · Generated Swift is formatted once per content, not once per gate run

**Where:** handbook/decisions/app/swift-host.md

**Why.** `format_swift_source` pipes a generated source through `swift format`, one child process per
call. `swift-actions` calls it for each of its four whole sources and then again for every file
`split_generated_swift` cuts them into. Those four split into the 201 `Generated*.swift` files under
`apps/macos/Sources` — 165 `GeneratedInterface*`, 31 `GeneratedActions*`, 4 `GeneratedActionEnums*` and
`GeneratedEngineRequests.swift` — so one run launches the formatter 205 times, one after another.
`swift-actions` is the longest step of the cheap stage, which D-5710 moved onto the critical path
ahead of the lint build, so every run pays it in wall time: 75.1 s on the last full run (18 November,
1,584 s in all), 127.3 s on the 15:31 run and 384.4 s on 16 November's, read from
`~/Library/Caches/melyth/verify-runs.jsonl`.

**How much of that is the formatter, measured.** One launch over a generated file on an idle machine:
0.13 s for `GeneratedActions.swift` (668 lines), 0.09 s for `GeneratedInterface.swift`, 0.11 s for
`GeneratedActionsMelythMeshAction.swift`. So the 205 launches are 20 to 27 s of the step when nothing
else is running, and the rest of it is the schema walk, the rendering and the split. That share rises
with load — the step's own recorded spread, 75 s to 384 s for the same work, is the machine under a
gate rather than the work changing — and it is paid even on a run where no action changed and every
byte the step writes is the byte already on disk (#1772).

**What it does not do.** It does not close #1772's budget. On that same run the `linked gpu tests`
step was 1,483 s and the lint build 813 s against a 900 s budget, and no change under `tools/` touches
either. This takes the largest non-build step off the critical path; the budget waits on #1794 and
#1784.

**The rule.** Formatting is content-addressed. `format_swift_source` keys on three things together —
what `swift format --version` prints, the text of `apps/macos/.swift-format`, and the source itself —
and keeps the result under `~/Library/Caches/melyth/swift-format`, beside the `test-times` and
`verify-runs.jsonl` the gate already keeps there. Same formatter, same configuration, same bytes in,
same bytes out: that is what makes the step cacheable at all, and the key carries all three, so a
toolchain upgrade or a configuration edit misses every record rather than reusing one.

**A record cannot answer for a source it was not made from.** It holds the source's byte length, then
the source, then the formatted text, and a read returns the formatted half only when the held source
matches byte for byte. A hash collision, a truncated file or a record from another source is therefore
a miss, never a wrong answer, which is why a 64-bit name is enough. Records are written to a unique
name and renamed into place, because the cheap stage formats from several threads at once.

**Where it does not apply.** If `HOME` is unset, the version probe fails or the configuration cannot be
read, nothing is cached and the step behaves exactly as it did. The one probe replaces about two
hundred launches, so even a cold cache pays no more than before.

**What it costs on disk.** A record holds its source twice over, once as written and once as
formatted, so the 205 records of one generation are a few megabytes. The folder is held to its 1,200
newest records, checked once per process, which is about six generations and leaves the warm hits a
lane needs while rebasing between branches. The disk has filled mid-build before (E-15), so this cache
is bounded rather than left to grow.

**It is not only `swift-actions`.** `property-definitions`, `blender-panels`, `blender-menus`,
`operator-descriptions`, `tool-descriptions` and `mirror-types` format through the same function and
hit the same cache.

**Still to measure:** the step's seconds after this change. No gate was run in the session that wrote
it, so the figures above are the recorded cost before it and nothing here is a measurement of after.

## D-7751 · A physics operator reaches the app through one `PhysicsOperators` provider, registered per window

**Where:** handbook/decisions/app/swift-host.md

A drawn menu row acts only when the operator registry holds an `Operator` with the row's key:
`OperatorMenuEntry.drawnRow` falls back to a disabled `.planned` row otherwise
(apps/macos/Sources/MelythWorkspace/LazyOperatorMenu.swift). The rigid-body rows and the Force Field
choices belong to the 3D Viewport, but Particle Specials is drawn in the Properties editor, so the
provider is registered on the window rather than inside `ViewportEditorOperators`, beside
`MeshDataOperators` and `ShapeKeyOperators`.

The physics panels' own buttons keep their Rust dispatch
(`crates/hosting/src/interface_region_content/melyth_region_properties/melyth_region_physics_commands.rs`); only
the eight menu-row ids, the thirteen effector choices, `object.quick_fur` and the five Particle
Specials rows are declared here, so one operation still has one definition (R-5).

## D-7752 · Each physics menu choice carries its type in the operator id, and nothing else is suffixed

**Where:** handbook/decisions/app/swift-host.md

The reference draws Add Active and Add Passive as one operator with `type` set
(../blender/scripts/startup/bl_ui/space_view3d.py:2912-2913) and the Force Field row as
`operator_menu_enum("object.effector_add", "type")` (:2743). The generator turns a non-default
property into an id suffix (`variant_tokens` in tools/gates/foundation/src/operator_identity.rs), so the
ids are `rigidbody.objects_add` and `rigidbody.objects_add.passive`, and `object.effector_add` for
FORCE with `object.effector_add.wind` and the eleven others. `PhysicsOperators` declares exactly
those keys, so the drawn row and the registered operator are the same string.

## D-9032 · Clear Asset is offered whenever data-blocks are selected, and the engine reports what was not an asset
**Where:** handbook/decisions/app/swift-host.md

`asset_clear_poll` (`asset_ops.cc:348-364`) greys Clear Asset unless one of the selected ids is
already marked as an asset. Melyth's shell reads its selection from the observed state, which carries
no asset flag for a part or a collection, so the row is offered whenever ids are selected and the
session's own refusal says "No data-block selected that is marked as asset". The poll becomes the
reference's the moment the observed project carries the flag; nothing else about the row changes.
Mark as Asset is the reference's poll exactly: every id the shell can select is an object or a
collection, both of which `asset_operation_get_id_vec_stats_from_ids` counts as supported.

## D-9563 · A new plain enum blocks the whole Swift action mirror, one type per rebuild
**Where:** handbook/decisions/app/swift-host.md

`swift-actions` resolves each referenced type against `GENERATED_ENUMS` and `NAMED_TYPES` and fails on
the first one missing, naming only that one. Three new types arrived in one round —
`ViewFramingTarget`, `PreviewDisplayMode`, `OverlayFrameType` — and each cost a rebuild of `xtask` and
a rerun to discover the next, while the Swift action mirror could not be written at all.

That failure is worse than it looks. A mirror that cannot be written means no new action reaches the
app, so an operator can be complete in Rust, have its id arm and its provider row, and still be
unreachable. A whole round's registration work then reads as unbuilt work, and the parity figure
blames the engine for a generator's missing table row. All three types are now mapped.

Ten types were missing when this was drained: `ViewFramingTarget`, `PreviewDisplayMode`,
`OverlayFrameType`, `PreviewChannels`, `ProxyRenderSize`, `SequencerViewType`, `ClipEditorViewType`,
`DopesheetSort` and `JointAnchor` as plain enums, and `CompositionGuides` as a named type.
`ProxyRenderSize2` was already in the table while `ProxyRenderSize` was not, which is how the table
has been kept: whoever hit the failure added the one name that failed.

**Both lists are derivable, and the rule is the one the drain ended up using.** A referenced
definition that is `{"enum": [...], "type": "string"}` is a generated Swift enum; one with
`properties` is a named type carried through as itself. Deriving them needs `definitions` threaded
into `swift_type` and `named_type`, which `render_swift_actions` already holds and which the recursion
and its unit tests pass as a bare `&Value` today — ten call sites. That is the fix, and it is sequenced
after this round's build rather than attempted beside it.

A pre-flight that named every unmapped plain enum in the published definitions was tried and
**reverted**: the generator only resolves the types it reaches while rendering, so scanning the
definitions reported 742 names, most of which it never asks about. Collecting every miss in one pass
(E-5) needs an error accumulator on the real rendering path, not a guess ahead of it. Until the lists
are derived, a new plain enum costs one rebuild to discover and one line to fix, and a new struct
costs the same in the other list.

## D-10250 · A Grease Pencil operator whose reference invoke reads the pointer is registered disabled with #158
**Where:** handbook/decisions/app/swift-host.md
apps/macos/Sources/MelythWorkspace/AnnotationOperators.swift,
handbook/features/production/grease-pencil.md, handbook/features/production/annotations.md

Eleven of this area's operators have no `exec` in the reference, only `invoke` and `modal`, and take
their values from the pointer: `grease_pencil.brush_stroke`, `sculpt_paint`, `vertex_brush_stroke`
and `weight_brush_stroke` (`source/blender/editors/sculpt_paint/grease_pencil/draw_ops.cc`), `fill`,
`erase_box` and `erase_lasso` (same file), `pen`
(`source/blender/editors/grease_pencil/intern/grease_pencil_pen.cc`), `texture_gradient`
(`grease_pencil_edit.cc:4082`), `stroke_trim` (`grease_pencil_trim.cc:186`) and `gpencil.annotate`
(`source/blender/editors/gpencil_legacy/gpencil_ops.cc`). Their typed actions are built and carry the
points as a value, so they run over JSON-RPC and MCP, but no window code turns a drag in the 3D view
into one of them yet: `crates/interface-viewport-*` and `MelythWorkspace` hold no caller. Each is
therefore registered with `arrives = "#158"` and drawn disabled, which is R-7's own allowance and the
same rule D-10156 set for a bundled add-on operator with no action behind it. The row goes live the
moment the viewport's pointer path sends the action, with no second code path. Melyth does not invent
a default stroke to make the row click-able: the reference's own search-invoked operator arms the
tool and does nothing until the pointer moves.

## D-10252 · The Grease Pencil mode toggles poll on the active object, the weight direction toggle also on the mode
**Where:** handbook/decisions/app/swift-host.md

`paintmode_toggle_poll` and its three siblings
(`source/blender/editors/grease_pencil/intern/grease_pencil_modes.cc:47`) ask only that the active
object is a Grease Pencil object with data, so the four rows use the provider's own
`editsGreasePencil` check and send one `ToggleGreasePencilMode` with the mode as its value, which is
R-5's one action for the four ids the reference registers separately.
`toggle_weight_tool_direction_poll`
(`source/blender/editors/grease_pencil/intern/grease_pencil_weight_paint.cc`) adds Weight Paint mode
and the Draw weight brush, so that row also reads `activeObjectMode`; the brush half is not checked
in the window, because the brush the session resolves is the one the action reads and a row that
guessed at it would decide the same thing twice (R-12).

## D-10355 · Clip ▸ Open Clip is listed and unavailable until a file path is given
**Where:** handbook/decisions/app/swift-host.md
handbook/features/production/movie-clip.md

**Why (L15, #1211).** `CLIP_OT_open` carries the file-select properties and its `exec` reports "no
files selected to be opened" when none is set; the reference reaches it from a file browser the
operator opens. Melyth's `clip_open` needs a path too, and the registry row has none to give.

**The rule.** The row is listed and shown unavailable, with the sentence that a movie file or image
sequence must be named. The action itself is unchanged and opens a clip over the endpoint and the
MCP tools, and the row becomes available with the file browser pass for the clip editor (#1211).

## D-10401 · An Asset Browser operator row resolves its subject from the read and refuses in the reference's words
**Where:** handbook/decisions/app/swift-host.md
apps/macos/Sources/MelythWorkspace/AssetBrowserOperators.swift,
handbook/features/production/assets.md

`AssetBrowserOperators` resolves the active library, asset and data-block once per listing through
`Engine.activeAssetBrowser`, which reads D-10400's action with `replyData` rather than `apply`: a row
is drawn many times per listing and `apply` refreshes the engine and watches jobs on every call, so
reading through it would turn a menu draw into a redraw loop.

A row with no subject is drawn disabled and says why in the sentence the reference's own poll sets,
not a sentence of Melyth's: "Asset catalogs cannot be edited in this asset library", "No changes to
be saved", "No asset selected", "Asset metadata from external asset libraries cannot be edited, only
assets stored in the current file can", "Selected asset is stored online", "None of the selected
assets requires downloading". Where the reference has no poll and refuses in its exec, Melyth leaves
the refusal to the typed error the session already returns, rather than deciding the same thing twice.

`asset.screenshot_preview` is the one row of the nineteen that is drawn disabled with #156 as its
arrival: its action is built and takes `pixels`, and the screen-area capture gesture that produces
them (`asset_ops.cc:1596-1632`, a modal handler) is not.

## D-10450 · The Text Editor's pointer rows take their subject from the editor's own state
**Where:** handbook/decisions/app/swift-host.md

`TEXT_OT_cursor_set`, `TEXT_OT_selection_set`, `TEXT_OT_line_number`, `TEXT_OT_scroll` and
`TEXT_OT_scroll_bar` all read the pointer in their `invoke`
(`source/blender/editors/space_text/text_ops.cc:3372-3552`), and the two that also have an `exec`
run from their properties' defaults, which are region pixels: `cursor_set` with `x` and `y` at 0
puts the cursor at the top-left of the shown text. Melyth's registry is also the command search and
the endpoint's listing, where no pointer has moved, so each row resolves the same subject from the
editor's own state the reference reads from context: `cursor_set` takes the first shown line and
column 0, `selection_set` and `line_number` take the cursor the editor already has, and the two
scrolls take their one-line default. None of them is a stand-in: the gesture path in
`crates/interface/src/text_editors/text_editor_region.rs` sends the same actions with the spot under
the pointer.

## D-10451 · Inserting nothing changes nothing, which is what the reference's own exec does
**Where:** handbook/decisions/app/swift-host.md
apps/macos/Sources/MelythWorkspace/ConsoleOperators.swift

`TEXT_OT_insert`'s `text` property has no default (`text_ops.cc:3744-3746`) and its `exec` returns
`OPERATOR_CANCELLED` when nothing was passed (`text_ops.cc:3592-3595`); `CONSOLE_OT_insert` cancels
the same way (`source/blender/editors/space_console/console_ops.cc:536-539`). So the reference
offers both rows and they do nothing when they are run without a keystroke. Melyth's rows send an
empty string, the session leaves the text and the console line as they were, and neither becomes an
undo step. That is the reference's behaviour, not a disabled row: typing reaches the same action
with the characters the keyboard carried.

## D-10457 · The two text rows that need a file are offered only for a text that has one
**Where:** handbook/decisions/app/swift-host.md

`text_resolve_conflict_poll` requires the shown text to carry a `filepath` and not to be memory-only
(`text_ops.cc:4191-4200`), and `text_jump_to_file_at_point_exec`, when `filepath` was not passed,
fills it, the line and the column from the shown text and cancels with "File path property not set"
when there is none (`text_ops.cc:4104-4133`). Melyth's rows resolve the same subject from the shown
text and are disabled, with the reason that the text is internal, until it is linked to a file with
Save As. `jump_to_file_at_point` runs the reference's own default path, which shows the file inside
the editor; opening it in another editor is what `U.text_editor` selects and arrives with the
preference.

## D-10460 · The three text rows once held back now run from their own exec
**Where:** handbook/decisions/app/swift-host.md
crates/actions/src/operator_names/app_shell_operators.rs

`text.jump`, `text.start_find` and `text.jump_to_file_at_point` named no words, so the shell could
not offer them. Each was held back for a host Melyth has no need of: `text.jump`'s dialog is its
`invoke`, and its `exec` jumps to the `line` property, whose default is 1 (`text_ops.cc:2459-2470`);
`text.start_find`'s own work is the Find field (D-10458); and `text.jump_to_file_at_point`'s
external editor is the branch `U.text_editor` selects, while its default branch shows the file
inside the editor (`text_ops.cc:4139-4146`). All three now carry words and are offered, each running
the reference's own exec with the reference's own defaults.

## D-10500 · The extensions rows run over the actions the session already applies
**Where:** handbook/decisions/app/swift-host.md
apps/macos/Sources/MelythWorkspace/PoseLibraryOperators.swift,
crates/actions/src/actions_script/extension_action.rs, crates/actions/src/actions_asset/pose_library_action.rs,
handbook/features/production/extensions.md, handbook/features/production/pose-library.md

The L15 gap lists name 31 `extensions.*` ids and 10 `poselib.*` ids as missing. Thirty of the
extension ids and nine of the pose ids were already whole actions applied by the session
(`ExtensionAction`'s `OPERATOR_IDS` table already mapped them, `apply_pose_library_action` already
built the poses), reachable over JSON-RPC and MCP and covered by session tests. What was missing was
only the app's half: a words row and a provider row, so the `OperatorRegistry` listing had no id to
report. Melyth adds the rows rather than second copies of the operations, because R-5's one action is
already defined and a second definition beside the window would be the defect, not the fix.

## D-10503 · The Add-ons page reads the merged `addons` list, not `legacy_addons`
**Where:** handbook/decisions/app/swift-host.md
crates/interface/src/app_windows/preferences_pages/addons_page.rs,
crates/operators/src/session_script_core/extension_application.rs

`extensions_describe` answers with two add-on lists. `legacy_addons` is what was read off disk;
`addons` is `listed_addons()`, the bundled catalogue and the on-disk set merged, sorted the way the
reference sorts (`extension_registry.rs`), with the five hidden core add-ons left out exactly as
`_addons_hidden_core` (`scripts/modules/addon_utils.py:46-52`) leaves them out. The page reads
`addons`, so a bundled add-on the person never installed is listed and can be enabled, which is what
the reference's page shows. Reading `legacy_addons` would list only what a person had installed by
hand and would leave the eleven bundled add-ons invisible. An add-on counts as the person's own, and
so offers Remove, when it is also in `legacy_addons`, because that is the reference's test
(`space_userpref.py:2655-2663` asks whether the module's file is under the user's add-on folders).

## D-10506 · A package operator takes its subject from the page's own state
**Where:** handbook/decisions/app/swift-host.md

The reference's package operators read `pkg_id` and `repo_index` out of the button the person
clicked, which the extensions page writes into each row
(`scripts/addons_core/bl_pkg/bl_extension_ui.py:1970-1980`). Melyth's rows are registry rows with no
button behind them, so each one names the state the reference's own row would have carried: Install
takes the marked package, Clear Marked takes a marked one, Show Settings and Show Set take an
installed one, Disable takes an enabled one, and the theme pair takes an installed theme. When that
state is empty the row is drawn disabled with the sentence that says what to do first, never with an
arrival ID, because the operation is built and only its subject is missing.

## D-10507 · A pose asset's subject waits on the Asset Browser's read until #156
**Where:** handbook/decisions/app/swift-host.md
handbook/features/production/pose-library.md

`pose_asset_modify_poll` and its siblings (`source/blender/editors/animation/anim_asset_ops.cc`) take
the asset from the UI context, which the asset shelf and the Asset Browser set as the person hovers a
row. Melyth's asset shelf and Asset Browser arrive with #156, so there is no active asset to read
yet. The five rows that need one list the Current File library's single-frame action assets, the same
filter the reference's pose shelf uses, and act on the first. The operation itself is whole: the pose
is really applied, blended, modified, deleted or selected from, and the same action takes any asset
over the endpoint. When #156 lands the subject becomes the hovered row and these rows change their
subject, not their action.

## D-10508 · `extensions.package_uninstall_system` is registered and refuses, as the reference's own poll does
**Where:** handbook/decisions/app/swift-host.md
crates/operators/src/session_script_core/extension_application.rs

`EXTENSIONS_OT_package_uninstall_system`
(`scripts/addons_core/bl_pkg/bl_extension_ops.py:3568-3585`) is registered, polls false with the
message "System extensions are read-only and cannot be uninstalled", and its `execute` returns
`CANCELLED`. So the reference offers the row and refuses it, which is what the person needs to be
told. Melyth matches both halves: the session's handler answers with `ExtensionError::SystemPackage`
and the window's row is disabled with the reference's own sentence. It carries no arrival ID, because
refusing is the built behaviour, not unbuilt work.

## D-10510 · The dropped extension URL is read from the pasteboard the host hands over
**Where:** handbook/decisions/app/swift-host.md

`PREFERENCES_OT_extension_url_drop` (`source/blender/editors/space_userpref/userpref_ops.cc:1314`)
is reached only through `ED_dropbox_drop_extension`, so its `url` is whatever the drag carried.
Melyth's window reads a drag's link from the same place a copied link lands
(`InterfaceScreenSurfaceView.performDragOperation` reads `draggingPasteboard.string`), so the
registry row is available when the pasteboard holds an `https://` link and sends exactly that link to
`UrlDrop`. With nothing to drop the row is disabled and says to drag or copy the link first.

## D-10926 · Every action enum the registry reaches is named for the Swift generator

**Where:** handbook/decisions/app/swift-host.md

`cargo xtask swift-actions` refuses an action whose parameter type it cannot write in Swift, which is
how a new enum is kept from reaching the Swift mirror unmapped. The outliner row menus added five
such enums without naming them, so the generator refused every action and the Swift mirror went
stale without the gate's drift check ever running. Plain string enums belong in `GENERATED_ENUMS`,
where the generator writes the Swift enum itself; a new one is added in the same change as the action
that carries it.

## D-10947 · Reloading the history drops the files that have gone
**Where:** handbook/decisions/app/swift-host.md

The reference's `wm.read_history` re-reads its recent-files file from disk, which is how a list edited
outside the app, or written by another copy, is picked up. Melyth keeps the list in its preference
store, so reloading means reading the store again, dropping the paths whose file is no longer there,
and handing the kept ones back to the system's recent-documents list in order. A path that has gone is
dropped rather than kept greyed: the list is a way back into work, and a dead row is not one.

## D-11265 · A linked data-block is relocated through the library browser, so Swift holds no table of library directories

**Where:** handbook/decisions/app/swift-host.md

`wm.id_linked_relocate` takes the data-block to relocate and a path naming the replacement inside
another project file, of the form `<file>/<kind directory>/<name>` that `selected_items` explodes. The
row asks for it the way Link and Append already do, with `browsesLibrary` on the file request, so the
person navigates into the file and picks the block there and no part of Swift has to mirror
`DataBlockKind::directory_name`.

The target comes from `project.libraries`, which the snapshot already carried as a project field and
which Swift now decodes into the observed state beside the data-block lists, as D-11262 decoded masks
and movie clips. The row offers the first header that names a library and did not arrive only as a
dependency, which is the engine's own `is_linked` test, and it stays disabled with what to do first
while nothing is linked.

## D-11296 · Jump to Target and Edit Property Value take the subject the host can read

**Where:** handbook/decisions/app/swift-host.md

`ui.jump_to_target_button` is the button on a target browser, and `DataAction::JumpToTarget` already
makes an object the active and only selected one, revealing it if it was hidden. The host cannot read
which object a pointer field holds — a constraint's values come from `plain_values`, which carries no
pointer — so the row's subject is a selected object other than the active one, which is a target the
action can reach and a reading the host already has.

`wm.properties_edit_value` opens the value form rather than writing back the value already there,
which would be a no-op. The form holds the custom property's current text, and what is typed is
written in the property's own type, so the row never changes a float into a string the way an untyped
write would. Array and data-block properties are left out of the row's subject: their form is the
reference's array editor, which Melyth has no equivalent of, and the row is shown disabled while the
active object has only those.

## D-11357 · The app build uses every core, and says what the crates cost

**Where:** handbook/decisions/app/swift-host.md

`run.sh` and the watcher both asked cargo for four jobs and Swift for two, chosen when the memory
ledger still collapsed under load. With D-11356 holding the memory, the job count is the machine's
core count for cargo and half of it for Swift, read at run time rather than written into the script.

`xtask app` also sets `MELYTH_BUILD_TIMES` for the engine step and prints the crate count, the summed
compiling seconds and the seconds queued for memory. A build that feels slow is then a measurement,
not a guess: queued seconds mean the memory share is wrong for the machine, and compiling seconds
mean the change reached crates that the engine's boundary cannot avoid rebuilding.

## D-11393 · Each configuration owns its bundle, and the watcher drives any of them
**Where:** handbook/decisions/app/swift-host.md

`run.sh` wrote every configuration to `apps/macos/build/Melyth.app`, so building `fast` to measure
performance destroyed the debug bundle, and going back to debug work rebuilt it from nothing. Each
configuration now owns `apps/macos/build/<config>/Melyth.app`, and `apps/macos/build/Melyth.app` is a
symbolic link to whichever was built last, so `prepared_app`, the `melyth-app` skill and both
harnesses keep reading the path they always read.

`app_watching.rs` named the debug dylib, the debug Swift binary and `-c debug` as constants, so the
watcher could only rebuild debug. It now takes `--config <name>`, derives the engine library, the
Swift binary, the Swift configuration and the bundle from it, and passes `CONFIG` to the cold build.
`xtask app --config fast` refreshes the fast bundle in about three seconds, which is what makes
re-measuring cheap.

A watched non-debug bundle takes the dylib rather than the static library the shipped app links, so
it is not the artefact that ships. `plutil` stamps its `MelythBuildConfiguration` as `fast+dylib`,
and the latency harness refuses to publish figures from a configuration other than `fast`. The
watcher is therefore fast for checking behaviour and cannot be mistaken for the profile the published
figures come from.
