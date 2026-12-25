# Decisions: tools

## D-5796 · The app bundle records which configuration built it, and the latency harness reads that rather than guessing

**Where:** tools/interface-latency/melyth_interactions.py

#1911 asked the latency harness to record the configuration each figure was measured in, because
`apps/macos/run.sh` defaults to `CONFIG=debug` while the site compares Melyth's figures against the
standard suite's shipped release build.

The harness's first answer read the configuration out of the binary, running `strings` over
`Contents/MacOS/Melyth` and looking for `/target/release/` against `/target/debug/`. Measured on
2026-11-18, that answered `unknown` on every run: a debug build carries both paths, because the
shared build directory's dependency paths reach the binary alongside the profile's own, so neither
test is exclusive and the function falls through to its last branch. A figure that cannot name its
configuration is a figure the harness refuses to publish, so the refusal fired on every run and
nothing could be measured at all.

The configuration is known for certain in one place only: `run.sh`, which chose it. It writes it to
`MelythBuildConfiguration` in the bundle's `Info.plist`, beside `MelythCommit` and
`MelythCommitDate`, which are recorded there for the same reason. The harness reads the key with
`plistlib`. A bundle built before this key existed, or assembled by something other than `run.sh`,
still answers `unknown`, and the refusal still holds — the harness never infers a configuration it
was not told.

## D-7502 · A cropped piece is cropped to the bar the production layout drew, never to a copied height

**What.** The `viewport-header` and `header-tooltip` shots lay the whole 1280 x 720 point chrome out
and keep the top band of the painted target. The band's height is read back out of the draw list:
the first full-width rounded box at the region's origin, which is the header backdrop
`lay_out_header` pushes.

**Where:** tools/ui-shots/src/viewport_chrome_shots.rs

**Why.** The header's height, 26 points, is a private constant of
`crates/interface/src/viewport_chrome/header_layout.rs`, and it is restated in five other crates
(`interface-screen`, `interface-media-editors`, `interface-text-editors`, `interface-window-bars`
and `interface-top-bar`). Copying a sixth number into the harness would let a shot keep cropping at
26 points after the header changed, which is the one failure a verification tool must not have, so
the crop is derived from what was drawn. Laying the chrome out at the full viewport size and
cropping afterwards also keeps the layout the real one: a region asked to be 26 points tall is not
the region the app lays out.

## D-7503 · The tooltip shot hovers a real header button and draws the text with the production bubble

**What.** `header-tooltip` finds the leftmost header button whose hit target carries a tooltip, sends
`RegionEvent::PointerMoved` at its centre through `ViewportChromeRegion`, takes the text from the
region's reply, splits it into lines on newlines as the app does, and opens it as
`PopupContent::Report` through `PopupRegion` placed below the button. The shot is the hovered chrome
with the bubble's items moved to the bubble's placed rectangle, and the terminal line names the
button the tooltip belongs to.

**Where:** tools/ui-shots/src/viewport_chrome_shots.rs

**Why.** Both halves of a tooltip are production code and neither may be imitated: the text is
whatever the hovered control says, and the bubble is the one the popup stack draws. Choosing the
button by hand would make the shot stale the moment the header's controls move, so the harness picks
the leftmost header target that has a tooltip and prints which one that was. The chrome is laid out
again after the hover, so the shot also shows the button in its hovered state, which is what a
person comparing against the reference needs to see.

## D-7504 · The pieces that need session state carry a named fixture, because the real state is behind the engine crates

**What.** `tools/ui-shots/src/shot_scene.rs` holds three fixtures: the Object Mode chrome snapshot
(the default tool settings' pivot point and transform orientation, the sixteen object-type rows all
shown and selectable, and `Cube` as the active object), the workspace sidebar's eighteen workspaces,
and the status bar's hints, scene statistics and version. Nothing else in the harness carries
interface state.

**Where:** tools/ui-shots/src/shot_scene.rs

**Why.** In the app each of these comes from a session: the object-type rows from
`melyth_engine_view_core::object_type_filter::ObjectTypeFilter::rows`, the workspace list from
`melyth_workspace::workspace::Workspace::shown`, and the status bar from
`melyth_ffi_editor_snapshots::melyth_window_bars_snapshot::status_bar_snapshot`. Each of those three
crates pulls in the whole engine — `engine-view-core` and `engine-jobs-core` each depend on about
fifty crates — so a harness that read them would take minutes to build and would not be instant,
which is the only reason the harness exists. The fixtures therefore use the production snapshot
types and the values the real defaults produce, and the duplication is recorded here rather than
hidden: the way to remove it is to move the pure view data (`ViewObjectType` and `ObjectTypeFilter`,
whose only engine tie is `ViewObjectType::of`, and the workspace table) down into `packages/`, after
which the harness reads it and these fixtures shrink to a scene description.

## D-7505 · The reference's picture comes from a background copy's own window, captured by its id and never fronted

**What.** `cargo xtask ui-shots` writes a pair per piece: Melyth's painted PNG and, wherever the
reference can be made to show the piece, a PNG of the reference itself. The reference is run twice.
Once with `-b --factory-startup --python` for its numbers, because background mode reads its screen,
areas and regions but draws nothing: `bpy.ops.screen.screenshot` and `bpy.ops.screen.screenshot_area`
each fail their poll with "context is incorrect", and still fail under a full `temp_override` of the
window, screen and area, there being no GHOST window to read pixels from. Once windowed, for the
picture: `open -g -F -n /Applications/Blender.app --args --factory-startup --no-window-focus -p 0 0
1280 720 --python reference-stage.py`, then `screencapture -l <windowID> -x -o`, then the copy is
quit. `reference-stage.py` dismisses the splash with `wm.read_homefile(use_factory_startup=True)`,
opens the piece's popover with `wm.call_panel(keep_open=True)` under a `temp_override` of the window,
the VIEW_3D area and its header region, and hands back the window number, the window's pixel size and
every region's rect, from which a region is cropped out of the capture.

**Where:** tools/ui-shots/src/reference_capture.rs, tools/ui-shots/src/reference_probe.rs
tools/ui-shots/src/png_file.rs, tools/ui-shots/src/pair_catalogue.rs

**Why.** The person asked for a picture of the control in the reference beside a picture of the
control in Melyth, and the first answer here was that it could not be done. It can: the rule is that
the person's screen, pointer and focus are never touched, not that no window may exist, and `PR.md`
§3 already runs Melyth's own in-app checks against a background copy on exactly that reading.
`--factory-startup` keeps the copy off the person's preferences and startup file, so the picture is
the same every run and nothing of theirs is read or written. `-p 0 0 1280 720` fixes the window's
size, so the crops are the same every run. `--no-window-focus` keeps the keyboard where it was.

## D-7506 · A pair's verdict is computed from named readings, never left to the eye

**What.** Each piece's reference side is a list of readings. A reading is a number in points, shares
or a count, or a phrase, with the reference's value, Melyth's measured value and where the
reference's value came from. Melyth's value is measured from the production draw list and region, not
restated: the header's height from the header backdrop it drew, a popover's block width from
`ViewportPopoverRegion::width_points`, a popup's options and toggles by counting hit targets of each
`WidgetKind`, the tooltip's padding from the leftmost text run and the highest glyph top in the
bubble's own draw list. Points match within half a point and phrases must be equal; the verdict is
`matched`, `DIFFERS on n` with a line per difference, `NO REFERENCE EQUIVALENT` or `NOT PROVED`.
`ui-shots` exits non-zero when any asked pair differs or could not be proved.

**Where:** tools/ui-shots/src/pair_reading.rs, tools/ui-shots/src/interface_shot.rs
tools/ui-shots/src/reference_pairs.rs

**Why.** "Look at the two pictures" is what made parity claims unverifiable in the first place, so
the comparison is stated rather than looked at: a difference names the reading, the reference's
number and Melyth's. Measuring Melyth's side out of the draw list rather than reading a constant is
what stops the harness from agreeing with a stale copy of a number (the same reason D-7502 derives
the crop). The non-zero exit makes "did it match?" answerable without reading anything, which is what
a later session needs; the run still writes every picture and record first, so a failing exit never
costs the evidence.

## D-7508 · A piece the reference does not have says so, and is never counted as a match

**What.** The `workspace-sidebar` pair's verdict is `NO REFERENCE EQUIVALENT`: the reference has no
workspace sidebar, its workspaces being tabs across the top bar
(`blender/scripts/startup/bl_ui/space_topbar.py`). The record says there is no reference picture and
no reference number, and that the pair is not evidence of a match either way.

**Where:** tools/ui-shots/src/reference_pairs.rs

**Why.** Melyth's own surfaces are the ones most likely to be quietly recorded as matching, because
there is nothing to disagree with them. Naming the absence keeps the catalogue honest, and keeps a
later session from reading a blank reference side as agreement.

## D-7509 · The background copy is found and quit by its own pid, never by application name

**What.** The staging script writes its pid before anything else and finds its own window through
`CGWindowListCopyWindowInfo` with `ctypes`, keeping the entry whose `kCGWindowOwnerPID` is
`os.getpid()` and whose `kCGWindowLayer` is 0. The harness captures that window number and kills
that pid. No step of it ever matches on "Blender", lists the person's applications or quits a process
it did not launch.

**Where:** tools/ui-shots/src/reference_capture.rs

**Why.** The reference application is the person's own and they may have it open with unsaved work.
Matching by name would capture their window into Melyth's catalogue and, worse, `kill` it. Matching
on the pid that `open -n` produced cannot reach any other copy, and `-n` guarantees a new process
rather than activating theirs.

## D-7510 · `open -g -F -n` and not `-j`, because a hidden application has no backing store

**What.** Melyth's own background copies are launched with `open -j -g -F -n` (`PR.md` §3). The
reference's copy drops the `-j`.

**Where:** tools/ui-shots/src/reference_capture.rs

**Why.** `-j` hides the application, and a hidden window has no backing store, so
`screencapture -l <id>` fails with "could not create image from window". Tried, and that is what it
answers. Without `-j` the copy still opens behind everything (`-g`) and still takes no keyboard
(`--no-window-focus`), so the person's screen, pointer and focus are untouched either way; only the
backing store differs. Melyth's own copies keep `-j` because they are driven through `inject_input`
and never captured by window id.

## D-7511 · A piece the reference will not show stays numbers against numbers, and records exactly what was tried

**What.** Three pieces have no reference picture, and each record says which it is and what was tried
before giving up. `transform-pivot-point`: the reference has no `VIEW3D_PT_pivot_point` panel, its
header drawing `layout.prop(tool_settings, "transform_pivot_point", text="", icon_only=True)`
(`blender/scripts/startup/bl_ui/space_view3d.py:734`) whose dropdown the interface builds itself;
`wm.call_panel` answers that the panel does not exist, and the only pivot menu class,
`VIEW3D_MT_pivot_pie` (`:6151-6168`), is a pie menu on a shortcut, a different surface.
`header-tooltip`: the reference builds a tooltip from the window manager's own timer over a real
pointer resting inside the window
(`blender/source/blender/editors/interface/regions/interface_region_tooltip.cc`), nothing in `bpy`
opens one, and moving the person's pointer or posting a synthetic event is forbidden here.
`workspace-sidebar`: the reference has no such surface.

**Where:** tools/ui-shots/src/reference_capture.rs

**Why.** "It cannot be captured" is the sentence that stopped this tool being finished once already.
Writing down the operator that was called and the answer it gave turns the claim into evidence a
later session can check in a minute, and keeps a pair that proves less from reading like one that
proves more.

## D-7512 · Two pictures are never compared pixel by pixel; the verdict stays with the numbers

**What.** Where both sides have a picture, the record says "picture against picture" and both PNGs
sit in the piece's folder. The verdict is still computed from the readings of D-7506, and the record
says so.

**Where:** tools/ui-shots/src/pair_catalogue.rs

**Why.** Melyth and the reference paint with different renderers, fonts and icon art, so a pixel
difference between their pictures carries no information about whether the layout matches: a
comparison that always fails is a comparison nobody reads. The pictures answer "does it look like
that?", which is what the person asked for and what only an eye can answer; the readings answer "is
it that?", and only the second can be a pass or a failure the gate acts on.

## D-11392 · The latency harness asks what the machine is doing now, and judges by the usual sample
**Where:** tools/interface-latency/melyth_interactions.py

`other_processes_percent` summed `ps -Ao pcpu`, which on macOS is each process's CPU averaged over
its whole lifetime. On a machine up for nine days the window server alone read 26% whatever it was
doing at that moment, so the harness reported 36 to 496% of a core and refused to publish every run,
including runs whose own five medians agreed within 2 ms. The check could not pass, which makes it
useless rather than careful.

It now takes two snapshots of per-process CPU time a second apart and divides the difference by the
elapsed time, counting only processes that are neither the app, the harness nor the editor driving
it. That reads what the machine is doing while the runs go: 20% on a quiet machine here, with spikes
to 40%.

The verdict reads the median of its samples rather than the busiest one, and prints both. A
one-second spike cannot move the median of five run medians, so refusing a run for it threw away
measurements that were sound. A machine whose usual sample is above `BUSY_PERCENT` still has its
figures refused.

## D-22239 · A push of the interface is checked by its own hook and the engine's gates

**Where:** tools/githooks/pre-push, .claude/rules/workflow.md

2026-12-25 (opensegra/melyth#2744). After the split nothing checked a push of this repository. The hook runs clippy on
the crates the push touches, then the architecture gates. The gates are programs of the engine's repository, so the hook
runs them from the checkout beside this one, or from `MELYTH_ENGINE_ROOT`, and points them at this checkout. It refuses
the push when that checkout is missing, because a push nothing checked is what it exists to stop.
