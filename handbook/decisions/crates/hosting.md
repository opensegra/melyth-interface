# Decisions: hosting

## D-22197 · Tests that run the interface over the real engine live in hosting's connection tests

**Where:** crates/hosting/src/operator_connector.rs, crates/hosting/tests/hosting/view_sessions/main.rs, crates/hosting/tests/hosting/edit_tool_gizmos/main.rs, crates/hosting/tests/hosting/brush_shelf/shelf_commands.rs, crates/hosting/tests/hosting/screen_operators/keymap_runs.rs, crates/hosting/tests/hosting/region_properties/value_sweep.rs

2026-12-24 (#2259). A test that installs the engine connection and drives an interface path over a real `Engine`
runs both halves, so it is a connection test. Kept as a `#[cfg(test)]` module in an interface source file or as an
interface crate's test, it made that file or crate name `melyth-application` and `melyth-operators`. The view
session and edit tool gizmo tests leave `melyth-interface-orchestrator`, and the brush shelf, screen keymap, app
operator and properties region tests leave `melyth-hosting`'s sources. They become test programs under
`crates/hosting/tests/hosting/`, listed as connection tests in `architecture.toml`. A test of a pure interface
function stays beside it. An app operator test that checked a pure outcome and an engine run in one body is split
into one test each. The orchestrator then names contract crates and the shared render package only. Hosting forgets
a closed view's engine state through `ViewCoreSession::keep_open_views` (D-22196).

## D-22198 · Hosting holds the engine behind the engine host, and the app's start-up builds it

**Where:** crates/hosting/src/ffi_host/melyth_engine.rs, apps/melyth/src/engine_start.rs

2026-12-24 (#2259). `MelythEngine` held the `Engine` itself, so every interface file could reach `&mut Engine` and
hosting built the engine's session type. It now holds `HostedEngine`, a boxed `EngineHost` of D-22112 whose session is
`dyn ViewEngineSession` and whose snapshot, revision and project are the engine's published types until #2704
generates contract snapshot types. Interface code calls the host's typed methods: `session()`, `published_snapshot()`,
`project()`, `perform_press_plan`, `apply_action`, `start_or_apply_action`, `advance_jobs` and the rest.
`MelythEngine::with_session` and `with_session_remembering` scope the engine to a view through `scope_to_view`
before the call and clear the scope after it, in the order the old code set the filter, collections, types and
camera. `user_session`, `with_view` and `with_view_remembering` are gone. The app's start-up, `engine_start.rs`, is
the one place that builds the host (`started_engine_host`), after it installs the engine connection (D-21931) and
prepares the operators, in the order the window's start-up used. Each host call is one virtual call on the paths that existed, with no allocation added.

## D-4971 · The screen's reply stops carrying a region resize the engine has already applied

**Where:** crates/hosting/src/ffi_screen/melyth_screen_commands.rs, crates/hosting/src/ffi_screen/screen_command_outcome.rs, crates/interface/src/screen/screen_area.rs

The first run of the crossing gate above found `resized_region` sent on every screen reply and read
by nothing: no Swift type decoded it, and no other reader of the boundary looked for it. It was not a
dropped feature. A dock that asks to be a different height is resized inside the engine, where
`ScreenArea::respond` reads the command and calls `resize_dock`, which sets `redraw`; the key was a
second place deciding the same thing, serialised on every event for no reader. It is gone, with the
field on `CommandOutcome` that fed it, while the command's arm still swallows the command as before.
The gate failing on it and passing after is the proof. (#1883)

## D-11429 · The workspaces are read from Rust, not parsed back out of JSON

**Where:** crates/hosting/src/ffi_screen/melyth_screen_tree.rs, apps/melyth/src/host_application.rs, apps/melyth/src/host_chrome.rs, apps/melyth/tests/workspaces_open.rs

Every workspace Melyth opens is already Rust data: `crates/operators` holds the eleven listed
workspaces with their `AreaNode` layouts, and `WorkspaceLayoutStore` in `crates/operators`
holds the rules about them — which workspace uses the inspector, which shows side columns, which
properties tab it opens on. Swift read those over the generated bridge, re-encoded the tree as JSON,
and handed it back to Rust, which parsed it into a `ScreenAreaTree`. The parse existed only because
Swift sat between two Rust types.

`ScreenAreaTree` and `AreaNode` are the same shape, so the host converts one into the other
directly. The `ScreenEditor` strings come from each enum's own `id`, which is what the JSON carried.
The two types staying separate is a second defect, held for the step that merges them; it is not
fixed here because the JSON path is still the Swift host's only route and goes with it.

The chrome follows the same rule. `WindowChrome` and `WindowFacts` default to everything hidden,
which is why the first window drew no top bar, no workspace sidebar, no inspector and no status bar:
Swift was the only thing that ever turned them on. `host_chrome.rs` asks the store instead, with the
conditions `InterfaceWindowRecord.facts(for:)` uses — side columns unless the window is a single
area, the inspector unless the workspace is focused, the status bar as the store says — so the
application opens the screens it really has.

A test asserts that every listed workspace with a layout converts, in order, and that each lays out
at least one area, so a workspace cannot be dropped by the conversion without the test saying so.

## D-11440 · A viewport header popover opens the hosted region the chrome already builds

**Where:** crates/hosting/src/ffi_screen/melyth_popup_hosted.rs, crates/hosting/src/ffi_screen/melyth_screen_commands.rs, apps/melyth/src/interface_session.rs

Transform Orientations, Pivot Point, Snapping, Proportional Editing and Object Types drew their
buttons and their chevrons, and pressing any of them did nothing at all. `RegionCommand::OpenMenu`
for a popover is guarded by `is_hosted_popover`, which sent it down a second arm that only wrote the
popup's description for the Swift app to open. Nothing in the Rust host opened it, and the recorded
menu tables hold menus, not panels, so the ordinary arm could not have built it either.

`hosted_popover_spec` now returns a typed `PopupSpec` holding a `HostedRegionSpec`, and the arm pushes
it onto the screen entry's opened popups like any other. The session keeps the `HostedPopover` for
each open hosted popup, supplies its laid-out region through `supply_hosted`, and feeds the events it
takes back with `adopt_hosted_events`, which is the same machinery the Swift app drove. The popovers'
own regions, `ViewportPopoverRegion` and `AnimationPopoverRegion`, were already Rust and already
right; only the host's half was missing.

## D-11442 · A workspace opens in the mode it is for, in its own viewport

**Where:** crates/hosting/src/ffi_screen/melyth_screen_operator.rs, apps/melyth/src/interface_session.rs, apps/melyth/src/host_application.rs

Every workspace stayed in Object Mode, so the toolbar, the header and the tool options were the same
everywhere: Sculpting offered Select Box and Move instead of brushes, and Texture Paint offered the
object tools. `Workspace::opening_mode` has said which mode each workspace is for since the workspaces
were ported; nothing applied it.

The host applies it on every switch. It runs the mode operator in the workspace's viewport area, found
by `viewport_area_of_screen`, not in the first editor: in the UV and Texture Paint workspaces the first
editor is the image editor, which ignores a mode command, which is why those two kept the object tools
when the others changed.

## D-11454 · A pressed binding names the operator Melyth already has

**Where:** crates/hosting/src/ffi_screen/melyth_screen_keymap_runs.rs, apps/melyth/src/interface_session.rs

D-11452 let a key reach the keymap, and the binding it found was handed to the hovered area as an
operator id. The reference's operator names are not Melyth's: `property.show_region_ui` is a
`wm.context_toggle` on a data path, `screen.animation_play` belongs to the whole window rather than to
an area, and `screen.space_type_set_or_cycle.node_editor` names a list of editors to step through. The
area knew none of them, so every one of those keys did nothing.

A binding's operation is now translated once, in `melyth_screen_keymap_runs`, into the thing Melyth
already has: the area's own sidebar and tool-settings toggles, the viewport chrome's overlay, gizmo and
x-ray operators, the timeline's frame jumps, the editor-type cycle, the workspace cycle, and the mode
toggle. The translation is a table of names, with nothing behind it invented: an operation whose
operator Melyth has not built still falls through, as it did before.

## D-11456 · A mode is set whether or not a view is bound

**Where:** crates/hosting/src/ffi_viewport_chrome/melyth_viewport_chrome_snapshot.rs

`apply_viewport_chrome_command_in_view` handled the commands that belong to one view and dropped the
rest, among them `SetMode` and `EditProfile`, which belong to the project. The Rust host binds a view
to every 3D area, so that path is the only one it takes, and changing mode — by Tab, by the header's
mode menu, or by a workspace's opening mode — did nothing. Both commands are now run there as they are
when no view is bound.

## D-13304 · The architecture graph program prints the time of each phase, operation and key
**Where:** crates/hosting/tests/hosting/architecture_graph/main.rs, crates/hosting/tests/hosting/architecture_graph/engine_layer.rs, crates/hosting/tests/hosting/architecture_graph/key_routes.rs

Its first run sampled 306 operations in 30 minutes and printed nothing that located the time: only
sampled operations printed a line, and only their action and evaluation. Each phase now prints
`PHASE name seconds`, every operation `OPERATION name ms outcome` (not-sampled ones included, with the
time of building its starting engines) and every routed key `KEY node ms`, outside the graph's rows, so
one run says where the program spends its time.

## D-16180 · The architecture graph compares retained observations only for areas reached by a key
**Where:** crates/hosting/tests/hosting/architecture_graph/main.rs, crates/hosting/tests/hosting/architecture_graph/hosted_window.rs, crates/hosting/tests/hosting/architecture_graph/key_routes.rs, crates/hosting/tests/hosting/architecture_graph/tree_nodes.rs

The graph walked every area tree before and after each key and reinserted unchanged graph edges. It keeps the
last observation of each area and uses the areas returned by the host refresh through the existing reader
index and areas with pending frame work to decide where to look again. A workspace with neither needs no
frame for that key. The graph settles the work through the normal frame path, then derives refresh edges from
actual prepared regions, tree structure and widget revisions as in D-12521. An unchanged tree with the same
declared reads keeps its graph rows. This limits tree walks to areas reached by the host or a frame.

**Proved by:** the architecture graph test prints and checks that its key routes phase takes under 15 seconds.

## D-12408 · An editor whose builder reads the app's own state reads a copy on the main thread, then builds on its worker
**Where:** crates/hosting/src/ffi_viewport_chrome/melyth_viewport_chrome_snapshot.rs, crates/hosting/src/part_hosts/viewport_host.rs, crates/hosting/src/part_hosts/data_browser_hosts.rs, crates/interface/src/data_browsers/melyth_asset_browser_snapshot.rs

Every part already has its worker: a host hands a build over with `read_snapshot_on_part`, and nothing per editor
creates or runs one. What a build may read is the published `EngineSnapshot` and values it owns; it writes nothing
outside its region. Two builders read state that lives only on the main thread. The 3D viewport's chrome reads its
`View`, which owns the GPU and the window, the active tool and the cached next steps: the main thread copies the few
values the chrome shows into a `ChromeViewRead` (shading, overlays, view-local settings, the hidden collections, the
tool, the next steps) and the worker builds every engine-derived panel from it and the snapshot
(`built_viewport_chrome`). The labels, measurements, motion paths and guides stay in the main-thread overlay refresh,
because they are the view's own projection through its live camera, read every frame, and belong with the view's
drawing. The asset browser's build moved its selection, handed out preview pictures and named the active asset: it
now builds from a copy of its view state, and those facts ride in its region (`AssetBrowserFacts`) until the host
folds them into the view state and the asset system on its next refresh.

## D-12414 · Test helpers live in the tests that use them
**Where:** crates/hosting/tests/hosting/region_properties/grease_pencil.rs, crates/hosting/tests/hosting/region_properties/value_sweep.rs, crates/interface/src/data_browsers/melyth_data_browsers_snapshot.rs

Two interface modules held only test helpers used by the host's test modules, which shipped test code (and its
`expect`) in the library. They moved into those test modules. The spreadsheet dataset tests exercised the interface's
private page type from the host, so they moved beside it.

## D-19406 · C waits for the circle before it selects

**Where:** crates/hosting/src/interface_orchestrator/pointer_picks/region_gesture.rs

The 3D View's C row is `view3d.select_circle` with `wait_for_input` at its default, True: the operator goes modal and selects nothing until the primary button paints the circle, and it registers when the modal ends (`view3d_circle_select`, `WM_gesture_circle_invoke`, keymap cases 1675, and 2151 and 2278 where the same key answers in the 3D View). Melyth ran the row as an immediate pick at the pointer, which registered at once. A select circle that waits for input is now a waiting region operation, like Select Box from its key: the press arms it, the next primary press and drag selects inside a 25-pixel circle at the pointer (`PlaceRegion::Circle`, the reference's default radius), with the row's add or subtract mode, and Escape drops it. The `no_wait_for_input` rows (the circle tool's drag) keep the immediate pick. The circle selects where the drag ends; painting the selection along the whole drag path, as the reference's modal does, is not yet done.

**Proved by** `a_dragged_box_select_row_begins_a_box_gesture_with_the_variant_s_mode` in `crates/hosting/src/interface_orchestrator/pointer_picks/region_gesture.rs`, `c_over_the_viewport_waits_for_the_circle_and_registers_nothing` in `apps/melyth/tests/viewport_keymap_runs.rs`, and the twin keymap run; no build or test run in the session that wrote it.

## D-19407 · Shift B waits for the box it zooms to

**Where:** crates/hosting/src/interface_orchestrator/pointer_picks/region_gesture.rs

`view3d.zoom_border` (Shift B in the 3D View) is a modal box gesture with `wait_for_input` True: the key changes nothing until a box is drawn, and the view then zooms to it (`view3d_zoom_border_exec`, `WM_gesture_box_invoke`). Melyth ran the key as a zoom to a box of one point, the pointer, which flew the view to a distance of 0.001 (keymap cases 1677, C12, and 164, C5, where View2D's Shift B was named but the 3D View's answered). The row is now a waiting region operation of its own kind, `RegionGestureKind::Zoom`: the key arms it, the drawn box zooms the view through `View::zoom_region` (out for `zoom_out`), and Escape drops it. A `no_wait_for_input` row keeps the view-operator path.

**Proved by** `a_dragged_box_select_row_begins_a_box_gesture_with_the_variant_s_mode` in `crates/hosting/src/interface_orchestrator/pointer_picks/region_gesture.rs` and the twin keymap run; no build or test run in the session that wrote it.

## D-8636 · The texture editor edits the tree its path names, and the active node is its selection
**Where:** crates/hosting/src/ffi_editor_snapshots/melyth_node_editor_commands.rs, crates/hosting/src/ffi_screen/melyth_screen_commands.rs

A texture tree has no `NodeTreeId`, so the editor's place cannot name it the way a shader place names
its tree: the texture is resolved from the header's Texture Type, and the place's path holds only the
node groups entered, the innermost last. Exit Group therefore stops at an empty path for this editor
and at the root tree for every other one. `TextureNodeTree` keeps one active node and no per-node
selected flag (D-4570), as the reference's texture trees do, so the operators that act on "the
selection" — move, delete, mute — act on the active node, and Deselect All clears it. Box, lasso and
circle select have nothing to select and are refused rather than half-answered.

## D-9071 · A Grease Pencil row is rooted by its panel, not by its definition's owner, because the definition table arrives with the recording
**Where:** crates/hosting/src/interface_region_content/melyth_region_properties/melyth_region_content.rs
crates/interface/data/interface/panels/panels_data.tsv, crates/interface/data/interface/panels/panels_material.tsv

`content_panels::panels_with_content` roots a row three ways: a `panel_roots` entry for the row's
panel, then `row_roots`, then `owner_roots` keyed by the owner the row's definition names. The Grease
Pencil rows were declared with an empty definition column (D-8953) because no definition existed to
name, so only the first way reaches them today. `add_grease_pencil_content` gives the four onion and
settings panels the object's `data` root, `DATA_PT_grease_pencil_layers` the `data.layers.active` root
and `DATA_PT_grease_pencil_layer_group_display` the `data.layer_groups.active` root, and the active
material gives the four `MATERIAL_PT_gpencil_*` panels with rows the `grease_pencil` root. This is the
mechanism the motion-path panels already use, so the paths are right before any generator runs.

The `owner_roots` entries are written too — `data:GreasePencil`, `data:GreasePencilTreeNode`,
`data:GreasePencilLayer`, `data:GreasePencilLayerGroup` and `material:MaterialGPencilStyle` — because
they are what `definitions_of_owner`, the value sweep and a row whose definition column is filled by a
later re-extraction read. The two agree on the same paths, so neither has to be unpicked when the
definitions land.

## D-7047 · With Sync Selection off, the Outliner's clicks, box, select-all and drop route to the Outliner-only actions
**Where:** crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_only_commands.rs, crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_commands.rs, crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_view_rows.rs, crates/interface/src/outliner/outliner_own_selection.rs

`outliner_select.cc`'s `ED_outliner_select_sync_from_outliner` is the only path that pushes the tree's
`TSE_SELECTED` flags into the scene; with `SO_SYNC_SELECT` off it does not run, so a click in the
Outliner marks the tree element and leaves the scene's selection alone, and the rows draw from the
tree's flags rather than from the objects.

Melyth's clicks went straight to the scene's selection actions, so turning the flag off changed the
rows' highlight and nothing else. `apply_outliner_only_selection` now short-circuits Activate,
RightClick, DeselectAll, SelectAll, SelectBox and Drop onto the Outliner-only actions whenever sync
is off, and `RowContext::own_selection` makes `mark_object` and `mark_collection` draw the highlight
from that selection. Both of the crate's entry points take the area, because the selection is kept
per `workspace#area`.

A drop drags what the Outliner has selected, as the reference does: `drop_outliner_selection` builds
`outliner_drop_items` from the own selection, taking each row's `container` as the parent it leaves,
and activates the row under the pointer first when that row is not already in the selection.

## D-7048 · `outliner_popup_content`'s menu shape still follows the clicked row, not the Outliner's own selection
**Where:** crates/hosting/src/ffi_outliner/melyth_outliner_snapshot.rs, crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_menus.rs, crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_menu_commands.rs

`outliner_context_menu` picks which menu to draw from the element that was clicked, and that is
independent of the flag: a right-click on a collection draws the collection menu whether or not the
selection syncs. So the popup's shape is left reading the clicked row, and only what the chosen row
*acts on* is redirected (D-7049). The right-click itself activates the row through the Outliner-only
path when sync is off, which is what makes the two agree.

## D-7050 · The per-area editor key is `editor_area_key`, because three editors now key state by it
**Where:** crates/hosting/src/ffi_screen/melyth_screen_refresh.rs, crates/hosting/src/ffi_screen/melyth_screen_commands.rs

`animation_area_key` built the `workspace#area` key that the animation editors' state hangs on. The
Outliner's sync flag and own selection (D-7046) and the Image Editor's Realtime Updates hold
(D-7040) are kept the same way, so the name no longer said what it did (R-10) and is now
`editor_area_key`. The Image arm of the refresh sets the region's area key and passes it to the
snapshot, which is what lets the menu row and the gesture name their own area.

## D-7222 · A file request names the field the action it carries takes
**Where:** crates/hosting/src/ffi_editor_snapshots/melyth_text_editors_snapshot.rs

The screen reply's `file_open` channel used to write the chosen path into the carried action as
`path` with a `relative_path` beside it, which is what `DataAction::OpenCacheFile` takes.
`TextAction::Open` takes `filepath` and denies unknown fields, so the request now carries
`path_key` and the shell writes the path into that field, adding `relative_path` only for the
actions that declare it.

## D-7227 · An Outliner display mode that arrives later says so instead of drawing nothing
**Where:** crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_view_rows.rs

`view_layer_snapshot` returned with no rows whenever the chosen display mode carried an `arrives`
id, so picking Library Overrides or Data API gave a blank editor with nothing to read. The snapshot
now carries the mode's name and the issue it arrives with in the `OutlinerMessage` the region
already draws for an empty Unused Data listing. Library Overrides and Data API are drawn since
D-9110–D-9121, so the Video Sequencer mode (#159) is the one this rule still answers for.

## D-7871 · Undo groups a body edit exactly as the reference's operator flags do, so typing undoes one keystroke at a time

**Where:** crates/hosting/src/ffi_editor_snapshots/melyth_text_editors_snapshot.rs, crates/interface/src/text_editors/text_editor_keys.rs

The reference's text undo system pushes one step per undo-flagged operator and stores the whole
text's state in it: `text_undo.cc:135-172` encodes the text before and after each operator, and
`text_ops.cc` gives `TEXT_OT_insert` (3742), `delete` (2590), `line_break` (1339), `indent` (1241),
`unindent` (1282), `comment_toggle` (1403), `duplicate_line` (1072), `move_lines` (1722), `cut`
(1159), `paste` (1024), `replace` (3919) and `autocomplete` `OPTYPE_UNDO`, while `text.move`,
`move_select`, `cursor_set`, `selection_set`, `select_all`, `select_line`, `select_word`, `jump`,
`scroll` and `overwrite_toggle` carry no flag at all. There is no coalescing: a typed character is
its own undo step.

`session-text-core`'s `edit_text` already matched that — a labelled `Command::SetText` for each
edit, `execute_unrecorded` for each cursor move — so the join needs nothing of its own: one key
press becomes one action, and the undo stack the body produces is the reference's. The reference's
way, adopted, not a decision.

**Proved by:** the two `melyth.engine.undo()` steps in
`typing_in_the_body_edits_the_engines_text_and_each_insert_is_one_undo_step`.

## D-12220 · C exports that only the deleted Swift host called, and that carried JSON, are removed
**Where:** crates/hosting/src/ffi_screen/melyth_screen_commands.rs, crates/hosting/src/ffi_screen/screen_command_outcome.rs

The Swift host is deleted (D-11971). Of the bridge's 375 C exports, 30 are called by the reference's C code, two by
the operator capture script through `ctypes`, and the rest by nothing. 120 of those took or returned JSON text
(`*_json` arguments, `char *` replies built with `json!`). They are removed with their header lines, and so is the
JSON reply path they used (`respond_to_event`, `advance_screen`, `route_reply`, the screen and region `reply_json`) and
the `CommandOutcome` fields only that reply read (popups as JSON, colour picker, info log, changed preferences,
opened and selected files, the saved Outliner view). The Rust host reads `CommandOutcome`'s typed fields and
`ScreenEntry::opened_popups`; nothing it reads changed. The 217 dead exports that carry no JSON stay: they are the
routes #1985 ports to the Rust host. Part of #2263.

## D-12225 · The animation and clip editors build typed animation and clip actions
**Where:** crates/hosting/src/ffi_editor_snapshots/melyth_animation_editors_commands.rs, crates/hosting/src/ffi_editor_snapshots/melyth_animation_editors_edits.rs, crates/hosting/src/ffi_editor_snapshots/melyth_animation_editors_engine.rs, crates/interface/src/media_editors/melyth_media_editors_clip_commands.rs

The Dope Sheet, Graph, Drivers and NLA editors wrote `edit_channels`, `edit_nla`, `select_keys`, `edit_keys`,
`edit_markers`, `edit_action`, `replace_curve` and `replace_strip` as JSON with the action name and its operation's
field name passed as strings, and decoded them with `action_from_value`. They now build `AnimationAction` with
`ChannelOperation`, `NlaOperation`, `KeySelection`, `KeyOperation`, `MarkerOperation` and `ActionOperation`, and
the channel toggle maps to `ChannelSetting` by a match instead of by its name. The clip editor's view and display
toggles build `ClipAction::ViewSet`, `GraphDisplaySet` and `DopesheetDisplaySet` with the one field the control names.
Three JSON uses stay, each with its own later change: a channel row's key is its `ChannelKind` written as JSON text
(the key the interface's operator ids carry), a curve or strip modifier's setting is edited by its serialised field
name, and the editors' area preferences are kept as JSON values in the preferences store. Part of #2263.

## D-9000 · The media editors' snapshot module is owned by arm, and its two clip-facing lines are the file owner's

**Where:** crates/hosting/src/ffi_editor_snapshots/melyth_media_editors_snapshot.rs

`melyth_media_editors_snapshot.rs` builds the content for the sequencer, the clip editor and
preferences in one place, so two rounds of work meet in it. The sequencer and preview arms were
written here with the preview content and the Strip tab; the clip editor's Graph and Dope Sheet views
were written elsewhere, in `clip_graph_layout.rs` and `clip_dopesheet_layout.rs`, and were
unreachable while `clip_content_of` still refused any view but Clip with a #1211 notice and
`apply_media_editor_command` did not consult `clip_editor_action`. Both are two lines in this file
and are made by its owner rather than left for a third round, with the notice and the now-unused
`ClipEditorViewType` import removed.

## D-16041 · The traced row test steps a value inward when its step would leave the property's range

**Where:** crates/hosting/tests/hosting/properties_rows/traced_property_edits.rs, crates/hosting/tests/hosting/properties_rows/property_row_regressions.rs

The traced row test edits every settable row by a fixed step and expects the edit to publish a key.
Eight rows (`parent_bone_head_tail_factor`, `shadow_resolution_scale`, `volumetric_ray_depth`,
`audio_volume`, `simplify_child_particles`, `simplify_volumes`, a line style's `alpha` and `length_max`)
start at the top of their hard range, so the step clamped back to the same value: the transaction
applied nothing, which is right (invariant 4), and published nothing. Their write paths were never
at fault. The test now steps up when that stays inside the property's hard range (its control's
range where no reading exists), down when that does, and to the far end of a range narrower than
the step; only a range of one value still steps out of it and fails, as before. It flips a boolean
array's elements and steps a whole-number array by one. No numeric row is skipped: every row makes
a real change and its key is checked.

## D-20305 · A Weight Paint or Vertex Paint press drives the paint stroke along the drag, as a sculpt brush does

**Where:** crates/hosting/src/interface_orchestrator/pointer_picks.rs, crates/hosting/src/interface_orchestrator/pointer_picks/sculpt_stroke.rs, apps/melyth/src/interface_session/operator_outcomes.rs

The reference's Weight Paint and Vertex Paint keymaps bind a left press to `paint.weight_paint` and `paint.vertex_paint` (`km_weight_paint`, `km_vertex_paint`, Ctrl or Command for `invert`), modal strokes that paint along the drag and register once on release (`paint_stroke_modal`). Melyth ran those rows from the operation table as one immediate action at the press point, so a drag painted one dab (keymap cases 538 to 540 and 568 to 570). The engine already routes a stroke by the active paint mode (`PaintStrokeEngine::begin_paint_stroke`: vertex, weight, texture or sculpt), so both operators are now view operators that begin that stroke, and the session follows and ends it on the pointer's moves and release, as it does for `sculpt.brush_stroke` (`drives_paint_stroke`). The Shift rows' smooth switch (cases 541, 571) is D-20401.

**Proved by** `weight_and_vertex_paint_presses_drive_the_same_stroke_as_a_sculpt_brush` in `crates/hosting/src/interface_orchestrator/pointer_picks/sculpt_stroke.rs` and `pointer_pick_rows_resolve_their_operator_ids_and_variants` in `crates/hosting/src/interface_orchestrator/pointer_picks.rs`; no build or test run in the session that wrote it.

## D-20402 · A Texture Paint press in the 3D View drives the paint stroke along the drag

**Where:** crates/hosting/src/interface_orchestrator/pointer_picks.rs, crates/hosting/src/interface_orchestrator/pointer_picks/sculpt_stroke.rs

`paint.image_paint` is the reference's modal paint stroke in Texture Paint mode (`km_image_paint`), painting along the drag and registering once. Melyth ran it in the 3D View from the operation table as one action at the press point, the one-dab root cause D-20305 fixed for Weight and Vertex Paint. It is now a view operator that begins the engine's paint stroke (`PaintStrokeEngine::begin_paint_stroke` routes Texture Paint to `begin_texture_paint_stroke`), and the session follows and ends it on the pointer's moves and release (`drives_paint_stroke`). A press outside a 3D View has no view place and still reaches the operation table, so the Image Editor's route is unchanged.

**Proved by** `weight_and_vertex_paint_presses_drive_the_same_stroke_as_a_sculpt_brush` in `crates/hosting/src/interface_orchestrator/pointer_picks/sculpt_stroke.rs` and `pointer_pick_rows_resolve_their_operator_ids_and_variants` in `crates/hosting/src/interface_orchestrator/pointer_picks.rs`; no build or test run in the session that wrote it.

## D-21014 · Hosting names the face-set visibility change through sculpt-paint-core

**Where:** crates/hosting/src/interface_orchestrator/pointer_picks/face_set_visibility.rs, crates/hosting/Cargo.toml, architecture.toml

The H and Shift H pointer picks in Sculpt Mode turn the pressed row's typed choice into the typed
`FaceSetVisibilityChange` the sculpt action carries, so no operator string is matched during the event
(answer 8). That type lives in `melyth-sculpt-paint-core`, which hosting had only as a test dependency.
It becomes a normal dependency: sculpt-paint-core is a kernel crate ranked below hosting, so the edge
follows the layer ranks (R-2), and the type is not restated in hosting (R-9).

## D-6519 · A physics tab's own operators become actions in the region, and one that takes a choice carries it in its id
**Where:** crates/hosting/src/interface_region_content/melyth_region_properties/melyth_region_physics_commands.rs, crates/hosting/src/interface_region_content/properties_commands.rs, crates/interface/data/interface/panels/physics_layouts_fluid_and_paint.tsv

The Physics, Particles and Scene tabs draw forty-three operator rows. The modifier add and stack
rows already reach the engine (`ModifierAddOperators`, `StackOperator`) and the Cache rows carry
their cache (D-6515); the rest — `object.forcefield_toggle`, the seven `rigidbody.*` rows, the two
particle system slot rows, `dpaint.*`, `boid.*`, `particle.target_*`, `particle.dupliob_*` and the
three `object.simulation_nodes_cache_*` rows — matched no site, so the press fell through to the
Swift registry, which has no operator of those names, and did nothing. The in-app check found it.

Each of those operators names an action whose parameters are all optional, acting on the active
object, system or canvas exactly as the reference's operator does, so the region turns the operator
id into `{"action": <tag>}` and the session does the rest. No new action, and nothing is decided
twice (R-5).

Four of them take one choice: the reference writes `dpaint.type_toggle` with `type` CANVAS or BRUSH
and `dpaint.output_toggle` with `output` A or B. A layout table's operator row has no argument
column, and adding one would change the grammar for four rows. Instead the choice goes in the id, as
`object.modifier_add.<type>` and `wm.properties_add.<owner>` already do: `dpaint.type_toggle.canvas`,
`dpaint.output_toggle.b`, and the region reads the suffix back.

## D-7726 · Each boid rule type is its own operator id, and the Texture Specials items are the slot clipboard's

**Where:** crates/hosting/src/interface_region_content/melyth_region_properties/melyth_region_physics_commands.rs, crates/interface/data/interface/panels/physics_layouts_particles.tsv

The reference's Boid Brain Add is a menu whose eight items each call `boid.rule_add` with their own
`type` (`../blender/source/blender/editors/physics/particle_boids.cc:40-62`), and Texture Specials holds
Copy and Paste Texture Slot Settings (`../blender/scripts/startup/bl_ui/properties_texture.py:30-32`).
Melyth's physics layout rows carry an operator id, and a chosen value reaches an action through the
physics tab's chosen-operator table, which already carried Dynamic Paint's type and output toggles. So
`boid.rule_add.goal` through `boid.rule_add.fight` are eight ids on one action, matching the ids the
recorded panels already draw, and `texture.slot_copy` and `texture.slot_paste` are ids on their own
actions. The Custom Properties New button takes the suffixed form every other tab uses,
`wm.properties_add.particle_settings`, and is answered in the engine, where the active system's settings
id is known, rather than in the shell's owner table.

## D-10908 · The node editor has one file drop, which splits the paths by extension

**Where:** crates/hosting/src/ffi_screen/melyth_screen_commands.rs, crates/hosting/src/ffi_editor_snapshots/melyth_node_editor_commands.rs

The reference reaches `node.add_image` through a file handler and `node.add_import_node` through a
dropbox, but a drag carries one list of paths either way. `melyth_screen_drop_node_files` splits
that list once — images and movies to `AddImageFiles`, `.csv`, `.obj`, `.ply`, `.stl`, `.txt` and
`.vdb` to `AddImportNodes` — so a mixed drop adds both sorts and the host has one entry point to
call.

## D-10917 · The Node Wrangler menu rows are read as one row id

**Where:** crates/hosting/src/ffi_editor_snapshots/melyth_node_editor_commands.rs
crates/interface/src/node_editor/region_commands.rs

Node Wrangler's menu rows carry their arguments in the row id, as `node.nw_merge_nodes.alphaover.mix`
or `node.nw_link_active_to_selected.replace.use_node_name.no_use_outputs_names`. Giving each row its
own interface operator would spread one menu over twenty variants, so the node editor sends the row
id as `WrangleNodes { row }` and one function turns it into the node operation it names. The
arguments are read where they are written, and a new row needs no new variant.
