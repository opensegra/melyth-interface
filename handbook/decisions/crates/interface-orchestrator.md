# melyth-interface-orchestrator decisions

## D-22000 · The interface side of D-11: What the session owns, and what stays at the C boundary
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-11 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-11; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-11 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22001 · The interface side of D-109: Picking renders one pixel into an id buffer, and each mesh is its own instance
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-109 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-109; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-109 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22002 · The interface side of D-112: The gizmo is screen-sized, sits on the part's pivot, and turns pointer pixels into a placement
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-112 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-112; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-112 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22003 · The interface side of D-121: The outline error on the model is the gap between the two edges, across a band at each view's rim
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-121 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-121; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-121 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22004 · The interface side of D-123: Re-sending the gizmo's mode does not end a drag in progress
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-123 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-123; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-123 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22005 · The interface side of D-141: The solved skeleton is drawn in front of the model, hollow until the checklist measures it
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-141 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-141; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-141 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22006 · The interface side of D-188: The 3D view uses the reference's viewport lens, its factory start view, and orbits all the way round
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-188 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-188; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-188 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22007 · The interface side of D-189: Lights are drawn as constant-size screen markers with a ground line; the camera's up triangle is filled
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-189 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-189; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-189 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22008 · The interface side of D-211: The active object's origin is a rimmed orange dot on top; the 3D view follows the light and dark appearance
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-211 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-211; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-211 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22009 · The interface side of D-226: Lights, cameras and empties are picked by their projected wires, on the CPU
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-226 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-226; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-226 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22010 · The interface side of D-227: Modal transform: one batch per frame about the median origin, in the reference's global axes; cancel drops the step
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-227 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-227; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-227 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22011 · The interface side of D-228: Memory is measured on a release build by a background copy, against target ceilings
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-228 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-228; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-228 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22012 · The interface side of D-242: Meshes are uploaded once per solve and drawn with a placement; moving a part uploads nothing
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-242 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-242; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-242 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22013 · The interface side of D-246: Join waits for the user's drag to end; the parts are drawn meanwhile
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-246 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-246; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-246 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22014 · The interface side of D-252: One renderer per device and colour format, shared by every viewport
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-252 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-252; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-252 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22015 · The interface side of D-303: With Proportional Editing on, every nearby object is in every frame's batch
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-303 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-303; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-303 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22016 · The interface side of D-306: ⇧ right-click finds the surface on the CPU and the cursor is drawn by the interface
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-306 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-306; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-306 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22017 · The interface side of D-315: Snapping is settled per transform: targets gathered once, the base chosen per frame
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-315 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-315; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-315 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22018 · The interface side of D-470: A light is picked anywhere inside its dashed ring and along its ground line, as measured live
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-470 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-470; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-470 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22019 · The interface side of D-493: Local View is a per-view filter the engine reads only while that view is speaking
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-493 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-493; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-493 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22020 · The interface side of D-500: The Move gizmo's view circle and plane squares, laid out as the reference's
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-500 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-500; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-500 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22021 · The interface side of D-540: A gizmo handle drag is the modal transform, started constrained to the handle, confirmed on release
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-540 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-540; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-540 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22022 · The interface side of D-547: The gizmo snaps by the popover too, through the same rules on `Snapping`
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-547 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-547; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-547 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22023 · The interface side of D-575: The 3D view is encoded for Display P3 and tagged so, and every other render stays sRGB
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-575 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-575; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-575 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22024 · The interface side of D-582: An orientation is a set of axes chosen when a transform begins; Local keeps one set per object
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-582 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-582; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-582 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22025 · The interface side of D-590: Duplicate Objects and Duplicate Linked copy the selection and move it, as one step
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-590 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-590; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-590 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22026 · The interface side of D-592: Overlays are per-view flags the scene filling and the floor shader read
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-592 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-592; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-592 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22027 · The interface side of D-630: Tab follows the reference's toggle, and in Edit Mode objects are neither selected nor transformed as objects
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-630 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-630; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-630 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22028 · The interface side of D-655: Switching G, R and S keeps the constraint and the first press, as the reference does
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-655 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-655; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-655 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22029 · The interface side of D-685: While a transform runs, selected objects are outlined and drawn in the transform colour
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-685 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-685; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-685 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22030 · The interface side of D-741: During a transform the gizmo shows only the part matching its kind and constraint, built from the transform
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-741 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-741; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-741 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22031 · The interface side of D-776: A gizmo handle grabs on a drag, not a press: a click on it selects what's under it
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-776 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-776; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-776 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22032 · The interface side of D-813: An element is picked on the CPU, as the reference's solid-shading pick measured: 75 points by Manhattan distance, hidden elements skipped, a face only under the pointer
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-813 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-813; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-813 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22033 · The interface side of D-845: ⌘-click selects by origin: the nearest origin within 100 pt, cycling past the active object
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-845 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-845; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-845 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22034 · The interface side of D-865: ⌥-click opens the Select Menu: every object under the pointer, nearest first, from a CPU pick
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-865 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-865; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-865 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22035 · The interface side of D-900: Gizmo handles rest at alpha 0.6 and the one under the pointer shows at 1.0; the trackball shows a faint disc only while hovered
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-900 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-900; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-900 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22036 · The interface side of D-911: A view picks a camera, light or empty only while it draws its extras
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-911 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-911; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-911 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22037 · The interface side of D-917: Face Orientation blends the reference's back-face red over the shading, in scene-linear colour
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-917 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-917; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-917 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22038 · The interface side of D-919: Dragging the 3D cursor is a move of the cursor: the modal transform with the cursor as its only target
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-919 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-919; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-919 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22039 · The interface side of D-993: The overlay's lines and fills are written into buffers a view keeps
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-993 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-993; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-993 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22040 · The interface side of D-995: Wireframe is one shared edge buffer per mesh, filtered and coloured in the vertex shader as the reference measures
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-995 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-995; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-995 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22041 · The interface side of D-1066: Melyth ▸ System holds the reference's system tools
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1066 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1066; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1066 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22042 · The interface side of D-1094: Tool settings are the project's, as the reference keeps them in the scene
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1094 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1094; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1094 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22043 · The interface side of D-1100: HDR displays: PQ and HLG on a half-float surface while one is chosen, and views matched by name
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1100 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1100; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1100 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22044 · The interface side of D-1106: Off-screen frames reuse the window's renderer, read back as RGBA, and free their targets at once
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1106 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1106; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1106 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22045 · The interface side of D-1169: Redraw Timer submits without waiting, run_operator returns reports, and scripted input draws what a hidden window would
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1169 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1169; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1169 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22046 · The interface side of D-1200: An orbit that starts upside down turns the other way round
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1200 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1200; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1200 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22047 · The interface side of D-1202: Orbit and zoom are gestures that follow the Navigation preferences
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1202 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1202; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1202 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22048 · The interface side of D-1204: View steps, framing, Zoom Region and View Lock
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1204 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1204; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1204 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22049 · The interface side of D-1205: Camera view looks through the scene camera with the reference's framing
**Where:** crates/interface-orchestrator/src/ffi_view/through_camera.rs, crates/interface-orchestrator/src/ffi_view/through_camera_state.rs

**Why.** D-1205 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1205; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1205 is carried by the view's look through a camera and the view's look-through state. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22050 · The interface side of D-1213: Walk and Fly are the reference's navigation, as pure state machines driven from the view
**Where:** crates/interface-orchestrator/src/fly_navigation.rs

**Why.** D-1213 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1213; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1213 is carried by fly navigation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22051 · The interface side of D-1214: A 3D mouse navigates as the reference's four NDOF operators, through the installed 3Dconnexion driver
**Where:** crates/interface-orchestrator/src/ffi_view/ndof_view.rs, crates/interface-orchestrator/src/ffi_view/first_person.rs

**Why.** D-1214 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1214; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1214 is carried by the view's NDOF navigation and the view's first-person navigation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22053 · The interface side of D-1234: An orthographic axis view draws the grid in its own plane; Subdivisions divides it without units
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1234 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1234; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1234 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22054 · The interface side of D-1251: Look at Surface aims by the surface the pointer is over, from the start each frame
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1251 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1251; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1251 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22055 · The interface side of D-1252: To Sphere, Shear, Bend and Push/Pull are modal kinds whose motion is worked out per point
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1252 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1252; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1252 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22056 · The interface side of D-1254: Typed values during a transform are the reference's numeric input: a value per component, a cursor, and expressions
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1254 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1254; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1254 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22057 · The interface side of D-1259: Cursor to Grid and Selection to Grid take the view's grid step as an argument
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1259 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1259; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1259 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22058 · The interface side of D-1267: Holding ⌥ unclamps Bend, as the reference's alternate-transform flag does
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1267 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1267; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1267 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22059 · The interface side of D-1270: ⇧Tab during a transform switches Snap without an undo step
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1270 ([app/melyth.md](../app/melyth.md)) constrains code in both repositories. Its why and its engine rule stay in D-1270; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1270 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22060 · The interface side of D-1295: Auto Merge & Split is the reference's intersection pass, with brute-force overlap in place of its tree
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1295 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1295; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1295 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22061 · The interface side of D-1321: Rip ports the reference's invoke, measuring in the view's pixels and walking corners for loops
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1321 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1321; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1321 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22062 · The interface side of D-1326: The interactive knife is a view's modal, drawn on a tool layer, driven by the reference's modal map
**Where:** crates/interface-orchestrator/src/ffi_view/view_knife.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1326 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1326; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1326 is carried by the view's Knife tool and the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22063 · The interface side of D-1331: Offset Edge Slide is the reference's zero-width offset followed by a one-sided Edge Slide
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1331 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1331; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1331 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22064 · The interface side of D-1351: A turn keeps counting past half a circle, and the Rotation field winds on with it
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1351 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1351; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1351 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22065 · The interface side of D-1406: Point to Target and Rotate Normals capture the corners when they start
**Where:** crates/interface-orchestrator/src/ffi_view/view_point_normals.rs

**Why.** D-1406 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1406; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1406 is carried by the view's Point Normals tool. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22066 · The interface side of D-1471: The Mesh Edit Mode overlays are per-view settings beside the others, drawn as the reference's edit-mesh shaders decide
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1471 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1471; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1471 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22067 · The interface side of D-1563: The Bevel and Inset tools start their modals from the tool's settings
**Where:** crates/interface-orchestrator/src/ffi_view/view_bevel.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1563 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1563; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1563 is carried by the view's Bevel tool and the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22068 · The interface side of D-1564: The Loop Cut tool's preview is kept per view and rebuilt when the mesh or the cuts change
**Where:** crates/interface-orchestrator/src/ffi_view/view_loop_cut.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1564 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1564; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1564 is carried by the view's Loop Cut tool and the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22069 · The interface side of D-1565: Bisect's plane passes through the eye and both ends of the line, as the reference's does
**Where:** crates/interface-orchestrator/src/ffi_view/view_bisect.rs

**Why.** D-1565 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1565; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1565 is carried by the view's Bisect tool. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22070 · The interface side of D-1607: Frame Selected fits the selection's box as the reference's view3d_from_minmax does
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1607 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1607; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1607 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22071 · The interface side of D-1651: Frame All fits every shown object as the reference's view_all does
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1651 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1651; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1651 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22072 · The interface side of D-1660: The Add Cube tool group places a primitive in two steps, ported from the reference's placement modal
**Where:** crates/interface-orchestrator/src/ffi_view/view_placement.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1660 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1660; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1660 is carried by the view's placement tool and the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22073 · The interface side of D-1666: Poly Build highlights the element nearest the pointer ray as the reference's preselect gizmo does
**Where:** crates/interface-orchestrator/src/ffi_view/view_poly_build.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1666 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1666; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1666 is carried by the view's Poly Build tool and the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22074 · The interface side of D-1685: Edit Mode tool gizmos are the reference's gizmo shapes, drawn and hit in the session
**Where:** crates/interface-orchestrator/src/ffi_view/view_tool_gizmos.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1685 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1685; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1685 is carried by the view's tool gizmos and the 3D view's `View`, which only draw the tool gizmos. The engine owns their shapes, their hit test and the gizmo part (`ViewGizmoPart`). The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22075 · The interface side of D-1790: Fresnel ▸ Edit Mode carries a world normal with every Edit Mode edge end, vertex and face dot
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1790 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1790; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1790 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22076 · The interface side of D-1813: The Extrude Region tool and its buttons run Extrude Context and Move; a rip has no panel
**Where:** crates/interface-orchestrator/src/ffi_view/view_tool_gizmos.rs

**Why.** D-1813 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1813; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1813 is carried by the view's tool gizmos. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22077 · The interface side of D-1814: Extrude's adjust gizmo redoes the last Extrude Context and Move from where its move ended
**Where:** crates/interface-orchestrator/src/ffi_view/view_tool_gizmos.rs, crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-1814 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1814; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1814 is carried by the view's tool gizmos and the 3D view's `View`, which only draw the adjust gizmo. The engine's Edit Mode tool gizmos own its shape, its hit test and the redo it runs. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22079 · The interface side of D-1941: Angles between vectors and between rotations are measured without acos, in one helper each, and glam's approximations are refused
**Where:** crates/interface-orchestrator/src/ffi_view/through_camera.rs

**Why.** D-1941 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1941; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1941 is carried by the view's look through a camera. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22080 · The interface side of D-2039: Curve points transform with their handles, and cancelling puts the handle types back
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs, crates/interface-orchestrator/src/ffi_view/view_poly_build.rs

**Why.** D-2039 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2039; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2039 is carried by the 3D view's `View` and the view's Poly Build tool. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22081 · The interface side of D-2319: A click places the text cursor on the text's plane in the view it lands in
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-2319 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2319; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2319 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22082 · The interface side of D-2334: A click near a text box's edge makes it the active box
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-2334 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2334; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2334 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22083 · The interface side of D-2385: The stroke is drawn as the reference draws it, from the tool overlay
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-2385 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2385; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2385 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22084 · The interface side of D-2386: The Curve Pen is a modal over a copy of the curve, applied in one gesture
**Where:** crates/interface-orchestrator/src/ffi_view/view_curve_tools.rs

**Why.** D-2386 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2386; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2386 is carried by the view's curve tools. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22085 · The interface side of D-2829: With X-ray on, Edit Mode picks through the mesh and repeated clicks cycle, as EDBM's find-nearest does
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-2829 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2829; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2829 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22086 · The interface side of D-2954: A click picks the bone part it lands on from the shapes as drawn
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

**Why.** D-2954 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-2954; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-2954 is carried by the 3D view's `View`. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22087 · The interface side of D-3072: A brush stroke is one replayable action, and a drag shows itself as one gesture
**Where:** crates/interface-orchestrator/src/ffi_view/view_sculpt.rs

**Why.** D-3072 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3072; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3072 is carried by the view's sculpt strokes. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22088 · The interface side of D-3179: Rendered shading accumulates while the view is still, through F12's own sampled render
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs, crates/interface-orchestrator/src/ffi_view/view/set_text_cursor.rs

**Why.** D-3179 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3179; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3179 is carried by the view's sample accumulation and the view's text cursor placement. The accumulated view frame is the engine's (`ViewAccumulation`). The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22089 · The interface side of D-3193: Overscan widens the camera by a border, renders it and crops it away
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3193 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3193; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3193 is carried by the view's sample accumulation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22090 · The interface side of D-3203: The Rendered view blurs through the camera without jitter, as the reference's does
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3203 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3203; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3203 is carried by the view's sample accumulation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22091 · The interface side of D-3221: Pixel Size renders the interactive view at a fraction of its pixels and scales it up
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3221 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3221; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3221 is carried by the view's sample accumulation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22092 · The interface side of D-3223: Temporal Reprojection carries the Rendered view's image through camera moves
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3223 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3223; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3223 is carried by the view's sample accumulation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22093 · The interface side of D-3234: Solid's Attribute colour reads the active colour attribute, for meshes and curves
**Where:** crates/interface-orchestrator/src/ffi_view/view/new.rs

**Why.** D-3234 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3234; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3234 is carried by the view's construction. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22094 · The interface side of D-3236: Material Preview runs the real-time engine, whatever the scene renders with
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs, crates/interface-orchestrator/src/ffi_view/view/tests.rs

**Why.** D-3236 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3236; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3236 is carried by the view's sample accumulation and the view's tests. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22095 · The interface side of D-3321: A camera's background images name image data-blocks and sit in the camera's frame
**Where:** crates/interface-orchestrator/src/ffi_view/view/new.rs

**Why.** D-3321 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3321; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3321 is carried by the view's construction. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22096 · The interface side of D-3328: Paint-mode overlays: weight opacity and contours in the weight pass, wire as edit lines, vertex mask opacity stored
**Where:** crates/interface-orchestrator/src/ffi_view/view/set_text_cursor.rs

**Why.** D-3328 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3328; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3328 is carried by the view's text cursor placement. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22097 · The interface side of D-3614: Workbench's viewport anti-aliasing follows the scene in Rendered and Material Preview
**Where:** crates/interface-orchestrator/src/ffi_view/view/new.rs

**Why.** D-3614 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3614; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3614 is carried by the view's construction. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22098 · The interface side of D-3650: The Rendered view shows a pass or a composite from film snapshots taken at doubling sample counts
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3650 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3650; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3650 is carried by the view's sample accumulation. The accumulated view frame is the engine's (`ViewAccumulation`). The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22099 · The interface side of D-3805: The path tracer's camera samples a thin lens as the reference's does
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3805 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3805; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3805 is carried by the view's sample accumulation. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22100 · The interface side of D-3842: A 3D view looking through one eye frames that eye's camera
**Where:** crates/interface-orchestrator/src/ffi_view/through_camera.rs

**Why.** D-3842 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3842; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3842 is carried by the view's look through a camera. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22101 · The interface side of D-3843: The 3D view combines both eyes on the GPU, per view and in any window size
**Where:** crates/interface-orchestrator/src/ffi_view/view/set_text_cursor.rs, crates/interface-orchestrator/src/ffi_view/through_camera.rs

**Why.** D-3843 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3843; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3843 is carried by the view's text cursor placement and the view's look through a camera. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22102 · The interface side of D-3875: The Rendered view through a panoramic camera traces the panorama across the camera frame
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-3875 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3875; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3875 is carried by the view's sample accumulation. The view's sampler is the engine's (`ViewSampler`). The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22103 · The interface side of D-3920: Move and Scale Texture Space are a modal transform of the active object's texture space
**Where:** crates/interface-orchestrator/src/ffi_view/view/switch_transform.rs

**Why.** D-3920 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-3920; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-3920 is carried by the view's switch between transforms. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22104 · The interface side of D-4003: Every reader decodes the view it draws, and each eye of the 3D view gets its own textures
**Where:** crates/interface-orchestrator/src/ffi_view/view/new.rs

**Why.** D-4003 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-4003; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-4003 is carried by the view's construction. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22105 · The interface side of D-4014: Edit Voxel Size and Edit Dyntopo Detail Size draw the reference's grid preview
**Where:** crates/interface-orchestrator/src/ffi_view/view_sculpt.rs

**Why.** D-4014 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-4014; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-4014 is carried by the view's sculpt strokes. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22106 · The interface side of D-4120: The rendered view denoises its path-traced samples off the main thread, from its start sample
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_accumulation.rs

**Why.** D-4120 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-4120; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-4120 is carried by the view's sample accumulation. The view's sampler is the engine's (`ViewSampler`). The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22107 · The interface side of D-4157: The 3D view's colour management follows its shading, as the reference's draw manager's does
**Where:** crates/interface-orchestrator/src/ffi_view/view/new.rs

**Why.** D-4157 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-4157; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-4157 is carried by the view's construction. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22108 · The interface side of D-4982: A screenshot says what each 3D view in it actually is
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_capture_state.rs, crates/interface-orchestrator/src/ffi_view/view/set_text_cursor.rs

**Why.** D-4982 ([crates/control.md](control.md)) constrains code in both repositories. Its why and its engine rule stay in D-4982; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-4982 is carried by the view's capture state and the view's text cursor placement. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22110 · The interface side of D-6491: The drawn theme alone decides the 3D viewport's shade
**Where:** crates/interface-orchestrator/src/ffi_view/view/set_text_cursor.rs, crates/interface-orchestrator/src/ffi_view/view/new.rs, crates/interface-orchestrator/tests/interface_orchestrator/shade_repaint.rs

**Why.** D-6491 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-6491; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-6491 is carried by the view's text cursor placement, the view's construction and the shade repaint test. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22111 · The interface side of D-7661: The sliced view axis is resolved in the scene fill, and a change to it refills the scene
**Where:** crates/interface-orchestrator/src/ffi_view/view/new.rs

**Why.** D-7661 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-7661; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-7661 is carried by the view's construction. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22183 · The interface side of D-12405: A press is translated into a typed plan in the interface; the host only performs it
**Where:** crates/interface/src/outliner/outliner_press_plans.rs, crates/interface/src/region/property_press.rs, crates/interface/src/outliner/outliner_commands.rs, crates/interface/src/outliner/outliner_menu_commands.rs, crates/interface/src/animation_editors/melyth_animation_editors_commands.rs, crates/hosting/src/ffi_outliner/melyth_outliner_snapshot/outliner_commands.rs

**Why.** D-12405 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-12405; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-12405 is carried by the outliner's press plans and commands, the property rows' presses and the animation editors' commands, which translate a press into a `PressPlan` from the published snapshot, and by hosting's outliner commands, which hand the plan to the engine. The engine performs it (`perform_press_plan`) and the interface reaches it only through the connection.

## D-22184 · The interface side of D-1686: Extrude Region's buttons follow the selection's normal or the scene's axes
**Where:** crates/interface-orchestrator/src/ffi_view/view_tool_gizmos.rs, crates/interface/data/interface/viewport_chrome/tool_header_fields.tsv

**Why.** D-1686 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1686; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1686 is carried by the view's tool gizmos, which only draw the buttons, and the tool header's Axis Type field. The engine's Edit Mode tool gizmos own the buttons' shape, their hit test and the Extrude Region and Move they run. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22185 · The interface side of D-1687: Spin's rings start a spin, and its redo gizmo adjusts the last one
**Where:** crates/interface-orchestrator/src/ffi_view/view_tool_gizmos.rs, crates/interface/data/interface/viewport_chrome/tool_header_fields.tsv

**Why.** D-1687 (`maker`) constrains code in both repositories. Its why and its engine rule stay in D-1687; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, D-1687 is carried by the view's tool gizmos, which only draw the rings and the redo gizmo, and the tool header's Axis, Steps and Use Duplicates fields. The engine's Edit Mode tool gizmos own their shapes, their hit test and the spin they start and adjust. The interface gathers the view's own values (pointer, camera, hover, drag) there and reaches the engine's half of the rule only through the connection.

## D-22139 · The interface side of D-12202: the 3D view holds its viewport behind a box
**Where:** crates/interface-orchestrator/src/ffi_view/view/view_core.rs

**Why.** D-12202 (`maker`) holds every function's debug stack frame under 64 KB. Its why and its ratchet stay in D-12202; this entry holds the part the interface repository carries, so each repository keeps its own entry.

**The rule.** On the interface side, `View` holds its viewport behind a box like the render holders, so building a view and moving it never puts a `Viewport` inline in a frame.

## D-11467 · A view that cannot present does no work

**Where:** crates/interface-orchestrator/src/ffi_view/view/set_text_cursor.rs

`View::render` advanced the accumulation and only then asked the surface for a drawable, so a window
covered by another window — where `get_current_texture` answers `Occluded` and there is nothing to
present — still paid for a full accumulation step on every turn. The drawable is asked for first now,
and a view that cannot present returns without touching the accumulation, keeping its tag for when
the window is shown again.

## D-11490 · Redraws are counted as they are asked for, not as they stand

**Where:** crates/interface-orchestrator/src/ffi_view/view/view_tagged_redraw.rs, apps/melyth/src/host_interaction_timings.rs

The first count of viewport redraws reported how many views were tagged at that moment. A window
covered by another window cannot present, so its view keeps its tag, and the count sat at one
whatever was happening — it could not tell a view that is asked to draw ten times a second from one
that was asked once and has not been able to. `tag_redraw` counts each time it turns a view's tag on,
and the reply carries that count since the last reset, so the measurement reads the same whether the
window is in front, behind or covered.

## D-19405 · The view distance through the camera is the free view's

**Where:** crates/interface-orchestrator/src/ffi_view/through_camera.rs, apps/melyth/src/interface_session/twin_digest.rs

Looking through the camera does not change the region's view distance in the reference: `rv3d->dist` keeps the free view's, which is what `RegionView3D.view_distance` reads and what leaving the camera returns to (keymap case 1600: the matrices agree, the distance reads 18.39 in the reference). Melyth's view keeps the free view in `ThroughCamera::own_view` and moves its working camera onto the scene camera, so the distance it reported was the camera's (11.24). `View::view_distance_metres` gives the free view's distance while the view is through the camera and the working camera's otherwise; the twin digest reads it.

**Proved by** `numpad_0_looks_through_the_camera_and_keeps_the_free_view_s_distance` in `apps/melyth/tests/viewport_keymap_runs.rs` and the twin keymap run; no build or test run in the session that wrote it.

## D-20505 · A press in a Grease Pencil paint mode captures the drag and strokes once at the release

**Where:** crates/interface-orchestrator/src/ffi_view/stroke_capture.rs, crates/interface-orchestrator/src/ffi_view/view_grease_pencil_stroke.rs, crates/interface-orchestrator/src/ffi_view/view_sculpt.rs, crates/interface-orchestrator/src/ffi_view/view/view_core.rs, crates/hosting/src/interface_orchestrator/pointer_picks/stroke_brush.rs, crates/hosting/src/interface_orchestrator/pointer_picks.rs, crates/hosting/src/interface_orchestrator/pointer_picks/sculpt_stroke.rs

The reference's `grease_pencil.brush_stroke`, `sculpt_paint`, `vertex_brush_stroke` and `weight_brush_stroke` are
modal strokes started by a left press in Draw, Sculpt, Vertex Paint and Weight Paint, and `grease_pencil.fill` fills
at a click. Melyth's engine had each as one typed action over a whole stroke (`GreasePencilPaintAction`), but no
pointer row reached them, so the presses did nothing. A press now starts a `StrokeCapture` in the view (view state,
never the engine's) holding the brush kind, the row's mode (Invert for Ctrl and Cmd) and brush toggle (Smooth for
Shift, Erase for Ctrl in Draw), and every pointer position of the drag; the release applies the one action with the
view's own projection, which is the one undo step and registers the operator, as the reference's stroke does when it
ends. Moves and the release reach the capture through the same view routes as a mesh paint stroke. Erase Lasso
(Ctrl Alt right-drag) and the Trim tool capture their lasso path the same way and apply `EraseLasso` or `StrokeTrim`
at the release. The Fill tool's press fills at once. The stroke is applied at the release rather than point by point, which keeps the main thread to
one engine call per stroke; while it is dragged the view draws the captured path as a preview (D-20655).

**Proved by** `a_finished_capture_strokes_with_its_brush_mode_and_toggle_through_every_point`,
`a_lasso_capture_finishes_as_its_path_in_draw_mode`, `a_stroke_row_s_variant_picks_its_mode_and_brush_toggle` and
`weight_and_vertex_paint_presses_drive_the_same_stroke_as_a_sculpt_brush`; no build or test run in the session that
wrote it.

## D-20655 · The Pen and Gradient tools capture their drag, and a captured stroke draws as a preview while it is dragged

**Where:** crates/interface-orchestrator/src/ffi_view/stroke_capture.rs, crates/interface-orchestrator/src/ffi_view/view_grease_pencil_stroke.rs, crates/interface-orchestrator/src/ffi_view/view/new.rs, crates/hosting/src/interface_orchestrator/pointer_picks/stroke_brush.rs, crates/hosting/src/interface_orchestrator/pointer_picks.rs

The "3D View Tool: Edit Grease Pencil, Pen" keymap starts `grease_pencil.pen` at a left press with the row's options
(a plain press extrudes with vector handles, moves segments, selects and moves points; Shift extrudes with automatic
handles; Ctrl and Command insert and delete; a double click cycles handle types, `km_3d_view_tool_edit_grease_pencil_pen`),
and the Gradient tool starts `grease_pencil.texture_gradient`, a gesture whose start and end are the press and the
release. Melyth answered both presses with an invented gesture at the press (an 8-pixel press, move and release with
default options for the pen, a 32-pixel line for the gradient), so the result never followed the pointer (keymap
cases 1801 to 1805 and 1807). Both are now view operators that start a `StrokeCapture` in the view, the same capture
the paint strokes use (D-20505): the pen with the options its row names (`pen_options_of`), applied at the release
as one `GreasePencilEditAction::Pen` whose events are the press, each move and the release; the gradient as one
`TextureGradient` from the first to the last captured point. Moves and the release reach the capture through the
paint-stroke route, since both operators are among `STROKE_BRUSH_OPERATORS`.

While any capture is held the view draws its path in the tool overlay, each point placed at the 3D cursor's depth,
so a stroke, lasso, trim, pen drag or gradient shows as it is dragged, as the reference draws its stroke during the
modal; the stroke itself still lands once, at the release.

**Proved by** `a_pen_drag_presses_moves_and_releases_where_the_pointer_went_and_a_gradient_spans_the_drag` and
`a_pen_row_s_variant_picks_the_reference_s_press_options`; the drag and the preview are proved by the twin
re-record; no build or test run in the session that wrote it.

## D-43 · The window surface is sRGB, FIFO, and keeps one frame in flight
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

`View::new` picks the first sRGB format the layer offers, and the first format of any kind when
none is sRGB, and builds its viewport for that format (D-33). It presents with
`PresentMode::Fifo`. `desired_maximum_frame_latency` is 1, not the default two or three: the
picture follows the pointer a frame or two sooner, which is what makes orbiting feel attached to
the hand. (F-9)

## D-44 · The view syncs GPU resources by revision, and drops its images on a new epoch
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

Every `render` first brings the GPU resources up to date with the project. When the project's
revision is the one last synced, nothing is uploaded, so an unchanged frame costs only the draw.
When the engine's epoch changes, a different project is open and its reference ids may repeat with
different images, so the view drops every uploaded image and syncs from scratch. (F-9)

## D-46 · Only `ffi` carries `unsafe`, and its safety contract lives in the handbook
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs

`ffi` is the only crate that does not inherit the workspace's `unsafe_code = "forbid"`: crossing
into C is what `unsafe` is for (R-3). Each export checks its pointers for null and converts at the
edge, then calls ordinary safe Rust in the session or the view.

R-14 keeps prose out of source, so the `# Safety` sections that `clippy::missing_safety_doc` asks
for are not written on the functions. The contract they would carry is in
handbook/notes/ffi-boundary.md, and `lib.rs` allows that one lint for the crate. It is the only
`allow` in the crate. (F-9)

## D-2828 · A click within the Motion Threshold of the last one cycles through the objects under it
**Where:** crates/interface-orchestrator/src/ffi_view/view.rs, crates/screen/src/input/click_motion.rs, crates/interface/src/app_windows/preferences_pages/input_page.rs

The reference remembers the last click (`WM_cursor_test_motion_and_update`, one position for every
editor) and treats a click within Preferences ▸ Input ▸ Motion Threshold (2 px, Manhattan) of it as
unmoved. An unmoved click in Object Mode, or any click with X-ray on, takes every object under the
pointer from its depth-sorted pick-all list and selects the one after the active object when that is
selected, wrapping, or the nearest otherwise. Melyth keeps the last click in `ClickMotion`, in points,
and builds the list with the ⌥-click Select Menu's pick (D-865), which is the same pick-all with
the same 29, 19 and 11 px squares. A moved click without X-ray keeps Melyth's nearest pick. The
reference's nearest pick also searches those squares, and Melyth's looks only at the pixel under the
pointer; that difference is older than this layer and is tracked in L11's study sheet.

## D-20653 · F and Shift F open a radial control on the active mode's brush size and strength in the 3D View

**Where:** crates/interface-orchestrator/src/ffi_view/view_brush_radial.rs, crates/interface-orchestrator/src/ffi_view/view/view_core.rs, crates/interface-orchestrator/src/ffi_view/view/new.rs, crates/hosting/src/interface_orchestrator/pointer_picks/brush_radial.rs, crates/hosting/src/interface_orchestrator/pointer_picks.rs, apps/melyth/src/interface_session/tool_modals.rs

The reference binds F and Shift F to `wm.radial_control` in Sculpt, Vertex, Weight and Image Paint and the four
Grease Pencil brush modes, on the brush's size and strength, or the unified value where the mode shares it
(`blender_default.py`'s `_template_paint_radial_control`). The control opens at the pointer with the current value
as its ring, follows the pointer (Shift slow, Control snapping), a left press or Return sets the property and
registers the operator (`OPTYPE_REGISTER | OPTYPE_BLOCKING`, `wm_operators.cc`), and a right press or Escape leaves
it as it was. Melyth's viewport bridge had these rows as a `BeginRadialControl` effect, which nothing consumed after
the connected app was deleted, so F did nothing in the 3D View. `wm.radial_control` is now a view operator: the
press reads the target from the row's data path (strength when it names `strength`, otherwise size) and the value
and its property path from the mode (`brush_value_of`: the unified setting when Unified Size or Strength is on,
otherwise the active brush; the Grease Pencil mode's active brush by name), and holds the radial control in the
view, which is view state; the application's tool modal follows it, confirms it as one `DataAction::SetProperty`,
or cancels it, and the view draws its ring in the tool overlay. The maths is the one radial control
(`RadialControl`, D-20202).

Left, each with its reason: the texture angle and weight rows (Ctrl and Command F), which need the angle kind's
value reads; confirming registers the property set rather than `wm.radial_control` itself, which needs an
operation-table entry for the radial control's confirmed value; and the Shift Space asset shelf popover, which
opens from no route at all (neither the key nor the header's brush selector), so it waits on the popover itself.

**Proved by** `f_reads_the_size_shift_f_the_strength_and_outside_a_paint_mode_nothing`
(crates/interface-orchestrator/src/ffi_view/view_brush_radial.rs); the modal path is proved by the twin re-record of the F
and Shift F keymap cases; no build or test run in the session that wrote it.
