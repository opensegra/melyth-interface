# Decisions of melyth-interface

One entry per constraint: why the code cannot be the obvious thing. Entries are filed by the code area they
constrain. The file may move as the code moves; the ID never changes.

- IDs are unique across `maker`, `melyth-interface` and `melyth-site`, and are never reused. Claim them from a
  block in `handbook/decisions/id-blocks.toml` of `maker`, the one block table.
- An entry of another repository is named by its ID alone, never by a path or a link. A decision that changes the
  contract has an entry in each repository, and each names the other's ID.
- A replaced entry is marked `**Superseded by D-n.**` and kept.

| ID | Title | File |
| --- | --- | --- |
| D-25 | Only the user's own account, holding the current token, can reach the endpoint | [crates/control.md](crates/control.md) |
| D-26 | Connections are served on threads; the project stays with the owner | [crates/control.md](crates/control.md) |
| D-27 | The endpoint speaks JSON-RPC 2.0, one message per line | [crates/control.md](crates/control.md) |
| D-42 | run.sh forces the relink and ships the MCP adapter inside the app | [app/swift-host.md](app/swift-host.md) |
| D-43 | The window surface is sRGB, FIFO, and keeps one frame in flight | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-44 | The view syncs GPU resources by revision, and drops its images on a new epoch | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-46 | Only `ffi` carries `unsafe`, and its safety contract lives in the handbook | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-81 | The app mirrors the engine's JSON and owns none of the project | [app/melyth.md](app/melyth.md) |
| D-82 | Engine runs on the main actor, and every change refreshes the whole state | [app/melyth.md](app/melyth.md) |
| D-83 | A new epoch means a different project, and nothing built for the old one survives | [app/melyth.md](app/melyth.md) |
| D-84 | Only the view the engine draws into may detach it | [app/melyth.md](app/melyth.md) |
| D-85 | Control requests are answered on the main thread, between the user's own events | [app/melyth.md](app/melyth.md) |
| D-86 | Selection and drawing aids are app state, not project state | [app/melyth.md](app/melyth.md) |
| D-87 | A drag is one gesture, and the Edit menu names the engine's steps | [app/melyth.md](app/melyth.md) |
| D-88 | Image canvases share one view, which stores image pixels and draws in view points | [app/melyth.md](app/melyth.md) |
| D-89 | A canvas frames the subject, not the whole photo | [app/melyth.md](app/melyth.md) |
| D-90 | Navigation follows the fingers, and zoom keeps the point under the pointer | [app/melyth.md](app/melyth.md) |
| D-91 | Click reach is in screen points, and grid snapping uses the same reach | [app/melyth.md](app/melyth.md) |
| D-92 | The 3D view draws on the display's refresh, and only when something changed | [app/melyth.md](app/melyth.md) |
| D-93 | Menus do not observe the camera | [app/melyth.md](app/melyth.md) |
| D-94 | Areas split with their own dividers, not HSplitView | [app/melyth.md](app/melyth.md) |
| D-95 | Files from Finder arrive through an app delegate | [app/melyth.md](app/melyth.md) |
| D-96 | The window behaves as a document window | [app/melyth.md](app/melyth.md) |
| D-97 | Every stage is a selectable workspace, and one not built yet says so | [app/melyth.md](app/melyth.md) |
| D-98 | Launch arguments set up demos and screenshots | [app/melyth.md](app/melyth.md) |
| D-99 | The compass names directions as the reference views do (superseded by D-194) | [app/melyth.md](app/melyth.md) |
| D-100 | The app icon is drawn by a script | [app/melyth.md](app/melyth.md) |
| D-101 | The Swift package links the engine's static library of the same configuration | [app/melyth.md](app/melyth.md) |
| D-102 | Three Swift targets, and only the engine client imports the C module | [app/melyth.md](app/melyth.md) |
| D-103 | The client is checked by an executable, not by swift test | [app/melyth.md](app/melyth.md) |
| D-104 | The comment gate reads C sources | [app/melyth.md](app/melyth.md) |
| D-122 | The selection is resolved once, and the 3D view shows the same part the inspector edits | [app/melyth.md](app/melyth.md) |
| D-126 | The joint checklist asks top to bottom, one view at a time, and flags heights 1% apart | [crates/interface.md](crates/interface.md) |
| D-127 | The window is a tree of areas, and every editor is its own Swift target | [app/melyth.md](app/melyth.md) |
| D-128 | Areas split, close and swap as edits to the tree; layouts are saved per user, maximize is not | [app/melyth.md](app/melyth.md) |
| D-129 | My Workspaces sit in the sidebar under the seven stages, not in toolbar tabs | [app/melyth.md](app/melyth.md) |
| D-130 | Every command has exactly one home, and a shortcut never needs a second copy | [app/melyth.md](app/melyth.md) |
| D-131 | The 3D view's header is Melyth's, with every unbuilt entry naming when it arrives | [app/melyth.md](app/melyth.md) |
| D-132 | Tools live in the 3D view's tool column, a part's placement in its sidebar | [app/melyth.md](app/melyth.md) |
| D-133 | The Outliner is the scene as a tree, and the only parts list | [app/melyth.md](app/melyth.md) |
| D-134 | Each Reference editor mode carries its own panel in the editor's sidebar | [app/melyth.md](app/melyth.md) |
| D-135 | Properties shows Melyth's tabs for the selected part, in Melyth's order | [app/melyth.md](app/melyth.md) |
| D-136 | A status bar under the areas, and a Timeline laid out ahead of animation | [app/melyth.md](app/melyth.md) |
| D-137 | One design system, held by a gate | [app/melyth.md](app/melyth.md) |
| D-138 | Every command is an operator, and ⌘K searches them | [app/melyth.md](app/melyth.md) |
| D-139 | Every 3D area is its own view, over one GPU device | [app/melyth.md](app/melyth.md) |
| D-140 | An area's corner splits it where you let go, or takes over its neighbour | [app/melyth.md](app/melyth.md) |
| D-154 | Melyth's own tools stay hidden until Melyth's feature set is complete | [app/melyth.md](app/melyth.md) |
| D-156 | An area clips its editor, and the Properties tab column scrolls | [app/melyth.md](app/melyth.md) |
| D-157 | Launch flags follow AppKit's pairing, and an open request that is not a file is ignored | [app/melyth.md](app/melyth.md) |
| D-161 | Closing the window is quitting, and it asks before anything closes | [app/melyth.md](app/melyth.md) |
| D-164 | Melyth's interface is built against a generated inventory of Melyth's | [app/melyth.md](app/melyth.md) |
| D-165 | Editor menus are generated from Melyth's inventory and drawn by one view | [app/melyth.md](app/melyth.md) |
| D-166 | The menu bar is Melyth's top bar, generated | [app/melyth.md](app/melyth.md) |
| D-167 | Each editor's menus are configured and generated on their own | [app/melyth.md](app/melyth.md) |
| D-168 | The Outliner's menus are Melyth's, and a row's menu acts on the selection, which right-click sets first | [app/melyth.md](app/melyth.md) |
| D-169 | The Timeline and status bar are Melyth's, and the inventory reads helpers and templates | [app/melyth.md](app/melyth.md) |
| D-172 | Properties panels are generated from Melyth's inventory, tab by tab | [app/melyth.md](app/melyth.md) |
| D-173 | The 3D view's header and sidebar are laid out with generated panels | [app/melyth.md](app/melyth.md) |
| D-174 | The other editor types are one `OtherEditor` enum with generated menus | [app/melyth.md](app/melyth.md) |
| D-179 | The keymap is a generated text table, parsed once, and scoped by the editor under the pointer | [app/melyth.md](app/melyth.md) |
| D-181 | A changed key is an override of a default binding, applied by rebuilding the tables | [app/melyth.md](app/melyth.md) |
| D-182 | F3 searches menus by path, built from the generated menus when the search opens | [app/melyth.md](app/melyth.md) |
| D-184 | Planned properties are drawn as their real control, disabled, with one issue badge | [app/melyth.md](app/melyth.md) |
| D-185 | Narrow areas collapse to icons instead of wrapping text | [app/melyth.md](app/melyth.md) |
| D-186 | The Timeline header is at least the visible width; its ruler is D-190 | [app/melyth.md](app/melyth.md) |
| D-187 | Property rows use the reference's split and show its factory values | [app/melyth.md](app/melyth.md) |
| D-190 | The Timeline is an endless frame line you pan and zoom, labelled by time | [app/melyth.md](app/melyth.md) |
| D-191 | Areas shrink to their header or their icon rail, not to a fraction of the parent | [app/melyth.md](app/melyth.md) |
| D-192 | The Outliner and Properties live in a native inspector, like the workspace sidebar | [app/melyth.md](app/melyth.md) |
| D-193 | The file keeps its active object, and the 3D view names its view and the active object | [app/melyth.md](app/melyth.md) |
| D-194 | The 3D view's navigation gizmo is the axes ball and four buttons | [app/melyth.md](app/melyth.md) |
| D-195 | The 3D view's tool settings row follows the active tool, as the reference's tool header does | [app/melyth.md](app/melyth.md) |
| D-196 | Outliner rows follow the reference: data icon after the name, restriction toggles on the right | [app/melyth.md](app/melyth.md) |
| D-197 | The Properties editor names its context above the panels, and searches from its header | [app/melyth.md](app/melyth.md) |
| D-198 | The Scene and ViewLayer selectors live in the window toolbar | [app/melyth.md](app/melyth.md) |
| D-199 | The animation editors share one frame canvas with the Timeline | [app/melyth.md](app/melyth.md) |
| D-200 | The Info editor logs operations by the history's step count, and problems as they are set | [app/melyth.md](app/melyth.md) |
| D-201 | Node, Text and Console editors show their empty working area, not a placeholder | [app/melyth.md](app/melyth.md) |
| D-202 | Preferences in an area are Melyth's settings; the media and data editors show their empty layout | [app/melyth.md](app/melyth.md) |
| D-203 | The File Browser lists folders itself and opens projects and images through the engine | [app/melyth.md](app/melyth.md) |
| D-204 | The standard workspaces open with the reference's areas, measured from the live app | [app/melyth.md](app/melyth.md) |
| D-205 | Editor headers are hand-listed from the live reference, with the mode before View | [app/melyth.md](app/melyth.md) |
| D-206 | The tool column lists the reference's Object Mode tools in its groups, with flyouts | [app/melyth.md](app/melyth.md) |
| D-207 | One tool column for every editor, listed from the reference's tool tables | [app/melyth.md](app/melyth.md) |
| D-208 | The window lays out its own three columns, under a title bar the full width | [app/melyth.md](app/melyth.md) |
| D-210 | A final check against the reference: missing panels, tools and menus, and no control pointing at a closed issue | [app/melyth.md](app/melyth.md) |
| D-212 | Melyth's own Transform section keeps the reference's locks, keyframe dots and sub-panels | [app/melyth.md](app/melyth.md) |
| D-214 | Modes are a UI shell first: each workspace opens in the reference's mode with that mode's menus and tools | [app/melyth.md](app/melyth.md) |
| D-216 | Properties follows the workspace and the mode: its first tab, and a Tool tab per mode | [app/melyth.md](app/melyth.md) |
| D-217 | The status bar shows memory, last frame and processor load by default | [app/melyth.md](app/melyth.md) |
| D-218 | A left-drag runs the select tool; a region selects what shows inside it | [app/melyth.md](app/melyth.md) |
| D-219 | Asset shelves list the reference's essentials, read from its asset files, with a symbol per entry | [app/melyth.md](app/melyth.md) |
| D-220 | Each mode's tool settings are read from the reference's tool header code and live defaults | [app/melyth.md](app/melyth.md) |
| D-222 | Editor sidebars: generated where the reference defines them in Python, hand-listed where it draws them in C | [app/melyth.md](app/melyth.md) |
| D-223 | Footers, mode hints, statistics and the brush ring, read from the live reference | [app/melyth.md](app/melyth.md) |
| D-224 | The Image Editor shows its workspace's image source: Render Result in Rendering, Viewer Node in Compositing | [app/melyth.md](app/melyth.md) |
| D-225 | Brush modes swap the header's transform controls for their slots; the Image Editor paints with its own row | [app/melyth.md](app/melyth.md) |
| D-231 | System statistics in the toolbar, with an exact engine figure; the status bar stops ticking | [app/melyth.md](app/melyth.md) |
| D-232 | Memory by category in the statistics popover, measured only while it is open | [app/melyth.md](app/melyth.md) |
| D-233 | Recent files are paths in Melyth's preferences, so launching touches no user folder | [app/melyth.md](app/melyth.md) |
| D-234 | Operators are built once into a table; header menus fill themselves when they open | [app/melyth.md](app/melyth.md) |
| D-235 | Engine state is observed field by field; a move changes only the placements | [app/melyth.md](app/melyth.md) |
| D-236 | The main window is not restorable, so the system takes no snapshot of it | [app/melyth.md](app/melyth.md) |
| D-237 | The endpoint wakes its owner when there is work, and nothing runs while it is idle | [crates/control.md](crates/control.md) |
| D-238 | The 3D view's display link pauses when no frame is pending | [app/melyth.md](app/melyth.md) |
| D-239 | A split drag saves the layout once, when it ends | [app/melyth.md](app/melyth.md) |
| D-240 | Check Views pictures are decoded once, when the report arrives | [app/melyth.md](app/melyth.md) |
| D-241 | A 3D view rebuilt for the same area comes back with its camera; hidden views hold no GPU state | [app/melyth.md](app/melyth.md) |
| D-249 | The camera readouts are observed apart from the camera, so orbiting redraws only the view | [app/melyth.md](app/melyth.md) |
| D-255 | The main menu bar's own menus fill when they open, inside SwiftUI's menus | [app/melyth.md](app/melyth.md) |
| D-265 | Auto Save waits for a change: one timer, started only when the last copy is out of date | [app/melyth.md](app/melyth.md) |
| D-273 | Collection colour tags use the reference's names and theme colours | [app/melyth.md](app/melyth.md) |
| D-360 | A key and a menu item are one operator when they do the same thing; the key shown beside an item is the reference's | [app/melyth.md](app/melyth.md) |
| D-385 | An item's arrival issue is the most specific prefix that names it | [app/melyth.md](app/melyth.md) |
| D-461 | A key on an operator with choices opens them at the pointer | [app/melyth.md](app/melyth.md) |
| D-462 | An expanded enum's menu entries take the arrival issue of their own variant | [app/melyth.md](app/melyth.md) |
| D-471 | A press that moves less than the drag threshold is a click | [app/melyth.md](app/melyth.md) |
| D-475 | An earlier version is a Melyth document of its own type, opened as it is | [app/melyth.md](app/melyth.md) |
| D-476 | A keymap row is titled by the menu item that runs it, in Melyth's words | [app/melyth.md](app/melyth.md) |
| D-480 | A key runs the operator that owns its row, and an enum key opens its choices | [app/melyth.md](app/melyth.md) |
| D-520 | Delete asks first on X because X runs the operator that confirms; the menus never ask | [app/melyth.md](app/melyth.md) |
| D-545 | A key bound to a menu opens that menu at the pointer, unless an operator or the menu bar holds the key | [app/melyth.md](app/melyth.md) |
| D-546 | Outliner search is a view of the tree, kept per workspace, matched the reference's way | [app/melyth.md](app/melyth.md) |
| D-562 | The status bar warns of the active object's negative or non-uniform scale, by the reference's rule | [app/melyth.md](app/melyth.md) |
| D-576 | A Properties panel can arrive with another issue than its tab, by the longest class prefix | [app/melyth.md](app/melyth.md) |
| D-578 | Outliner filters build each container's object tree in one pure function | [app/melyth.md](app/melyth.md) |
| D-581 | A key change saved on a row the identity rule renamed moves to the row's new id, once | [app/melyth.md](app/melyth.md) |
| D-595 | A double click in the 3D view is two clicks, as in the reference | [app/melyth.md](app/melyth.md) |
| D-601 | While a text field is being edited, ⌘A, ⌘C, ⌘V and ⌘X belong to the text | [app/melyth.md](app/melyth.md) |
| D-605 | During G, R and S the status bar lists the Transform Modal Map, polled and merged as the reference does | [app/melyth.md](app/melyth.md) |
| D-606 | A text field commits once, on Return or when it loses focus, and Esc restores it | [app/melyth.md](app/melyth.md) |
| D-610 | A pie is a generated menu opened by a `wm.call_menu_pie` row, laid out in the reference's slot order and driven from one event monitor | [app/melyth.md](app/melyth.md) |
| D-611 | Maximize Area keeps the reference's ⌃Space and adds ⌃⌘M, a key a Mac delivers | [app/melyth.md](app/melyth.md) |
| D-612 | A panel's engine list hides it only when its poll reads the engine | [app/melyth.md](app/melyth.md) |
| D-615 | ⌃ switches snapping the moment it goes down or up, for G, R, S and gizmo drags alike | [app/melyth.md](app/melyth.md) |
| D-620 | The keymap parse is checked for linear growth, not against a wall clock | [app/melyth.md](app/melyth.md) |
| D-621 | The Add menu's mesh primitives are a typed choice list, like empties and lights | [app/melyth.md](app/melyth.md) |
| D-623 | The interface's Edit Mode follows the engine, a workspace switch applies the workspace's mode, and Edit Mode uses the Mesh keymap | [app/melyth.md](app/melyth.md) |
| D-635 | A number field edits at full precision and commits only what was typed | [app/melyth.md](app/melyth.md) |
| D-645 | A menu at the pointer opens on the item last chosen from it, remembered by the menu's title for the session | [app/melyth.md](app/melyth.md) |
| D-650 | An icon-only button keeps its icon, as a symbol, and its name, as the tooltip | [app/melyth.md](app/melyth.md) |
| D-665 | A transform's keys act once per press, and starting a transform is observed | [app/melyth.md](app/melyth.md) |
| D-671 | An editor's keys are registered once per window and scoped by the editor family under the pointer | [app/melyth.md](app/melyth.md) |
| D-680 | The transform's pointer sign is the reference's helpline, chosen by the session and drawn by the app | [app/melyth.md](app/melyth.md) |
| D-696 | A Melyth section replaces a panel's own rows; its sub-panels still come from the inventory | [app/melyth.md](app/melyth.md) |
| D-700 | The app delegate owns the engine, so a quit at any moment asks about unsaved work and keeps the session | [app/melyth.md](app/melyth.md) |
| D-705 | A colour row is one `ColourField`: the system colour panel, the property's colour space, one gesture per drag | [app/melyth.md](app/melyth.md) |
| D-710 | Outliner drags carry a typed, document-bound payload, and text is never read as an id | [app/melyth.md](app/melyth.md) |
| D-715 | The reference's interface is recorded by drawing it, over the states Melyth models | [app/melyth.md](app/melyth.md) |
| D-716 | Panels come in the order the reference inserts them at registration | [app/melyth.md](app/melyth.md) |
| D-721 | An overlay row the reference dims stays editable: dimmed is not disabled | [app/melyth.md](app/melyth.md) |
| D-725 | ⇧Tab and ⇧C are 3D-view operators over what the header already does, and Frame All needs no reference image | [app/melyth.md](app/melyth.md) |
| D-730 | Searches remember what was chosen, and list it first while the query is at most one letter | [app/melyth.md](app/melyth.md) |
| D-747 | A Properties panel shows in the states where the reference's poll passed | [app/melyth.md](app/melyth.md) |
| D-750 | A menu's letters are chosen in the reference's two passes and run through hidden key-equivalent items | [app/melyth.md](app/melyth.md) |
| D-756 | The Outliner registers its own Delete, acting on the selection, so X and ⌦ work over it | [app/melyth.md](app/melyth.md) |
| D-757 | Each area keeps its own regions, in one store saved with the layouts | [app/melyth.md](app/melyth.md) |
| D-760 | A drag that sends several commands begins and ends a gesture, and the end can cancel it | [app/melyth.md](app/melyth.md) |
| D-765 | Set Color Tag's operators take their ids from the generated menu, never compose them | [app/melyth.md](app/melyth.md) |
| D-775 | Space in an open menu searches that menu and its submenus, and the status bar says so | [app/melyth.md](app/melyth.md) |
| D-776 | A gizmo handle grabs on a drag, not a press: a click on it selects what's under it | [app/melyth.md](app/melyth.md) |
| D-780 | One number field: its drag is Melyth's arithmetic in a pure value, its events a small AppKit view | [app/melyth.md](app/melyth.md) |
| D-783 | Window ▸ Show Status Bar hides the bar in the shown workspace only, and the choice is saved with the layouts | [app/melyth.md](app/melyth.md) |
| D-790 | A mouse or action-zone row is marked by the gesture that registers it, never by its operator id | [app/melyth.md](app/melyth.md) |
| D-795 | A Properties panel's rows are the ones its draw recorded, each with the states it shows in | [app/melyth.md](app/melyth.md) |
| D-800 | A right-click menu is the native pointer menu, opened by the innermost catcher under the pointer | [app/melyth.md](app/melyth.md) |
| D-805 | Select Circle selects as it passes, as one undo step, and owns the wheel while it paints | [app/melyth.md](app/melyth.md) |
| D-806 | Two mesh deviations are recorded together, and a context reads the exact recorded state | [app/melyth.md](app/melyth.md) |
| D-807 | Each 3D view keeps its own overlays and type filter, saved per area | [app/melyth.md](app/melyth.md) |
| D-811 | Drag in the transform tools' settings is one choice for all three, and a select tool keeps its own drag | [app/melyth.md](app/melyth.md) |
| D-815 | Save Screenshot is AppKit's capture of Melyth's own interface, each 3D view's frame shown under its overlays, written as PNG by the engine | [app/melyth.md](app/melyth.md) |
| D-817 | A region is resized by dragging its edge, with the reference's clamp, collapse and snap; a hidden one leaves a tab | [app/melyth.md](app/melyth.md) |
| D-824 | A key the reference binds in the active keymap wins over a key Melyth chose for an operator | [app/melyth.md](app/melyth.md) |
| D-827 | The 3D view's toolbar is a region: it lays out by width and scrolls when the area is short | [app/melyth.md](app/melyth.md) |
| D-830 | The axis rows are number fields, each with the reference's step and limits | [app/melyth.md](app/melyth.md) |
| D-833 | The asset shelf resizes by its top edge in whole rows, through the same drag as every region | [app/melyth.md](app/melyth.md) |
| D-835 | ⇧⌥Z is the window's one Show Overlays operator, acting on the 3D view under the pointer | [app/melyth.md](app/melyth.md) |
| D-838 | An excluded collection lists its child collections and no objects; a collection with nothing listed has no arrow | [app/melyth.md](app/melyth.md) |
| D-840 | B and C arm a one-shot box or a lasting circle on the view under the pointer, whatever the tool | [app/melyth.md](app/melyth.md) |
| D-843 | Right-clicking a header opens the reference's Header menu, which repeats the area commands; a header can be hidden per area | [app/melyth.md](app/melyth.md) |
| D-845 | ⌘-click selects by origin: the nearest origin within 100 pt, cycling past the active object | [app/melyth.md](app/melyth.md) |
| D-846 | A panel's `draw_header` rows are its header; an empty text takes its heading or its label | [app/melyth.md](app/melyth.md) |
| D-847 | The header's orientation is one button that opens its panel, and every orientation list is the engine's, in the reference's order | [app/melyth.md](app/melyth.md) |
| D-848 | A preset menu or popover lists the presets its draw recorded, and `draw_header_preset` ends the header | [app/melyth.md](app/melyth.md) |
| D-850 | The remaining number fields move onto `NumberField`, and the call-site clamps go | [app/melyth.md](app/melyth.md) |
| D-855 | F2 opens the active item's name in a field at the pointer, on the one pointer panel confirmations use | [app/melyth.md](app/melyth.md) |
| D-860 | A panel a key opens floats at the pointer, stays open across edits and drags by its top strip | [app/melyth.md](app/melyth.md) |
| D-863 | Right-clicking an area edge opens Area Edge Options, and Esc or a right-click cancels an edge drag | [app/melyth.md](app/melyth.md) |
| D-865 | ⌥-click opens the Select Menu: every object under the pointer, nearest first, from a CPU pick | [app/melyth.md](app/melyth.md) |
| D-867 | ⌃-dragging an area's corner swaps it with the area it's released over, neighbour or not | [app/melyth.md](app/melyth.md) |
| D-868 | A factor slider is a number field that spans its soft range and draws a fill | [app/melyth.md](app/melyth.md) |
| D-870 | ⌘- or ⌃-right-drag lassos, adding, and ⇧ with either subtracts | [app/melyth.md](app/melyth.md) |
| D-871 | The Outliner is one flat list of the open rows, and which rows are open is saved per workspace | [app/melyth.md](app/melyth.md) |
| D-880 | A key press looks up the operators holding that key, from an index built with the table | [app/melyth.md](app/melyth.md) |
| D-885 | A row is its property, and two titles merge only as arms of one `if` | [app/melyth.md](app/melyth.md) |
| D-887 | A file drop is resolved from the area's scopes through the handler table, and confirmed in a menu at the pointer | [app/melyth.md](app/melyth.md) |
| D-888 | A numpad row is the keypad character with the numpad modifier, and a keypad-only operator keeps its typable fallback | [app/melyth.md](app/melyth.md) |
| D-890 | A `wm.call_menu` row is a submenu, and the menus Properties reaches come from the recording | [app/melyth.md](app/melyth.md) |
| D-895 | Every pointer row is a generated table row, from the recorded keymap alone | [app/melyth.md](app/melyth.md) |
| D-896 | A double-tapped key runs the reference's double-click row, and a third tap starts over | [app/melyth.md](app/melyth.md) |
| D-898 | A recorded row keeps every fact that tells its event apart, and a pointer row's key holds them | [app/melyth.md](app/melyth.md) |
| D-910 | Panel headers share one state per region: arrow on the left, ⌘-click collapses the others, a drag sets every header it crosses | [app/melyth.md](app/melyth.md) |
| D-915 | Timing checks measure the thread's CPU time, the fastest of several runs | [app/swift-host.md](app/swift-host.md) |
| D-916 | A pointer row says whether its operator is internal, and each keymap names its space and region | [app/melyth.md](app/melyth.md) |
| D-920 | A over a panel, and Return over its header, open or close it before the keymap runs | [app/melyth.md](app/melyth.md) |
| D-922 | A 3D view panel shows only in the modes the reference draws it, and the recording covers every mode Melyth has | [app/melyth.md](app/melyth.md) |
| D-925 | A sidebar panel is pinned with ⇧-click and then drawn on every tab, in its usual order | [app/melyth.md](app/melyth.md) |
| D-926 | A tool group opens its flyout on a 0.2 s hold or a 3 pt drag, and shows the member used last | [app/melyth.md](app/melyth.md) |
| D-940 | Status hints are looked up in the generated pointer rows, the way the reference refreshes its status bar | [app/melyth.md](app/melyth.md) |
| D-950 | A right-click on an Outliner row selects it first, as the reference does, so its menu acts on what is shown selected | [app/melyth.md](app/melyth.md) |
| D-960 | Every Outliner row renames in place, on a double-click on its name, from its menu or with F2 | [app/melyth.md](app/melyth.md) |
| D-965 | Properties shows the tabs its context reaches, and keeps the user's chosen tab apart from the shown one | [app/melyth.md](app/melyth.md) |
| D-966 | ⇧-click on an Outliner arrow opens or closes the whole branch, and the Scene Collection always stays open | [app/melyth.md](app/melyth.md) |
| D-968 | A 3D view panel's rows come from the recording, apart from the brush panels | [app/melyth.md](app/melyth.md) |
| D-969 | A 3D view menu's rows come from the recording, each shown only where the reference draws it | [app/melyth.md](app/melyth.md) |
| D-970 | An Outliner menu shows only what the reference draws for its display mode | [app/melyth.md](app/melyth.md) |
| D-975 | A menu bar item is greyed by its operator, because the bar enables its items itself | [app/melyth.md](app/melyth.md) |
| D-992 | An editor's keymaps come from its space in the generated scope table, and its own keys beat the window's | [app/melyth.md](app/melyth.md) |
| D-996 | A generated menu says whether it searches on a key press | [app/melyth.md](app/melyth.md) |
| D-997 | A template the reference draws is a disabled row naming the issue that delivers it | [app/melyth.md](app/melyth.md) |
| D-998 | An operator reads its description from a generated table of the operators the interface names | [app/melyth.md](app/melyth.md) |
| D-999 | Melyth's own Properties controls replace only the rows they wire | [app/melyth.md](app/melyth.md) |
| D-1000 | The gesture modal maps are recorded and generated, so a box, circle or lasso drag can read its keys | [app/melyth.md](app/melyth.md) |
| D-1001 | An object Melyth adds takes its operator id from the generated Add menu, by title | [app/melyth.md](app/melyth.md) |
| D-1002 | A catch-all arrival prefix that owns no generated row is removed, and the ratchet follows | [app/melyth.md](app/melyth.md) |
| D-1003 | An enum the context narrows makes its class vary with the active object | [app/melyth.md](app/melyth.md) |
| D-1004 | Menu search lists the rows the menus show for the active object | [app/melyth.md](app/melyth.md) |
| D-1005 | The brand gate reads generated tables' shown columns and the reference's file names | [app/melyth.md](app/melyth.md) |
| D-1006 | The status bar adds Memory and the reference's Verts, Faces and Tris; statistics stay on by default (D-217) | [app/melyth.md](app/melyth.md) |
| D-1007 | A property row in another editor's menu names that editor's issue | [app/melyth.md](app/melyth.md) |
| D-1008 | Window, file and preview operators name the issue that delivers them, not #116 | [app/melyth.md](app/melyth.md) |
| D-1015 | Melyth's local event monitors stand aside while a modal panel or alert runs | [app/melyth.md](app/melyth.md) |
| D-1016 | Preferences opens the Settings scene through SwiftUI's `openSettings` | [app/melyth.md](app/melyth.md) |
| D-1019 | File ▸ Open Recent is a menu the reference builds in C, so the generator names it | [app/melyth.md](app/melyth.md) |
| D-1020 | A view's resize re-reads the camera, cursor ring included, in the frame that redraws it | [app/melyth.md](app/melyth.md) |
| D-1023 | Modifier changes reach a running transform from the registry's key monitor, not the 3D view's first-responder handler | [app/melyth.md](app/melyth.md) |
| D-1024 | A generated choice shows its item's name, recorded by the inventory; the brand gate reads choice values | [app/melyth.md](app/melyth.md) |
| D-1025 | Choosing a workspace hands keyboard focus back; the list never type-selects while you work elsewhere (superseded by D-1041) | [app/melyth.md](app/melyth.md) |
| D-1026 | A mouse-down outside the editing text field ends its editing, from one app-wide monitor | [app/melyth.md](app/melyth.md) |
| D-1028 | A pie opens on the pointer and shifts only by its own items' overflow past the window | [app/melyth.md](app/melyth.md) |
| D-1029 | A keymap row whose menu label depends on a branch takes the operator's own name | [app/melyth.md](app/melyth.md) |
| D-1030 | A row's help covers its name and icon, never the controls beside them | [app/melyth.md](app/melyth.md) |
| D-1031 | An icon-only panel button is a fixed square, and an icon-only menu shows no indicator | [app/melyth.md](app/melyth.md) |
| D-1032 | The transform's stop pointer is set by the view the pointer is over, on every cursor update | [app/melyth.md](app/melyth.md) |
| D-1033 | A greyed field draws its value dimmed, from the environment's enabled state | [app/melyth.md](app/melyth.md) |
| D-1034 | W cycles the select tools through the same group the toolbar flyout shows | [app/melyth.md](app/melyth.md) |
| D-1035 | The colour panel is handed the colour in the display space, never the linear one | [app/melyth.md](app/melyth.md) |
| D-1036 | Hide and Show Hidden Objects share the reference's poll: any active 3D view | [app/melyth.md](app/melyth.md) |
| D-1038 | A ⇧ held when a transform starts is not Precision until it is pressed again | [app/melyth.md](app/melyth.md) |
| D-1040 | Test tooling: `inject_input` plays input into Melyth's window without the system pointer | [app/melyth.md](app/melyth.md) |
| D-1041 | The Workspaces list never takes keyboard focus and has no type-select | [app/melyth.md](app/melyth.md) |
| D-1042 | Every camera move marks the projection changed inside the viewport, not at its callers | [app/melyth.md](app/melyth.md) |
| D-1046 | A script reaches everything a person's input does in an inactive, covered copy | [app/melyth.md](app/melyth.md) |
| D-1051 | A panel body replacement keeps the generated panel's title and closed-at-first state | [app/melyth.md](app/melyth.md) |
| D-1061 | An operator can run directly, without its dialog | [app/melyth.md](app/melyth.md) |
| D-1062 | Info reports are selected in the app's log, not in the project | [app/melyth.md](app/melyth.md) |
| D-1065 | A timed-out request says why | [crates/control.md](crates/control.md) |
| D-1066 | Melyth ▸ System holds the reference's system tools | [app/melyth.md](app/melyth.md) |
| D-1067 | Text is translated from one English catalogue, and other languages come only from Crowdin | [app/melyth.md](app/melyth.md) |
| D-1068 | Reset to Default arrives with the property context menu | [app/melyth.md](app/melyth.md) |
| D-1070 | A key nothing handles ends silently, in every window | [app/melyth.md](app/melyth.md) |
| D-1071 | A check's windows stay off screen, and its retries never touch what it asserted | [app/melyth.md](app/melyth.md) |
| D-1072 | A script's point is the screenshot's point | [app/melyth.md](app/melyth.md) |
| D-1073 | The first click into a background window acts, and a script's click is the window's | [app/melyth.md](app/melyth.md) |
| D-1074 | A unitless value shows its property's precision | [app/melyth.md](app/melyth.md) |
| D-1075 | A screenshot can show the popover or panel over the window | [app/melyth.md](app/melyth.md) |
| D-1076 | A scripted ⌘ key reaches Melyth's keymap before the menu bar | [app/melyth.md](app/melyth.md) |
| D-1077 | Edit Property labels its fields and shows floats at precision 3 | [app/melyth.md](app/melyth.md) |
| D-1079 | A script presses an AppKit button with performClick, and never waits on a control's tracking | [app/melyth.md](app/melyth.md) |
| D-1080 | A number field in a form is labelled, and an arriving row shows its issue | [app/melyth.md](app/melyth.md) |
| D-1081 | Purge is always available, and with nothing unused it says so | [app/melyth.md](app/melyth.md) |
| D-1082 | A pointer panel's view gets the engine it reads | [app/melyth.md](app/melyth.md) |
| D-1083 | A later script's keys reach the panel an earlier one opened | [app/melyth.md](app/melyth.md) |
| D-1089 | A pending auto save keeps time in the background, and a failed one says so | [app/melyth.md](app/melyth.md) |
| D-1090 | File ▸ Revert reopens the saved file after the reference's confirmation | [app/melyth.md](app/melyth.md) |
| D-1096 | The startup file and templates are .melyth files in Application Support; preferences are a saved snapshot | [app/melyth.md](app/melyth.md) |
| D-1097 | The File Browser is the reference's, its state per area in the window layout | [app/melyth.md](app/melyth.md) |
| D-1101 | Save Screenshot (Editor) takes the inspector column's Outliner or Properties when the pointer is over it | [app/melyth.md](app/melyth.md) |
| D-1102 | Melyth runs with malloc's large-block cache off | [app/swift-host.md](app/swift-host.md) |
| D-1103 | A reference's thumbnail is drawn at its displayed size, and its image caches go with it | [app/melyth.md](app/melyth.md) |
| D-1104 | Generated tables are read in place: the keymap shares its strings, descriptions and property definitions stay in the binary's text | [app/melyth.md](app/melyth.md) |
| D-1105 | A control that arrives later is drawn, not an AppKit control kept disabled | [app/melyth.md](app/melyth.md) |
| D-1109 | An area's window frame is kept per workspace and goes when the area does | [app/melyth.md](app/melyth.md) |
| D-1110 | Every number in the interface is a NumberField, and the design gate refuses any other | [app/melyth.md](app/melyth.md) |
| D-1112 | The field under the pointer is one slot that keys address before the keymap | [app/melyth.md](app/melyth.md) |
| D-1113 | Dragging down across a vector's fields edits them together, decided by one value-type model | [app/melyth.md](app/melyth.md) |
| D-1115 | A number field leaving its window mid-drag cancels the drag through the one cancel path | [app/melyth.md](app/melyth.md) |
| D-1116 | Typing into a number field is an AppKit text field that takes focus as it appears | [app/melyth.md](app/melyth.md) |
| D-1117 | An operator's tooltip is composed from its generated description, never typed per view | [app/melyth.md](app/melyth.md) |
| D-1118 | A property's tooltip is composed when it is asked for, in the reference's line order | [app/melyth.md](app/melyth.md) |
| D-1119 | Tool and navigation tooltips come from recorded descriptions, and their buttons highlight under the pointer | [app/melyth.md](app/melyth.md) |
| D-1120 | A field's right-click menu is the reference's list, returned by the field's own event view | [app/melyth.md](app/melyth.md) |
| D-1121 | Checkboxes drag-toggle through one root style, and ⌃-wheel steps choices that register them | [app/melyth.md](app/melyth.md) |
| D-1122 | The eyedropper is one modal in MelythDesign, fed a window sampler and a part picker by the app | [app/melyth.md](app/melyth.md) |
| D-1123 | Object fields are one search field: type to filter, Tab completes, X clears, an Outliner object drops in | [app/melyth.md](app/melyth.md) |
| D-1124 | Every data-block row is one ID template: browse, name, count and shield | [app/melyth.md](app/melyth.md) |
| D-1125 | An app that is not active never shows a pie or a pointer panel | [app/melyth.md](app/melyth.md) |
| D-1126 | Sidebars use the reference's vertical tab strip, and tabs cycle by wheel, ⌃Tab and drag | [app/melyth.md](app/melyth.md) |
| D-1127 | Panel state lives in WorkspaceLayouts per region, and top-level panels reorder by their grip | [app/melyth.md](app/melyth.md) |
| D-1128 | Q opens Quick Favorites, a per-user list per editor and mode, filled from search results | [app/melyth.md](app/melyth.md) |
| D-1129 | A panel the reference marks HIDE_HEADER is drawn without a header | [app/melyth.md](app/melyth.md) |
| D-1130 | Presets are recorded assignments applied by one engine action, enabled where every setting is Melyth's | [app/melyth.md](app/melyth.md) |
| D-1131 | UI lists are one generated list row, filled by the app where Melyth has the collection | [app/melyth.md](app/melyth.md) |
| D-1132 | Regions remember a preferred width per editor; every tool column, the shelf's tab and the window columns use one drag | [app/melyth.md](app/melyth.md) |
| D-1133 | Show Menus, flip and the tab column's menu are per-area flags; header strips scroll by wheel and middle drag | [app/melyth.md](app/melyth.md) |
| D-1134 | Splitting follows the pointer as one modal; edge drags snap; scripted mouse events reach editor monitors | [app/melyth.md](app/melyth.md) |
| D-1135 | Edge lines, Merge Edge and uneven joins are worked out on area rectangles, then rebuilt into a tree | [app/melyth.md](app/melyth.md) |
| D-1136 | A region scales by laying out at its size over the scale and drawing with `scaleEffect`; one registry takes the zoom gestures | [app/melyth.md](app/melyth.md) |
| D-1137 | The reference's workspaces are one editable list; + adds from the templates; operations are operators | [app/melyth.md](app/melyth.md) |
| D-1138 | One app-level owner per region toggle, aimed at the area under the pointer | [app/melyth.md](app/melyth.md) |
| D-1139 | Areas start as the reference's do, from a start table read from its factory startup | [app/melyth.md](app/melyth.md) |
| D-1140 | A header toggle not built yet shows the reference's starting value | [app/melyth.md](app/melyth.md) |
| D-1141 | A corner drag means what the pointer is over: split, join, dock or replace | [app/melyth.md](app/melyth.md) |
| D-1142 | A workspace whose layout holds Properties has no inspector; saved built-ins take their layout from the current version | [app/melyth.md](app/melyth.md) |
| D-1143 | The Image Editor has a tool-settings row in every mode, shown at first where the reference shows it | [app/melyth.md](app/melyth.md) |
| D-1144 | A menu row follows its operator's title when the title follows state; Reset Layout lives in the workspace menu | [app/melyth.md](app/melyth.md) |
| D-1145 | The 3D view's sidebar overlaps the view, as the reference's Region Overlap draws it | [app/melyth.md](app/melyth.md) |
| D-1146 | ⇧F1–⇧F12 set the space under the pointer or cycle its sub-types | [app/melyth.md](app/melyth.md) |
| D-1147 | More windows share the one project; operators act in the window in use | [app/melyth.md](app/melyth.md) |
| D-1148 | A type-to-search menu gives its letters to the search | [app/melyth.md](app/melyth.md) |
| D-1149 | Search… rows are one operator per menu | [app/melyth.md](app/melyth.md) |
| D-1150 | The Toolbar popup keys tools as the reference generates them | [app/melyth.md](app/melyth.md) |
| D-1151 | Tools are operators, and a shortcut can be added to one that has none | [app/melyth.md](app/melyth.md) |
| D-1152 | Save System Info is an engine action, with the host lines from the app | [app/melyth.md](app/melyth.md) |
| D-1153 | Interface preferences are user defaults read where they act, with the reference's defaults | [app/melyth.md](app/melyth.md) |
| D-1154 | Input preferences start as the reference's, so ⌥-drag orbits only with Emulate 3 Button Mouse | [app/melyth.md](app/melyth.md) |
| D-1155 | Each Preferences section is wired or names the layer that brings it; Themes is the macOS appearance | [app/melyth.md](app/melyth.md) |
| D-1156 | Nothing names L02's tracker: Focus Mode and the Adjust drags are built, the rest name their layers | [app/melyth.md](app/melyth.md) |
| D-1157 | Edit Mode statistics come from the spreadsheet's cached mesh tables | [app/melyth.md](app/melyth.md) |
| D-1158 | The status bar's banner reads the Info log; errors pop up at the pointer, not in an alert | [app/melyth.md](app/melyth.md) |
| D-1159 | List editors take the View2D pan and scroll keys through one monitor | [app/melyth.md](app/melyth.md) |
| D-1160 | Each editor's own keys run over it; ⌃Tab and Home are area operators | [app/melyth.md](app/melyth.md) |
| D-1161 | The catch-all prefixes that named L02's tracker are gone; the ratchet drops to 34 | [app/melyth.md](app/melyth.md) |
| D-1162 | Keymap presets and preferences are generated variants of the keymap | [app/melyth.md](app/melyth.md) |
| D-1163 | Keys can wait for a click or a drag; ⌥ alone prompts for a tool | [app/melyth.md](app/melyth.md) |
| D-1164 | Loop-built rows keep their properties, and the top bar comes from the recording | [app/melyth.md](app/melyth.md) |
| D-1165 | A click count is read only from a press | [app/melyth.md](app/melyth.md) |
| D-1166 | Readouts that change every second redraw only themselves | [app/melyth.md](app/melyth.md) |
| D-1167 | Camera moves never reach SwiftUI: the 3D cursor and the axes ball draw in AppKit | [app/melyth.md](app/melyth.md) |
| D-1169 | Redraw Timer submits without waiting, run_operator returns reports, and scripted input draws what a hidden window would | [app/melyth.md](app/melyth.md) |
| D-1170 | Pin Scene is kept on the workspace record, and the unpinned scene on the window | [app/melyth.md](app/melyth.md) |
| D-1171 | Collections in the 3D view's sidebar is native; Local Collections is a hidden set per area that the app keeps and sends | [app/melyth.md](app/melyth.md) |
| D-1180 | Units are scene settings the engine checks; lengths and angles are shown and read in them by the client | [app/melyth.md](app/melyth.md) |
| D-1181 | Properties shows no object when none is active | [app/melyth.md](app/melyth.md) |
| D-1182 | A generated row can name its own issue, and a tab makes a generated row live through one environment hook | [app/melyth.md](app/melyth.md) |
| D-1186 | The Outliner's drag and drop is a pointer drag inside the Outliner; the icon keeps the system drag for other editors | [app/melyth.md](app/melyth.md) |
| D-1187 | An Outliner box is one action applied when the button is released; B arms one | [app/melyth.md](app/melyth.md) |
| D-1188 | Restriction toggles sweep by reusing the checkbox drag, drawn as their icons | [app/melyth.md](app/melyth.md) |
| D-1189 | Sync Selection stays on until L15, because turning it off needs the operator context | [app/melyth.md](app/melyth.md) |
| D-1190 | The Outliner's Scenes mode lists every scene; an inactive one lists what it stores, and a click switches to it first | [app/melyth.md](app/melyth.md) |
| D-1193 | Properties search filters panels by their titles and row labels; the pin holds an object for the object tabs | [app/melyth.md](app/melyth.md) |
| D-1194 | Show Hidden leaves dot-prefixed data-blocks out of ID searches unless it is on or the search starts with a dot | [app/melyth.md](app/melyth.md) |
| D-1195 | A scripted drag names the window it is for | [app/melyth.md](app/melyth.md) |
| D-1196 | A script's presses set the click count Melyth reads | [app/melyth.md](app/melyth.md) |
| D-1197 | A covered 3D view stops its display link until it can be seen | [app/melyth.md](app/melyth.md) |
| D-1198 | A File Browser lists its folder off the main thread | [app/melyth.md](app/melyth.md) |
| D-1199 | A wheel anchor claims only its own bounds, and the sidebar ends where its panels end | [app/melyth.md](app/melyth.md) |
| D-1200 | An orbit that starts upside down turns the other way round | [app/melyth.md](app/melyth.md) |
| D-1206 | The 3D view under the pointer is the active one, unless another is mid-gesture | [app/melyth.md](app/melyth.md) |
| D-1207 | Focus Mode hides a 3D view's navigation and text, and is refused from Maximize | [app/melyth.md](app/melyth.md) |
| D-1209 | Quad View is four engine views in one area, the user's own and three locked side views | [app/melyth.md](app/melyth.md) |
| D-1211 | Check programs keep their settings in fixed suites, cleared when a run starts and ends | [app/swift-host.md](app/swift-host.md) |
| D-1212 | A frame that cannot present waits for a change, and off-screen frames queue sixteen deep | [app/melyth.md](app/melyth.md) |
| D-1215 | The camera's Lens rows follow its type, and Custom is a type the camera can hold | [app/melyth.md](app/melyth.md) |
| D-1219 | A view body reads the engine without applying an action, and the studio light listing is cached | [app/melyth.md](app/melyth.md) |
| D-1221 | A script's pointer reaches a popover, and a screenshot draws one as it is shown | [app/melyth.md](app/melyth.md) |
| D-1222 | A box, lasso or circle drag reads its keys from the generated modal maps, through one route | [app/melyth.md](app/melyth.md) |
| D-1223 | Tweak selects on press and moves on drag, and a transform tool's drag can run the tool | [app/melyth.md](app/melyth.md) |
| D-1224 | The Select menu runs every row Melyth can, and each choice names its own arrival | [app/melyth.md](app/melyth.md) |
| D-1225 | The modes an object can be in come from the engine, and the shown mode obeys them | [app/melyth.md](app/melyth.md) |
| D-1226 | Each 3D view keeps its gizmo switches, and the object gizmos combine as one | [app/melyth.md](app/melyth.md) |
| D-1227 | The camera gizmos sit on the camera's frame, which follows the reference's view frame | [app/melyth.md](app/melyth.md) |
| D-1228 | A gizmo handle's tooltip comes from its operator or its property, never a second copy | [app/melyth.md](app/melyth.md) |
| D-1229 | The sidebar's Properties, Active Tool and Workspace ▸ Mode reuse what already works | [app/melyth.md](app/melyth.md) |
| D-1230 | Switching workspace changes mode only when the two workspaces' Modes differ | [app/melyth.md](app/melyth.md) |
| D-1231 | Dimensions is the Object property, from bounds cached when the mesh is built | [app/melyth.md](app/melyth.md) |
| D-1232 | The Adjust drags show their value, move finely with ⇧, and cover the lens scale and focus distance | [app/melyth.md](app/melyth.md) |
| D-1233 | Relationship Lines, Light Colors and Performance, and the overlays cross the boundary as JSON | [app/melyth.md](app/melyth.md) |
| D-1234 | An orthographic axis view draws the grid in its own plane; Subdivisions divides it without units | [app/melyth.md](app/melyth.md) |
| D-1235 | The grid steps through the scene's length units, and an axis view names the unit | [app/melyth.md](app/melyth.md) |
| D-1236 | Statistics lists what the reference lists, with edges counted when a mesh is built | [app/melyth.md](app/melyth.md) |
| D-1237 | Dolly View from the menu, View Lock Center, quad-view framing, and a view keeps its camera view | [app/melyth.md](app/melyth.md) |
| D-1238 | Render Region, and the camera view's guides drawn as the reference draws them | [app/melyth.md](app/melyth.md) |
| D-1239 | A camera's background images wait for image data-blocks (#142) | [app/melyth.md](app/melyth.md) |
| D-1240 | The Measure tool: rulers kept on the scene, drawn from screen geometry the engine computes | [app/melyth.md](app/melyth.md) |
| D-1241 | The View sidebar, the visibility popover and the overlays no longer wait on #119 | [app/melyth.md](app/melyth.md) |
| D-1242 | ⌥ never grabs a gizmo handle, with or without Emulate 3 Button Mouse | [app/melyth.md](app/melyth.md) |
| D-1243 | Overlay wires are pulled toward the eye by a share of their distance, as the reference's offset | [app/melyth.md](app/melyth.md) |
| D-1244 | Edit Mode's own transforms wait for the editable mesh (#125), not L05 | [app/melyth.md](app/melyth.md) |
| D-1245 | Rotation modes, locks and deltas sit beside the transform, which stays the evaluated rotation | [app/melyth.md](app/melyth.md) |
| D-1246 | To Deltas, Visual Transform and Clear Origin follow the reference's own arithmetic, and Clear honours locks | [app/melyth.md](app/melyth.md) |
| D-1247 | Apply and Set Origin run over the selection, and Apply bakes the deltas | [app/melyth.md](app/melyth.md) |
| D-1248 | Mirror is a transform kind, and the menu's six rows are the same transform with an axis already picked | [app/melyth.md](app/melyth.md) |
| D-1249 | Randomize Transform draws what the reference draws, and Align Objects keeps the reference's arithmetic | [app/melyth.md](app/melyth.md) |
| D-1250 | A last operation decodes per action, and an operator that finishes without a change still opens its panel | [app/melyth.md](app/melyth.md) |
| D-1251 | Look at Surface aims by the surface the pointer is over, from the start each frame | [app/melyth.md](app/melyth.md) |
| D-1252 | To Sphere, Shear, Bend and Push/Pull are modal kinds whose motion is worked out per point | [app/melyth.md](app/melyth.md) |
| D-1253 | An operator can name the editors it serves, and a menu row resolves only in those | [app/melyth.md](app/melyth.md) |
| D-1254 | Typed values during a transform are the reference's numeric input: a value per component, a cursor, and expressions | [app/melyth.md](app/melyth.md) |
| D-1255 | Every snap target and snapping option is the reference's, and the header shows the reference's icons | [app/melyth.md](app/melyth.md) |
| D-1256 | B picks the snap base, A and ⌥A keep snap points, and a turn or scale snaps onto targets | [app/melyth.md](app/melyth.md) |
| D-1257 | Connected Only measures geodesic distance across faces, and Projected from View flattens along the view | [app/melyth.md](app/melyth.md) |
| D-1258 | The 3D cursor keeps a rotation mode the way an object does, and a turn set any other way keeps it | [app/melyth.md](app/melyth.md) |
| D-1259 | Cursor to Grid and Selection to Grid take the view's grid step as an argument | [app/melyth.md](app/melyth.md) |
| D-1260 | Affect Only Origins counter-transforms each moved mesh's data, once per mesh, and pins its pivot | [app/melyth.md](app/melyth.md) |
| D-1261 | Gimbal is the active object's Euler axes, and an axis is mapped between frames by solving, not projecting | [app/melyth.md](app/melyth.md) |
| D-1262 | Custom orientations live in the scene's tool settings, and the scene slot keeps an index beside a plain Custom | [app/melyth.md](app/melyth.md) |
| D-1263 | The tools' orientation slots are the scene's, beside the scene's own | [app/melyth.md](app/melyth.md) |
| D-1264 | The Transform tool is a tool gizmo of three modes, and Scale Cage drives the ordinary Scale about the opposite side | [app/melyth.md](app/melyth.md) |
| D-1265 | The Cursor tool's Geometry and Transform are the reference's, and each tool says what its drag does | [app/melyth.md](app/melyth.md) |
| D-1266 | Look at Surface lists the Transform Axis Target Modal Map's keys | [app/melyth.md](app/melyth.md) |
| D-1267 | Holding ⌥ unclamps Bend, as the reference's alternate-transform flag does | [app/melyth.md](app/melyth.md) |
| D-1268 | The floor's axes are the reference's smoothed lines, mixed premultiplied | [app/melyth.md](app/melyth.md) |
| D-1269 | Passes are timed on the GPU, and the outline gathers its mask four texels at a time | [app/melyth.md](app/melyth.md) |
| D-1270 | ⇧Tab during a transform switches Snap without an undo step | [app/melyth.md](app/melyth.md) |
| D-1271 | Scripted middle-button events carry the middle button's number | [app/melyth.md](app/melyth.md) |
| D-1272 | During a transform ⌥ only lets a scroll through | [app/melyth.md](app/melyth.md) |
| D-1273 | A rebuilt scripted event is placed by solving the window's mapping | [app/melyth.md](app/melyth.md) |
| D-1334 | A mode's keymap is matched before its view's own, as the reference adds the view's last | [app/melyth.md](app/melyth.md) |
| D-1338 | A view key Melyth gives the Mac wins over the reference's ⌘ copy of a Ctrl row | [app/melyth.md](app/melyth.md) |
| D-1339 | An open header menu hands over to the title the pointer moves onto | [app/melyth.md](app/melyth.md) |
| D-1350 | The camera's Numpad 0 keys become ⌘0, ⌃⌘0 and ⌃⌥⌘0 on a Mac | [app/melyth.md](app/melyth.md) |
| D-1352 | The header's statistics, Scene and View Layer are toolbar groups of their own | [app/melyth.md](app/melyth.md) |
| D-1353 | No user-facing text uses a semicolon | [app/melyth.md](app/melyth.md) |
| D-1360 | Melyth's panels and Settings join the full-screen Space of the window they belong to | [app/melyth.md](app/melyth.md) |
| D-1361 | Every Settings tab is one fixed size and scrolls inside it | [app/melyth.md](app/melyth.md) |
| D-1362 | A pie closes, and Melyth's pop-up panels hide, when Melyth stops being the active app | [app/melyth.md](app/melyth.md) |
| D-1476 | Edit Mode's header has the Mesh Edit Mode popover, drawn from the generated panels | [app/melyth.md](app/melyth.md) |
| D-1529 | Object Data's layer lists, specials and dialogs are registered for every window, not with a 3D view | [app/melyth.md](app/melyth.md) |
| D-1560 | Edit Mode's tool column is the reference's, and each mode keeps its own active tool | [app/melyth.md](app/melyth.md) |
| D-1561 | A mesh tool's press or drag runs what its keymap row names, and a drag nothing takes moves | [app/melyth.md](app/melyth.md) |
| D-1562 | A tool's settings are its own and are kept per person, as the Cursor tool's are | [app/melyth.md](app/melyth.md) |
| D-1566 | Smooth and Randomize drags are the reference's value interaction | [app/melyth.md](app/melyth.md) |
| D-1567 | A Spin drag spins by nothing until the spin gizmos exist | [app/melyth.md](app/melyth.md) |
| D-1604 | Ctrl+. toggles Affect Only Origins, and the Options popover heads its column Affect Only | [crates/interface.md](crates/interface.md) |
| D-1621 | The number keys hide other collections by the reference's index, with and without Shift | [app/melyth.md](app/melyth.md) |
| D-1622 | Outliner walk keys open, close and start from the clicked row as the reference's | [app/melyth.md](app/melyth.md) |
| D-1625 | The File Browser's operators read the current listing, and rows are found by file | [app/melyth.md](app/melyth.md) |
| D-1626 | Filter focuses the search field of the editor under the pointer | [app/melyth.md](app/melyth.md) |
| D-1627 | Maximize Area hides the workspace list and the inspector | [app/melyth.md](app/melyth.md) |
| D-1628 | Menus read Local View and Quad View, and the camera's type, as the reference's | [app/melyth.md](app/melyth.md) |
| D-1629 | Vector fields stack, parented objects show Parent Inverse, and the cursor follows View Lock | [app/melyth.md](app/melyth.md) |
| D-1630 | Save Preferences shows when Auto-Save is off, and the template-only row waits for templates | [app/melyth.md](app/melyth.md) |
| D-1640 | A panel a script opens on screen sits one level below normal, behind every app | [app/melyth.md](app/melyth.md) |
| D-1641 | A menu opens only while Melyth is active or a script holds it | [app/melyth.md](app/melyth.md) |
| D-1642 | A background copy keeps its preferences in a domain of its own | [app/melyth.md](app/melyth.md) |
| D-1643 | A key with several keymap rows runs the first row whose operator can run, and a menu-bar command answers its other rows | [app/melyth.md](app/melyth.md) |
| D-1645 | Scripted input sends keypad keys, wheel notches and pinches | [app/melyth.md](app/melyth.md) |
| D-1646 | A key or a header menu acts on the area under the pointer when it runs | [app/melyth.md](app/melyth.md) |
| D-1647 | Developer Extras is a recorded state, read as its own axis | [app/melyth.md](app/melyth.md) |
| D-1648 | A scripted click on a text view posts its release first | [app/melyth.md](app/melyth.md) |
| D-1649 | Each run of the check binaries keeps its preferences apart | [app/melyth.md](app/melyth.md) |
| D-1653 | Drag is the scene's, and every tool the reference gives a fallback has it | [app/melyth.md](app/melyth.md) |
| D-1670 | An Edit Mode tool's click row runs on the release before a click selects | [app/melyth.md](app/melyth.md) |
| D-1671 | The placement tools are a mode's active tool like the mesh tools, and drag from the press point | [app/melyth.md](app/melyth.md) |
| D-1710 | A menu row greyed with no reason is listed, by a walk of the menus the window shows | [app/melyth.md](app/melyth.md) |
| D-1711 | A submenu is drawn in its parent's context, and Toggle Quad View only under the 3D view | [app/melyth.md](app/melyth.md) |
| D-1712 | The Asset Browser's Select and View rows wait for it, and never run the File Browser's operators | [app/melyth.md](app/melyth.md) |
| D-1713 | Look at Surface is available wherever there is a 3D view, as the reference's poll | [app/melyth.md](app/melyth.md) |
| D-1714 | The Spreadsheet's data set list is its toolbar, and T toggles a channel region it does not have | [app/melyth.md](app/melyth.md) |
| D-1715 | Collections answer ID Data ▸ Make Single User, which the reference lists in View Layer and Scenes only | [app/melyth.md](app/melyth.md) |
| D-1716 | Clear Parent is registered with the window's commands, not by the 3D view | [app/melyth.md](app/melyth.md) |
| D-1717 | Over the inspector's Outliner the Area rows are greyed with a reason | [app/melyth.md](app/melyth.md) |
| D-1718 | A planned operator lends its row its arrival, and playback is the window's | [app/melyth.md](app/melyth.md) |
| D-1729 | Corrective Flip Normals turns faces inside out only when it is off | [app/melyth.md](app/melyth.md) |
| D-1755 | Set Attribute opens a popup that runs on the first change and adjusts the step after | [app/melyth.md](app/melyth.md) |
| D-1784 | Measure in Edit Mode is Object Mode's tool, snapping onto every object including the one being edited | [app/melyth.md](app/melyth.md) |
| D-1788 | The Spreadsheet's Selected Only is a per-request mask, never part of the kept table or its cached filter | [app/melyth.md](app/melyth.md) |
| D-1852 | A redo panel shows a world vector in the reference's axes | [app/melyth.md](app/melyth.md) |
| D-1855 | Tooltips appear after half a second, toolbar tools show their name first, and every tool has a description and shortcut | [app/melyth.md](app/melyth.md) |
| D-1856 | About Melyth is Melyth's own window, and the build stamps the version, commit and date it shows | [app/melyth.md](app/melyth.md) |
| D-1857 | A control arrives with an open issue, never a roadmap slice, and Edit Mode has the transform tools and gizmo | [app/melyth.md](app/melyth.md) |
| D-1858 | Navigating asks for a frame, it never draws one from the event | [app/melyth.md](app/melyth.md) |
| D-1860 | Every control in the window shows Melyth's own tooltip, and only menu items keep the system's | [app/melyth.md](app/melyth.md) |
| D-1861 | A region's tab strip scrolls when its tabs are taller than the region, and a gripped panel is lifted and follows the pointer | [app/melyth.md](app/melyth.md) |
| D-1862 | A tool's held key is looked up in an index built once, not by scanning the keymap table | [app/melyth.md](app/melyth.md) |
| D-1863 | A replaced panel can draw its own sub-panels inside it, and Transform does | [app/melyth.md](app/melyth.md) |
| D-1864 | With Individual Origins and the Normal orientation, each island turns, scales and moves along its own axes | [app/melyth.md](app/melyth.md) |
| D-1892 | Editors preview a drag by undoing and reapplying one grouped step | [app/melyth.md](app/melyth.md) |
| D-1893 | Play In freezes an editor by laying a snapshot of it over itself | [app/melyth.md](app/melyth.md) |
| D-1894 | An animation area's filters and header settings live in one per-area store | [app/melyth.md](app/melyth.md) |
| D-1895 | Display preferences stay in the app; keying preferences go to the engine | [app/melyth.md](app/melyth.md) |
| D-1896 | Timecodes use the reference's five styles and its brevity rule | [app/melyth.md](app/melyth.md) |
| D-1897 | Ghost curves belong to the area and are not saved | [app/melyth.md](app/melyth.md) |
| D-1898 | The Data API's keying set and driver operators wait for the Data API view | [app/melyth.md](app/melyth.md) |
| D-1899 | Playback FPS is averaged over the reference's number of samples | [app/melyth.md](app/melyth.md) |
| D-1900 | The animation editors draw their own headers | [app/melyth.md](app/melyth.md) |
| D-1907 | Typing `#` in a number field drives it by the expression | [app/melyth.md](app/melyth.md) |
| D-1912 | Redraw Timer's Animation Step and Animation Play | [app/melyth.md](app/melyth.md) |
| D-1913 | An editor view's identity is its editor, so switching an area's editor rebuilds it | [app/melyth.md](app/melyth.md) |
| D-1914 | A menu row finds the operator that serves its editor, even when another editor owns the id | [app/melyth.md](app/melyth.md) |
| D-1917 | A field takes its key state's tint, and key states are cached per revision | [app/melyth.md](app/melyth.md) |
| D-1921 | A background copy is launched hidden, puts its windows one level below normal, then shows them | [app/melyth.md](app/melyth.md) |
| D-1931 | Every interactive control has a stable id: the scopes it sits in, then its own name | [app/melyth.md](app/melyth.md) |
| D-1934 | The interface is read and driven by id, from Melyth's own controls, with no positions guessed | [app/melyth.md](app/melyth.md) |
| D-2020 | The export panels are the reference's sidebars, and Forward and Up are kept apart by the engine | [app/melyth.md](app/melyth.md) |
| D-2130 | Edit Mode's menus, keymap and tools follow the edited data type | [app/melyth.md](app/melyth.md) |
| D-2131 | The spreadsheet has a Point Cloud domain and the statistics a Points row | [app/melyth.md](app/melyth.md) |
| D-2218 | Editing a lattice shows the Lattice menus, keymap and tools | [app/melyth.md](app/melyth.md) |
| D-2219 | Properties ▸ Data shows the Shape Keys panel for a lattice | [app/melyth.md](app/melyth.md) |
| D-2246 | Convert ▸ Mesh makes one mesh object per family from its basis's surface | [app/melyth.md](app/melyth.md) |
| D-2247 | Editing a metaball shows the Metaball menus, keymap, tools and the Active Element by type | [app/melyth.md](app/melyth.md) |
| D-2327 | Editing a text shows the Text menus, the Font keymap and the Select Text tool, and typing goes to the text | [app/melyth.md](app/melyth.md) |
| D-2328 | Melyth draws the Font and Text Boxes panels, one row per slot and per box | [app/melyth.md](app/melyth.md) |
| D-2329 | The Outliner lists fonts under Fonts, a user per style slot | [app/melyth.md](app/melyth.md) |
| D-2356 | Add ▸ Curve ▸ Empty Hair places the curves without the node-group modifiers | [app/melyth.md](app/melyth.md) |
| D-2384 | Draw shows the legacy curve's settings only | [crates/interface.md](crates/interface.md) |
| D-2415 | A generated Swift case that would start with a digit takes a leading underscore | [app/swift-host.md](app/swift-host.md) |
| D-2474 | Solid shading's volume density waits for the raymarching renderer | [app/melyth.md](app/melyth.md) |
| D-2475 | Properties ▸ Volume draws the file, grid, viewport display and render panels | [app/melyth.md](app/melyth.md) |
| D-2504 | A metaball's Transform panel shows its active element through the element's properties | [crates/interface.md](crates/interface.md) |
| D-2548 | Curves, surfaces and lattices draw the mesh's Shape Keys panel, with the reference's menus | [app/melyth.md](app/melyth.md) |
| D-2608 | The Group Sockets panel is built in | [app/swift-host.md](app/swift-host.md) |
| D-2612 | The node editor's Modifier view follows the active modifier unless pinned | [crates/screen.md](crates/screen.md) |
| D-2614 | A shortcut runs the copy of a shared operator whose editor is under the pointer | [crates/interface.md](crates/interface.md) |
| D-2622 | An Object or Collection socket picks from a menu inside the node row control | [crates/interface.md](crates/interface.md) |
| D-2693 | A node value shown outside the node carries its name beside it | [crates/interface.md](crates/interface.md) |
| D-2694 | A number is written as the reference writes it: plain digits, a point, and inf at the float's limit | [app/melyth.md](app/melyth.md) |
| D-2763 | Node editor headers branch per tree type, as the reference's header does | [app/melyth.md](app/melyth.md) |
| D-2769 | A tool row counts as built only when its exact tool is registered | [app/melyth.md](app/melyth.md) |
| D-2790 | A parameter typed as a plain TaggedOperation gets one of its variants as its example | [app/swift-host.md](app/swift-host.md) |
| D-2800 | Scripted input closes a held menu as a person would, and never types into a field it could not reach | [app/melyth.md](app/melyth.md) |
| D-2812 | A menu that inlines another menu's contents keeps the place it inlines them | [app/melyth.md](app/melyth.md) |
| D-2813 | The Add Modifier menu lists the bundled modifier assets by catalog as the reference does | [app/melyth.md](app/melyth.md) |
| D-2828 | A click within the Motion Threshold of the last one cycles through the objects under it | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-2831 | MMB Action, Alt-MMB Drag Action and Activate Gizmo change the 3D view's own mouse handling | [app/melyth.md](app/melyth.md) |
| D-2915 | A workspace window opens with no text field holding its keys | [app/melyth.md](app/melyth.md) |
| D-2925 | The node sidebar's Properties panel and Set Default Group Node Width are the reference's own rows | [app/melyth.md](app/melyth.md) |
| D-2968 | The action enum's switches get a larger exhaustiveness budget | [app/swift-host.md](app/swift-host.md) |
| D-2995 | Every mode but Object Mode uses its own keymap in place of Object Mode's | [app/melyth.md](app/melyth.md) |
| D-3001 | Mirror Editing is remembered on only for a mesh in Edit Mode | [app/melyth.md](app/melyth.md) |
| D-3002 | The Outliner lists an armature's pose, bones and bone collections | [app/melyth.md](app/melyth.md) |
| D-3041 | Brush and texture panels are recorded per subject, and each row carries the subjects it shows for | [app/melyth.md](app/melyth.md) |
| D-3141 | Opening a file outside an editor uses only the object-drop handlers | [app/melyth.md](app/melyth.md) |
| D-3142 | Saving the project saves or packs modified images by the reference's rules, decided in the engine | [app/melyth.md](app/melyth.md) |
| D-3143 | The panel recording covers the scene's render states, and every render row names the issue that delivers it | [app/melyth.md](app/melyth.md) |
| D-3147 | The scene's render states are a second axis of panel visibility, ANDed with the object's | [app/melyth.md](app/melyth.md) |
| D-3148 | Movies are encoded by the app with Apple's media frameworks from frames the engine stages | [app/melyth.md](app/melyth.md) |
| D-3162 | A panel's state mask holds 256 states, written as one hex literal on both sides | [app/melyth.md](app/melyth.md) |
| D-3230 | A control is scrolled away when its centre is outside a clip view around it, measured in the window | [app/melyth.md](app/melyth.md) |
| D-3231 | The keymap list starts with every keymap folded | [app/melyth.md](app/melyth.md) |
| D-3232 | Setting a text field to a value deletes what it held before typing | [app/melyth.md](app/melyth.md) |
| D-3313 | The Image Editor's mode is per area, and its paint rows are handed in from the app | [app/melyth.md](app/melyth.md) |
| D-3323 | A panel row can be replaced by the property row just before it | [app/melyth.md](app/melyth.md) |
| D-3324 | The Texture tab lists every texture user and shows the chosen one | [app/melyth.md](app/melyth.md) |
| D-3330 | Vertex group locks by bone selection, and the Weights menu's tool rows set the tool | [app/melyth.md](app/melyth.md) |
| D-3364 | Relax and Pinch repeat at a fixed 60 steps a second while the brush is held | [crates/interface.md](crates/interface.md) |
| D-3365 | UV brush size is in points | [crates/interface.md](crates/interface.md) |
| D-3368 | The endpoint writes each reply in one call | [crates/control.md](crates/control.md) |
| D-3369 | The Image and UV Editors' Overlays popover holds the reference's panels, kept per area | [crates/interface.md](crates/interface.md) |
| D-3372 | UV layouts draw as a handful of batched paths | [crates/interface.md](crates/interface.md) |
| D-3381 | A press in the viewport makes it first responder only when it is not already | [app/melyth.md](app/melyth.md) |
| D-3382 | The Properties tab rail changes without an animation | [app/melyth.md](app/melyth.md) |
| D-3383 | A click updates only the views that show what it changed | [app/melyth.md](app/melyth.md) |
| D-3384 | Every interaction is timed from its input event to the end of the work it caused | [app/melyth.md](app/melyth.md) |
| D-3385 | A click updates only what it changed: the Outliner scrolls only to a hidden row, and controls are placed only while a client asks | [app/melyth.md](app/melyth.md) |
| D-3386 | The Properties tabs lay out their panels in a plain stack, and live rows say what they show | [app/melyth.md](app/melyth.md) |
| D-3387 | Whether the pointer is over a 3D view is not observed, and a panel's grip finds its window from the drag | [app/melyth.md](app/melyth.md) |
| D-3388 | A Properties tab shows that it was chosen in the frame it was chosen, and interactions report when their first feedback appeared | [app/melyth.md](app/melyth.md) |
| D-3389 | A press in the 3D view presents its frame at once, and the header shows memory alone | [app/melyth.md](app/melyth.md) |
| D-3609 | The backdrop draws the Viewer image at the reference's pixel size and offsets | [crates/interface.md](crates/interface.md) |
| D-3698 | The system encoder takes bit depth, HDR tags, speed, B-frames and autosplit from the scene | [app/melyth.md](app/melyth.md) |
| D-3699 | Cycles rows bind by their generated definitions, preferring Cycles under the path tracer | [app/melyth.md](app/melyth.md) |
| D-3716 | A dictionary entry too long for one file is split between its array's elements | [app/swift-host.md](app/swift-host.md) |
| D-3801 | The panels are recorded with Melyth's render device, the GPU | [app/melyth.md](app/melyth.md) |
| D-3857 | The Shader Editor's Line Style type edits the active line set's line style | [crates/screen.md](crates/screen.md) |
| D-3876 | The Shadow Terminator rows are object settings read and set by path | [app/melyth.md](app/melyth.md) |
| D-3877 | The Lens panel's panoramic rows are laid out by hand for the path tracer | [app/melyth.md](app/melyth.md) |
| D-3885 | Holdout and Indirect Only columns show on collection rows only | [app/melyth.md](app/melyth.md) |
| D-3887 | The View Layer tab's View Layer row is the top bar's, moved down to the Properties editor | [app/melyth.md](app/melyth.md) |
| D-3888 | The Image Editor header has no second, unused Render Result picker | [app/melyth.md](app/melyth.md) |
| D-3908 | Relations draws the parent relation's rows as the reference's panel chooses them | [app/melyth.md](app/melyth.md) |
| D-3982 | The Working Space panel is drawn by hand with the reference's confirmation | [app/melyth.md](app/melyth.md) |
| D-4077 | A choice that needs a missing driver is disabled with the reason and an Install button | [app/melyth.md](app/melyth.md) |
| D-4078 | Output ▸ Encoding shows the rows the chosen codec reads, as the reference's panel does | [app/melyth.md](app/melyth.md) |
| D-4144 | A running render or bake keeps Melyth out of App Nap until it ends | [app/melyth.md](app/melyth.md) |
| D-4156 | Dropped shape keys move as the reference's tree moves them, one key at a time | [app/melyth.md](app/melyth.md) |
| D-4309 | Every long-lived engine cache reports what it holds and how often it's hit | [app/melyth.md](app/melyth.md) |
| D-4311 | A sculpt session lives on the heap, so an Engine stays small on the stack | [app/melyth.md](app/melyth.md) |
| D-4315 | The Outliner's decisions are made in Rust: an interface reads its rows and sends its gestures | [app/melyth.md](app/melyth.md) |
| D-4334 | Cycles Debug is a recorded preference state, and the Debug panel's rows follow the system | [app/melyth.md](app/melyth.md) |
| D-4339 | Bake from Multires is a recorded scene state for each bake type | [app/melyth.md](app/melyth.md) |
| D-4510 | Every Grease Pencil modifier and effect settings type lives in grease-pencil-effects-core | [crates/interface.md](crates/interface.md) |
| D-4579 | Headless "open, run, render" parses its steps in the app, and the loop belongs to the action registry | [app/swift-host.md](app/swift-host.md) |
| D-4621 | A node's outline is recoloured, never ringed | [app/melyth.md](app/melyth.md) |
| D-4622 | A node's header and body follow the reference's alpha and muted blends | [app/melyth.md](app/melyth.md) |
| D-4626 | A Line Art modifier's disabled rule lives on its settings | [crates/interface.md](crates/interface.md) |
| D-4627 | A zone is filled once and lends its colour to the nodes inside it | [app/melyth.md](app/melyth.md) |
| D-4628 | A node preview sits on an alpha checker | [app/melyth.md](app/melyth.md) |
| D-4629 | The spreadsheet's object and evaluation state belong to the data-set region | [app/melyth.md](app/melyth.md) |
| D-4660 | A channel row's mute checkbox is clear while the channel is muted | [app/melyth.md](app/melyth.md) |
| D-4661 | The group colour strip is drawn outside every right-hand toggle | [app/melyth.md](app/melyth.md) |
| D-4662 | A generated key is drawn at three quarters of a keyframe | [app/melyth.md](app/melyth.md) |
| D-4663 | The Graph Editor's pivot point names reference icons everywhere | [app/melyth.md](app/melyth.md) |
| D-4664 | Normalize, ghost curves and the pivot point stay in the Drivers Editor | [app/melyth.md](app/melyth.md) |
| D-4665 | Cache File mode is listed with the issue it arrives in | [app/melyth.md](app/melyth.md) |
| D-4666 | A channel row carries the type icon of its kind | [app/melyth.md](app/melyth.md) |
| D-4667 | The curve colour band and the visibility toggle open a channel row | [app/melyth.md](app/melyth.md) |
| D-4668 | A collapsed summary row takes the header fill | [app/melyth.md](app/melyth.md) |
| D-4669 | Solo, modifiers-disable and pin wait for their icons and a pinned flag | [app/melyth.md](app/melyth.md) |
| D-4680 | The Properties header centres its search field between the editor menu and the options popover | [app/melyth.md](app/melyth.md) |
| D-4681 | The tab rail is sized in widget units, 1.4 scaled as the reference scales it | [app/melyth.md](app/melyth.md) |
| D-4682 | A Properties tab holding no search match is dimmed at the reference's inactive alpha | [app/melyth.md](app/melyth.md) |
| D-4683 | A list box keeps the number of rows its table names | [app/melyth.md](app/melyth.md) |
| D-4684 | A list row's highlight, the browse search menu and the panel title fonts wait on the crates that draw them | [app/melyth.md](app/melyth.md) |
| D-4712 | The Preferences sidebar follows the reference's order and its groups | [app/melyth.md](app/melyth.md) |
| D-4764 | The shading popover opens with its title and names its colour rows as the reference does | [app/melyth.md](app/melyth.md) |
| D-4765 | Melyth draws the reference's own dark and light themes, read from the reference's defaults | [app/melyth.md](app/melyth.md) |
| D-4766 | The drawn theme is one global shade and the regions hold a handle to it | [app/melyth.md](app/melyth.md) |
| D-4767 | Every editor's background, header and text come from the reference's theme | [app/melyth.md](app/melyth.md) |
| D-4768 | A popup sits over the window the person is in, not the one that happens to be listed first | [app/melyth.md](app/melyth.md) |
| D-4769 | A report fills the strip above the status bar instead of a fixed box over it | [app/melyth.md](app/melyth.md) |
| D-4778 | A colour the theme names by string is resolved once per theme change, not once per row | [app/melyth.md](app/melyth.md) |
| D-4779 | The control mirror is built when something looks at it, not on every draw | [app/melyth.md](app/melyth.md) |
| D-4780 | A workspace keeps its viewports while the person is moving between workspaces | [app/melyth.md](app/melyth.md) |
| D-4781 | An interaction's timings stay in the app until they are asked for | [app/melyth.md](app/melyth.md) |
| D-4782 | Binding the view an area already has keeps the values it has read | [app/melyth.md](app/melyth.md) |
| D-4783 | A tool's icon is checked against the reference pack, not against the system's symbols | [app/melyth.md](app/melyth.md) |
| D-4784 | A step's Info-log line is worked out without sending the log across the boundary | [app/melyth.md](app/melyth.md) |
| D-4785 | The reference's node assets are listed and encoded once | [app/melyth.md](app/melyth.md) |
| D-4786 | The interface's latency is measured by a script in the repository | [app/melyth.md](app/melyth.md) |
| D-4787 | A refresh whose project has not moved builds and encodes none of it | [app/melyth.md](app/melyth.md) |
| D-4788 | A number field being dragged is lifted by a shadow behind it | [app/melyth.md](app/melyth.md) |
| D-4789 | The sidebar's section press reaches the host as well as the page it switches | [app/melyth.md](app/melyth.md) |
| D-4805 | Quit closes the window it is pressed in when that window is one Melyth draws | [app/melyth.md](app/melyth.md) |
| D-4807 | Three workspaces keep their viewports, and the cost of one is measured, not assumed | [app/melyth.md](app/melyth.md) |
| D-4838 | A popup's corner radius comes from the theme, not from a constant beside each region | [app/melyth.md](app/melyth.md) |
| D-4839 | A menu row is laid out by the reference's own shares of the row height | [app/melyth.md](app/melyth.md) |
| D-4840 | A menu table carries the reference's icon id | [app/melyth.md](app/melyth.md) |
| D-4841 | The icons still drawn from Apple's set are counted, and the count may only fall | [app/melyth.md](app/melyth.md) |
| D-4842 | A menu row that opens a menu carries that menu's rows | [app/melyth.md](app/melyth.md) |
| D-4843 | The Outliner opens its submenus instead of folding them into one list | [app/melyth.md](app/melyth.md) |
| D-4847 | A drop-down squares the two corners against the button it opened from | [app/melyth.md](app/melyth.md) |
| D-4865 | A project's interface blob records which keys it speaks for | [app/melyth.md](app/melyth.md) |
| D-4866 | An expanded choice reaches the endpoint as one control carrying its options | [app/melyth.md](app/melyth.md) |
| D-4870 | The scene-wide properties tabs and the Image editor's drawing kit are crates of their own | [app/melyth.md](app/melyth.md) |
| D-4871 | Shared concepts behind the interface crates' module cycles sit in lower modules | [app/melyth.md](app/melyth.md) |
| D-4876 | A popup's spec sits in a module of its own, below the region that draws it | [app/melyth.md](app/melyth.md) |
| D-4881 | The brand gate allows the .blend file format and still refuses the reference's name | [app/melyth.md](app/melyth.md) |
| D-4900 | The overlay draws again when a bound 3D view's camera has moved | [app/melyth.md](app/melyth.md) |
| D-4901 | A scripted input's reply counts the frames the 3D view and the overlay drew | [app/melyth.md](app/melyth.md) |
| D-4940 | Grease Pencil is a data-block kind the library layer knows, so appending a Grease Pencil object brings its drawings | [app/melyth.md](app/melyth.md) |
| D-4941 | Cloth's settings reach the scene field table through its pointers, recorded from the physics probe | [app/melyth.md](app/melyth.md) |
| D-4942 | An override's property paths are checked against the data-block's schema, because its JSON leaves defaults out | [app/melyth.md](app/melyth.md) |
| D-4943 | A hierarchy leaf is an override that uses no other override of its hierarchy, not one that none uses | [app/melyth.md](app/melyth.md) |
| D-4944 | Appending from a .blend splits the path at the Melyth extension in the session, not in the library layer | [app/melyth.md](app/melyth.md) |
| D-4945 | The packed-image fixture was re-recorded, because packing a clean generated image packs nothing | [app/melyth.md](app/melyth.md) |
| D-4960 | The reference re-decoded the compression samples after the rename lengthened the generator string | [app/melyth.md](app/melyth.md) |
| D-4961 | The gltfpack driver's absence is carried into the write as a typed step, not raised before it | [app/melyth.md](app/melyth.md) |
| D-4962 | Setup Tracking Scene keeps the camera's lens when the clip never learned its focal length | [app/melyth.md](app/melyth.md) |
| D-4963 | A modifier's and a brush's texture evaluates its own node tree, with no other texture in reach | [app/melyth.md](app/melyth.md) |
| D-4964 | A texture or texture node group write is a geometry change, because modifiers read it | [app/melyth.md](app/melyth.md) |
| D-4966 | A menu draws the reference's own art, never a system symbol | [app/melyth.md](app/melyth.md) |
| D-4971 | The screen's reply stops carrying a region resize the engine has already applied | [crates/hosting.md](crates/hosting.md) |
| D-4974 | A pie entry carries the reference's icon, and the checkbox is only for an entry without one | [crates/interface.md](crates/interface.md) |
| D-4975 | A character the interface font cannot draw is replaced by the reference's own words | [crates/interface.md](crates/interface.md) |
| D-4978 | A popup is drawn by the screen it was opened from, and has no window or surface of its own | [app/melyth.md](app/melyth.md) |
| D-4982 | A screenshot says what each 3D view in it actually is | [crates/control.md](crates/control.md) |
| D-4984 | One icon name, one table, one drawing path | [crates/interface.md](crates/interface.md) |
| D-4988 | A published object type a mirrored type points at must be declared in Swift | [app/swift-host.md](app/swift-host.md) |
| D-5000 | An operator's unavailable sentence lives in `melyth-names`, below every operator set | [app/melyth.md](app/melyth.md) |
| D-5001 | A flattened enum is mirrored once, under its own Rust name | [app/melyth.md](app/melyth.md) |
| D-5002 | A viewport operator's availability and state are read from the engine when they are asked | [app/melyth.md](app/melyth.md) |
| D-5003 | A preset's values are typed in Rust as the preset file writes them | [app/melyth.md](app/melyth.md) |
| D-5004 | A 3D view's shading, overlays and gizmos are the Rust types, mirrored, not Swift copies | [app/melyth.md](app/melyth.md) |
| D-5005 | The engine snapshot decodes the generated Rust types, and a listing that flattens one holds it whole | [app/melyth.md](app/melyth.md) |
| D-5006 | A pointer move sends only the node editor's pointer and focus, and an area's regions are read once per change | [app/melyth.md](app/melyth.md) |
| D-5007 | A field skipped at a non-zero default keeps that default in its schema | [app/melyth.md](app/melyth.md) |
| D-5008 | Interface regions are laid out, hit-tested and painted by Rust on the GPU | [app/melyth.md](app/melyth.md) |
| D-5009 | Interface text is rasterised in Rust from the font the host hands over | [app/melyth.md](app/melyth.md) |
| D-5010 | A region redraws only when the engine's interface revision or its own state moved | [app/melyth.md](app/melyth.md) |
| D-5011 | The whole window is one Rust screen, and a workspace switch never reaches SwiftUI | [app/melyth.md](app/melyth.md) |
| D-5012 | A viewport click projects each vertex once and keeps only the triangles under the click square | [app/melyth.md](app/melyth.md) |
| D-5013 | Every window and every workspace shows the Rust screen; an unported editor is hosted inside its own area | [app/melyth.md](app/melyth.md) |
| D-5014 | The host adds an icon to the atlas the first time a region draws it | [app/melyth.md](app/melyth.md) |
| D-5015 | The viewport operator structure is remembered per engine state, and states are fetched per set | [app/melyth.md](app/melyth.md) |
| D-5016 | Workspaces are switched from the top bar's tabs only; the sidebar is gone | [app/melyth.md](app/melyth.md) |
| D-5017 | Region text turns clockwise about its baseline origin, in quarter turns | [app/melyth.md](app/melyth.md) |
| D-5018 | Pictures with alpha are drawn over the reference's checkerboard | [app/melyth.md](app/melyth.md) |
| D-5019 | Monospace text uses SF Mono and falls back to the interface face | [app/melyth.md](app/melyth.md) |
| D-5020 | Popups are a stack of Rust regions in one non-activating panel | [app/melyth.md](app/melyth.md) |
| D-5021 | Every app window, sheet and Preferences page is one form region | [app/melyth.md](app/melyth.md) |
| D-5022 | Import and export option rows are keyed by the setting's serde field name | [app/melyth.md](app/melyth.md) |
| D-5023 | Editor menus are popup menu lists whose rows are operator ids | [app/melyth.md](app/melyth.md) |
| D-5024 | Editor glue returns typed outcomes the region adopts | [app/melyth.md](app/melyth.md) |
| D-5025 | Masked pictures are a draw-list item | [app/melyth.md](app/melyth.md) |
| D-5026 | Viewport chrome writes through one setting-path namespace | [app/melyth.md](app/melyth.md) |
| D-5027 | Viewport popovers are regions built from the existing panel tables | [app/melyth.md](app/melyth.md) |
| D-5028 | Large UI tables are data files loaded on first use | [app/melyth.md](app/melyth.md) |
| D-5029 | Viewport transform controls sit in the header | [app/melyth.md](app/melyth.md) |
| D-5030 | The Rust view owns view settings | [app/melyth.md](app/melyth.md) |
| D-5031 | Quad view lives on the Rust view | [app/melyth.md](app/melyth.md) |
| D-5032 | Viewport guides are drawn by the chrome region | [app/melyth.md](app/melyth.md) |
| D-5033 | Local collections are decided in Rust | [app/melyth.md](app/melyth.md) |
| D-5034 | File operations go through io and move to the Trash | [app/melyth.md](app/melyth.md) |
| D-5035 | Regions that animate ask the host for frames | [app/melyth.md](app/melyth.md) |
| D-5036 | A choice can arrive later, and numbers have soft and hard ranges | [app/melyth.md](app/melyth.md) |
| D-5037 | Template widgets are layout nodes with an area drag | [app/melyth.md](app/melyth.md) |
| D-5038 | The Geometry Nodes modifier panel reads one modifier's listing | [app/melyth.md](app/melyth.md) |
| D-5039 | The engine owns the active tool's settings | [app/melyth.md](app/melyth.md) |
| D-5040 | Node titles and rows draw at every zoom; sockets only above a fifth | [app/melyth.md](app/melyth.md) |
| D-5041 | The screen's File Browser starts from the area's model defaults | [app/melyth.md](app/melyth.md) |
| D-5042 | Workspaces are listed in a left Rust sidebar; the top bar has no workspace tabs | [app/melyth.md](app/melyth.md) |
| D-5043 | The host sends the status bar's hints, warning and memory with the window facts | [app/melyth.md](app/melyth.md) |
| D-5044 | Save Screenshot (Editor) reads the Rust screen's area frames | [app/melyth.md](app/melyth.md) |
| D-5045 | Node panels come from the reference's node declarations and are opened per node | [app/melyth.md](app/melyth.md) |
| D-5046 | A node tree shown for the first time keeps the editor's zoom | [app/melyth.md](app/melyth.md) |
| D-5047 | Interface icons are the reference's icon files, rasterised in Rust at the reference's scale | [app/melyth.md](app/melyth.md) |
| D-5048 | The docked asset shelf shows whole rows of tiles | [app/melyth.md](app/melyth.md) |
| D-5049 | A region surface frees its offscreen frame once the window shows again | [app/melyth.md](app/melyth.md) |
| D-5050 | The Shading workspace's 3D view starts showing the studio world and the reference spheres | [app/melyth.md](app/melyth.md) |
| D-5051 | The compositor's docked node asset shelf adds a node group on a click | [app/melyth.md](app/melyth.md) |
| D-5052 | The 3D view's header keeps its left side, spaces like the reference and scrolls when it overflows | [app/melyth.md](app/melyth.md) |
| D-5053 | The Image Editor takes its workspace's defaults the first time it is shown | [app/melyth.md](app/melyth.md) |
| D-5054 | The image draws over the grid, and an empty Render Result or Viewer is a checker | [app/melyth.md](app/melyth.md) |
| D-5055 | Image Editor sidebar tabs follow the reference's order and polls, down the region's edge | [app/melyth.md](app/melyth.md) |
| D-5056 | The Image Editor shares the 3D view's texture-paint brush shelf in Paint mode | [app/melyth.md](app/melyth.md) |
| D-5057 | Toolbars list each mode's tools from the reference, and header number fields edit in place | [app/melyth.md](app/melyth.md) |
| D-5058 | The Compositor docks its own node asset shelf, and tiles drag their node group | [app/melyth.md](app/melyth.md) |
| D-5059 | Property rows show the reference's units, lock icons, key states and search fading | [app/melyth.md](app/melyth.md) |
| D-5060 | The Sample tool averages a square of Sample Size pixels | [app/melyth.md](app/melyth.md) |
| D-5061 | Every editor's editor type button opens one host menu of the reference's editors | [app/melyth.md](app/melyth.md) |
| D-5062 | The main window opens over the whole usable desktop | [app/melyth.md](app/melyth.md) |
| D-5063 | A 3D view appears only after the screen around it has drawn its first frame | [app/melyth.md](app/melyth.md) |
| D-5064 | A workspace's 3D views give back their GPU memory when another workspace is shown | [app/melyth.md](app/melyth.md) |
| D-5065 | The GPU device is created without wgpu's indirect-call validation | [app/melyth.md](app/melyth.md) |
| D-5066 | Interface text reads glyphs lazily from one shared copy of the reference's Inter | [app/melyth.md](app/melyth.md) |
| D-5067 | The action catalogue keeps the schema's definitions once and builds each action's schema on demand | [app/melyth.md](app/melyth.md) |
| D-5068 | Renderers on one GPU device share the baked studio world and the BSDF tables, and free the world when no view shows it | [app/melyth.md](app/melyth.md) |
| D-5069 | Depth buffers used only inside one pass are memoryless | [app/melyth.md](app/melyth.md) |
| D-5070 | A moved view drops its film history and velocity targets once its interactive samples are drawn | [app/melyth.md](app/melyth.md) |
| D-5071 | A 3D view draws a fresh frame whenever it is shown or uncovered | [app/melyth.md](app/melyth.md) |
| D-5072 | Material Preview's pipelines and caches belong to the views that show it | [app/melyth.md](app/melyth.md) |
| D-5073 | The passes of one material share one shader module | [app/melyth.md](app/melyth.md) |
| D-5074 | A renderer nothing holds is released by the GPU buffer collection | [app/melyth.md](app/melyth.md) |
| D-5075 | The decoded studio world map belongs to the views that show it | [app/melyth.md](app/melyth.md) |
| D-5076 | A Rust-drawn window draws again as soon as it is uncovered, and an open popup keeps the pointer | [app/melyth.md](app/melyth.md) |
| D-5077 | The statistics popup is a Rust form whose readings refresh in place, and memory regions are walked every fifth second | [app/melyth.md](app/melyth.md) |
| D-5078 | Every menu inside Melyth's windows is a Rust menu list with submenus, and only the macOS menu bar stays native | [app/melyth.md](app/melyth.md) |
| D-5079 | A properties row the engine cannot read is found by a sweep, and each empty field is fixed where its value lives | [app/melyth.md](app/melyth.md) |
| D-5080 | A property Melyth reads but does not store shows the reference default, disabled with its arrival | [app/melyth.md](app/melyth.md) |
| D-5081 | The startup cube's material holds the startup file's values, not a new material's | [app/melyth.md](app/melyth.md) |
| D-5082 | The interface's logic is Rust, reached through typed interface requests, and pure ones need no engine | [app/melyth.md](app/melyth.md) |
| D-5083 | Interface session state lives in the engine, and each gesture step is one engine call | [app/melyth.md](app/melyth.md) |
| D-5084 | Interface titles and symbols are Rust, and the interface requests reach the part and curve-paint crates | [app/melyth.md](app/melyth.md) |
| D-5085 | A mirrored field is optional only where Rust has `Option` | [app/melyth.md](app/melyth.md) |
| D-5086 | Drawing reads positions in bulk: one interface request per draw, not per point | [app/melyth.md](app/melyth.md) |
| D-5087 | The Swift `Action` mirror keeps Rust's groups | [app/melyth.md](app/melyth.md) |
| D-5088 | A viewport operator's presentation is Rust data, and Swift only carries out its effect | [app/melyth.md](app/melyth.md) |
| D-5089 | The design and brand gates skip the generated interface mirror | [app/melyth.md](app/melyth.md) |
| D-5090 | The string catalogues collect interface text from Rust as well as Swift | [app/melyth.md](app/melyth.md) |
| D-5091 | The keymap in effect is held in Rust, and every keymap lookup carries only its arguments | [app/melyth.md](app/melyth.md) |
| D-5092 | An interface request carries only what it reads, and a list asks once | [app/melyth.md](app/melyth.md) |
| D-5093 | A tab or workspace timing starts at the event the screen was handling, never at the app's current event | [app/melyth.md](app/melyth.md) |
| D-5094 | A region keeps its last hit targets until it lays out again; a state change marks them stale, never drops them | [app/melyth.md](app/melyth.md) |
| D-5095 | The navigation zoom and pan buttons drag the view, and a click on zoom is one step in | [app/melyth.md](app/melyth.md) |
| D-5096 | Every screen reply that changed the engine redraws the shown viewports | [app/melyth.md](app/melyth.md) |
| D-5097 | A tooltip never takes pointer or key events, and the popup panel is redrawn whenever it moves | [app/melyth.md](app/melyth.md) |
| D-5098 | The splash is a borderless child of the document window that closes on any click outside it or on Escape | [app/melyth.md](app/melyth.md) |
| D-5099 | A tooltip wrapper with one child places that child exactly as its parent asked | [app/melyth.md](app/melyth.md) |
| D-5100 | An arrival ID is told in the control's tooltip, never appended to its label | [app/melyth.md](app/melyth.md) |
| D-5101 | Scripted scroll, wheel and pinch steps pass through the app's event monitors like presses do | [app/melyth.md](app/melyth.md) |
| D-5102 | A press whose release never arrived is released at the next plain pointer move | [app/melyth.md](app/melyth.md) |
| D-5103 | While a menu or panel popup is open, scroll, pinch, rotate and swipe never reach the view behind it | [app/melyth.md](app/melyth.md) |
| D-5104 | The popup panel repaints when it is shown again, and its picture is cleared when it hides | [app/melyth.md](app/melyth.md) |
| D-5105 | A dropdown menu is at least as wide as the button that opened it | [app/melyth.md](app/melyth.md) |
| D-5106 | "Close Menu on Leave" is a preference, off by default, with the reference's safety margins | [app/melyth.md](app/melyth.md) |
| D-5107 | An ID pointer field shows the struct's icon and a dimmed type name when empty, and a clear button when set | [app/melyth.md](app/melyth.md) |
| D-5108 | Splash and search rows are pulldown items: flat, left-aligned and highlighted when hovered | [app/melyth.md](app/melyth.md) |
| D-5109 | A screenshot of a child window comes from the window host's own frame | [app/melyth.md](app/melyth.md) |
| D-5110 | Outliner hierarchy lines follow the reference: under the chevron, padded, dashed for object children | [app/melyth.md](app/melyth.md) |
| D-5111 | A region button finds its operator by ID, never by the command search | [app/melyth.md](app/melyth.md) |
| D-5112 | After a button is applied, tooltips stay closed until the pointer moves | [app/melyth.md](app/melyth.md) |
| D-5113 | No floating tooltips: the hovered control's description and shortcut show in the status bar | [app/melyth.md](app/melyth.md) |
| D-5114 | The viewport chrome owns the 3D view's sidebar, and N and View › Sidebar toggle it there | [app/melyth.md](app/melyth.md) |
| D-5115 | An open popup's event monitor swallows what it handles | [app/melyth.md](app/melyth.md) |
| D-5116 | A menu steps one row per wheel notch or per row of trackpad travel, like its arrow keys | [app/melyth.md](app/melyth.md) |
| D-5117 | Launch builds the Preferences snapshot only for a shown Preferences area, and shows the window once it is drawn | [app/melyth.md](app/melyth.md) |
| D-5118 | An enum menu with categories shows each category as a column, and a menu opened by a button hangs from that button | [app/melyth.md](app/melyth.md) |
| D-5119 | The toolbar scrolls when it is taller than the 3D view, as the header already does | [app/melyth.md](app/melyth.md) |
| D-5120 | The gaps between header and toolbar buttons belong to the chrome, not the scene | [app/melyth.md](app/melyth.md) |
| D-5121 | Every drawn control is listed and pressed like the pointer would press it | [app/melyth.md](app/melyth.md) |
| D-5122 | The Adjust Last Operation panel shows only in the area where the operation ran | [app/melyth.md](app/melyth.md) |
| D-5123 | The tool settings strip scrolls sideways when it is wider than the 3D view | [app/melyth.md](app/melyth.md) |
| D-5124 | Keymap sections open from a left-aligned row, as the reference's disclosure rows | [app/melyth.md](app/melyth.md) |
| D-5125 | An open dialog takes every key and blocks the rest of the window | [app/melyth.md](app/melyth.md) |
| D-5126 | The compositor shelf shows the node group icon for assets without a preview | [app/melyth.md](app/melyth.md) |
| D-5127 | Asset shelf catalog tabs scroll sideways, and a refreshed shelf keeps its scroll and search | [app/melyth.md](app/melyth.md) |
| D-5128 | A docked shelf receives the pointer and the wheel of the area it is docked in | [app/melyth.md](app/melyth.md) |
| D-5129 | A header number shows its unit as the property editors do | [app/melyth.md](app/melyth.md) |
| D-5130 | Press, set, type, scroll and inject_input reply with the path each interaction took | [app/melyth.md](app/melyth.md) |
| D-5131 | A unified brush setting's panel row reads the unified paint settings | [app/melyth.md](app/melyth.md) |
| D-5132 | The inspector's Outliner and Properties change editor from their Editor Type menu, as any area does | [app/melyth.md](app/melyth.md) |
| D-5133 | Every editor header starts with its Editor Type button, the Outliner, Dope Sheet, Image and Reference editors included | [app/melyth.md](app/melyth.md) |
| D-5134 | A Rust text field being edited takes every key until editing ends, and Rename Workspace is a Rust form | [app/melyth.md](app/melyth.md) |
| D-5135 | A workspace switch releases the outgoing workspace's 3D views before the new ones are made | [app/melyth.md](app/melyth.md) |
| D-5136 | Files are chosen in the Rust File Browser, opened in its own window with an execute bar and the operator's options | [app/melyth.md](app/melyth.md) |
| D-5137 | Confirmations are Rust forms and the drop-import options a Rust dialog, with no AppKit alert left | [app/melyth.md](app/melyth.md) |
| D-5138 | A control reports what it shows, and the app says in one call whether a press did anything | [app/melyth.md](app/melyth.md) |
| D-5139 | The app reports its own layout faults | [app/melyth.md](app/melyth.md) |
| D-5140 | A window keeps its own level, and only an inactive app is lowered behind the others | [app/melyth.md](app/melyth.md) |
| D-5141 | The popup panel moves to the space the person is looking at | [app/melyth.md](app/melyth.md) |
| D-5142 | A window lowered for a scripted step is put back even if it is still open | [app/melyth.md](app/melyth.md) |
| D-5143 | A surface says whether its frame reached the screen | [app/melyth.md](app/melyth.md) |
| D-5144 | The app says what its windows are doing | [app/melyth.md](app/melyth.md) |
| D-5145 | A popup that could not be shown keeps trying until it is | [app/melyth.md](app/melyth.md) |
| D-5146 | Menus are drawn in the window, not in a window of their own | [app/melyth.md](app/melyth.md) |
| D-5147 | One header layout, its controls passed as data, and it scrolls | [app/melyth.md](app/melyth.md) |
| D-5148 | A header scrolls where its controls did not fit | [app/melyth.md](app/melyth.md) |
| D-5149 | Both rows of a two-row header scroll | [app/melyth.md](app/melyth.md) |
| D-5150 | A panel header carries a grip, and dragging it moves the panel | [app/melyth.md](app/melyth.md) |
| D-5151 | Every panel column carries the grip, and the order is kept per workspace | [app/melyth.md](app/melyth.md) |
| D-5152 | An injected drag reaches the region that took the press | [app/melyth.md](app/melyth.md) |
| D-5153 | An area's rectangles cross the boundary as a list, not a map keyed by its id | [app/melyth.md](app/melyth.md) |
| D-5154 | A timing guard measures its quickest run, not its median | [app/melyth.md](app/melyth.md) |
| D-5155 | The command tools are looked up by the name their schema carries | [app/melyth.md](app/melyth.md) |
| D-5156 | A press outside a popup closes it and goes no further, unless it opens another menu | [app/melyth.md](app/melyth.md) |
| D-5157 | A popup's shadow falls off over the frame's shadow room | [app/melyth.md](app/melyth.md) |
| D-5158 | A provider's change is noted at once and drained before the table is read | [app/melyth.md](app/melyth.md) |
| D-5159 | The checks' off-screen windows keep the origin the check placed them at | [app/melyth.md](app/melyth.md) |
| D-5160 | The shading previews are icon views that open their choices | [app/melyth.md](app/melyth.md) |
| D-5161 | Only a picture of an image shows its transparency as a checker | [app/melyth.md](app/melyth.md) |
| D-5162 | The panel grip is the reference's own grip icon, fading on a narrow header | [app/melyth.md](app/melyth.md) |
| D-5163 | The Collection tab carries the reference's group icon | [app/melyth.md](app/melyth.md) |
| D-5164 | A vector property carries its unit, so every element shows it | [app/melyth.md](app/melyth.md) |
| D-5165 | A menu row carries the reference's icon id, not a system symbol | [app/melyth.md](app/melyth.md) |
| D-5166 | A menu reserves its icon column whether or not a row has an icon | [app/melyth.md](app/melyth.md) |
| D-5167 | An active object's name is coloured only while it is selected | [app/melyth.md](app/melyth.md) |
| D-5168 | The active indicator is drawn behind any active row's type icon | [app/melyth.md](app/melyth.md) |
| D-5169 | A type icon is tinted by the icon, never by the row's kind | [app/melyth.md](app/melyth.md) |
| D-5170 | The Timeline's Marker menu follows the Show Markers setting | [app/melyth.md](app/melyth.md) |
| D-5171 | The current-frame field becomes the subframe field when the scene shows subframes | [app/melyth.md](app/melyth.md) |
| D-5172 | Node metrics come from the widget unit, never from fixed points | [app/melyth.md](app/melyth.md) |
| D-5173 | A collapsed node is one all-round box in the header colour | [app/melyth.md](app/melyth.md) |
| D-5174 | The node canvas is near-black with the reference's fading dot grid | [app/melyth.md](app/melyth.md) |
| D-5175 | Links are two and a half points wide and dashed by length | [app/melyth.md](app/melyth.md) |
| D-5176 | A plain wire takes the reference's inner wire colour | [app/melyth.md](app/melyth.md) |
| D-5177 | Spreadsheet table metrics come from the widget unit | [app/melyth.md](app/melyth.md) |
| D-5178 | The spreadsheet table's greys are shades of its region background | [app/melyth.md](app/melyth.md) |
| D-5179 | The data-set region stays a hundred and fifty points wide | [app/melyth.md](app/melyth.md) |
| D-5180 | The spreadsheet snapshot carries no domain title | [app/melyth.md](app/melyth.md) |
| D-5181 | A group node draws the reference's two copies beneath its body, without the drop shadow | [app/melyth.md](app/melyth.md) |
| D-5182 | The canvas checker shows through every image, screen-anchored, in eight-point squares | [app/melyth.md](app/melyth.md) |
| D-5183 | A viewer image is a render, so the pin and the file items follow it | [app/melyth.md](app/melyth.md) |
| D-5184 | Render Region and Render Slot Cycle are listed for a render, not greyed for everything else | [app/melyth.md](app/melyth.md) |
| D-5185 | Replace and Reload leave the Image menu for a render | [app/melyth.md](app/melyth.md) |
| D-5186 | The Image menu draws exactly one of Pack and Unpack | [app/melyth.md](app/melyth.md) |
| D-5187 | The Gizmos popover has one heading, and Active Node only for a compositing image | [app/melyth.md](app/melyth.md) |
| D-5188 | The 2D paint strip and brush shelf follow the space's mode, not the object's | [app/melyth.md](app/melyth.md) |
| D-5189 | The Scopes tab's poll is the object's mode, in both editors | [app/melyth.md](app/melyth.md) |
| D-5190 | The render slot button steps with the wheel and its menu marks the filled slots | [app/melyth.md](app/melyth.md) |
| D-5191 | A menu switches to a neighbouring menu on hover, and every press outside closes it | [app/melyth.md](app/melyth.md) |
| D-5192 | The open menu is named by its anchor rectangle, and its neighbour's parts by what is drawn there | [app/melyth.md](app/melyth.md) |
| D-5193 | Only a menu control's own popup is switched away on hover | [app/melyth.md](app/melyth.md) |
| D-5194 | A menu list can be asked for taller rows, and the tool flyout asks for twice | [app/melyth.md](app/melyth.md) |
| D-5195 | Two appearances: the reference's own, which is the default, and the one the machine runs | [app/melyth.md](app/melyth.md) |
| D-5196 | Every tool draws the reference's own icon, and a test holds it there | [app/melyth.md](app/melyth.md) |
| D-5197 | A popup is hosted over the window that opened it | [app/melyth.md](app/melyth.md) |
| D-5198 | A dialog that asks the person to decide opens in the middle of its window | [app/melyth.md](app/melyth.md) |
| D-5199 | A tool group's menu draws at the reference's doubled scale | [app/melyth.md](app/melyth.md) |
| D-5200 | The Editor Type menu is one Rust list, in the reference's `ui_type` order, under its four headings | [app/melyth.md](app/melyth.md) |
| D-5201 | An editor-type row shows the shortcut of its space's cycling operation | [app/melyth.md](app/melyth.md) |
| D-5202 | An enum choice's icon is recorded, because nothing else in the reference gives a menu row an icon | [app/melyth.md](app/melyth.md) |
| D-5203 | An enum row draws the icon the reference's enum item carries | [app/melyth.md](app/melyth.md) |
| D-5204 | A studio-light preview opens a grid of spheres, eight to a row in sixty-point cells | [app/melyth.md](app/melyth.md) |
| D-5205 | Every icon-view option carries its own preview, listed beside the options | [app/melyth.md](app/melyth.md) |
| D-5206 | The studio-light previews a popover draws are uploaded where the popup is drawn | [app/melyth.md](app/melyth.md) |
| D-5207 | An expanded choice can be laid out in columns | [app/melyth.md](app/melyth.md) |
| D-5208 | A theme change repaints every screen, popup and window at once | [app/melyth.md](app/melyth.md) |
| D-5209 | The 3D view's overlay text is outlined, not dropped, and takes the reference's own colour | [app/melyth.md](app/melyth.md) |
| D-5210 | A menu row keeps the icon the region gave it | [app/melyth.md](app/melyth.md) |
| D-5211 | The save-changes buttons are split as the reference splits them | [app/melyth.md](app/melyth.md) |
| D-5212 | The Preferences window builds the keymap listing only on the Keymap page | [app/melyth.md](app/melyth.md) |
| D-5213 | The Transform Orientations popover keeps the New button on the list's row | [app/melyth.md](app/melyth.md) |
| D-5214 | An editor's theme carries every colour the reference names for it, not only the seven | [app/melyth.md](app/melyth.md) |
| D-5215 | A control is joined to its guide entry, and the guide draws the control's icon | [app/melyth.md](app/melyth.md) |
| D-5216 | A theme change makes every area forget what it painted, in every workspace | [app/melyth.md](app/melyth.md) |
| D-5217 | The watch on the machine's appearance draws the theme, it never applies one | [app/melyth.md](app/melyth.md) |
| D-5218 | A menu belongs to the window it was opened from | [app/melyth.md](app/melyth.md) |
| D-5219 | An icon toggle resolves its icon from its flag instead of flipping the name again | [app/melyth.md](app/melyth.md) |
| D-5250 | A one-of-many row is marked with a radio, a switch with a checkbox | [app/melyth.md](app/melyth.md) |
| D-5251 | An area's own rows are answered by that area, not by the pointer | [app/melyth.md](app/melyth.md) |
| D-5450 | Every capability built two ways declares its backends as data, in `melyth-control` | [crates/control.md](crates/control.md) |
| D-5451 | The declared default is the one each capability actually uses, and the one exception names itself | [crates/control.md](crates/control.md) |
| D-5470 | The image, animation and text headers name their controls, and one layout places them | [crates/interface.md](crates/interface.md) |
| D-5471 | The header vocabulary carries faces, joined rows, segmented choices and the shown state | [crates/interface.md](crates/interface.md) |
| D-5472 | The node editor's and the viewport's headers name their controls, and lose their painters | [crates/interface.md](crates/interface.md) |
| D-5473 | A header control may state an exact width, fade its mark, and carry an arrow on any face | [crates/interface.md](crates/interface.md) |
| D-5474 | The image empty's cage is its own gizmo part, drawn and dragged beside the light and camera gizmos | [crates/interface.md](crates/interface.md) |
| D-5478 | The icon vocabulary holds the reference's own icon ids, not every word that looks like one | [crates/interface.md](crates/interface.md) |
| D-5483 | Which panels and rows the Properties editor shows is answered once, in Rust, from the panel tables | [crates/interface.md](crates/interface.md) |
| D-5484 | A menu's separators follow the reference's own rule, and Melyth drops the trailing one as well | [crates/interface.md](crates/interface.md) |
| D-5485 | A menu row is enabled when its operation is registered, and otherwise names the slice it arrives in | [crates/interface.md](crates/interface.md) |
| D-5486 | The two rows a menu hides for reasons outside its own state are a Rust table, cited to the reference | [crates/interface.md](crates/interface.md) |
| D-5487 | One condition evaluator, below the regions that read it, so a panel cannot show in one interface and not another | [crates/interface.md](crates/interface.md) |
| D-5488 | A menu row's whole answer is one reply: its operation, title, category, whether it runs, why not, its confirmation and its arrival | [crates/interface.md](crates/interface.md) |
| D-5489 | A menu row carries its marked state and its icon, so a checked or one-of-many row has an answer at all | [crates/interface.md](crates/interface.md) |
| D-5490 | The mesh mark operators move into the viewport's own table, with every action wire taken from the registry rather than read off the shell | [crates/interface.md](crates/interface.md) |
| D-5491 | A viewport entry says whether it is chosen as well as whether it is on, because the two are drawn differently | [crates/interface.md](crates/interface.md) |
| D-5492 | The mark set reaches an interface through the mesh edit set, and a new unavailable reason waits for its first caller | [crates/interface.md](crates/interface.md) |
| D-5500 | A header's item list and its measured widths are built once and kept between draws | [crates/interface.md](crates/interface.md) |
| D-5501 | The Spreadsheet's header names its two toggles | [crates/interface.md](crates/interface.md) |
| D-5502 | The File Browser's area header names its menus; its File Path row still places itself | [crates/interface.md](crates/interface.md) |
| D-5503 | The Outliner's header names its controls, and its pointer code reads the laid-out header instead of its own rects | [crates/interface.md](crates/interface.md) |
| D-5504 | The Timeline's header names its controls, and keeps the list it hands the one layout | [crates/interface.md](crates/interface.md) |
| D-5505 | The media editors' header names its controls, and the snapshot's header vocabulary maps onto the one strip | [crates/interface.md](crates/interface.md) |
| D-5506 | A row filter with no visible column shows that column and nothing else, and the Filters panel greys with Use Filter | [crates/interface.md](crates/interface.md) |
| D-5507 | Selected Only waits for a selection that can narrow the table, and the index column fits the rows the filter hid | [crates/interface.md](crates/interface.md) |
| D-5508 | The viewport's next-step strip draws rows the snapshot hands it, and keeps them between draws | [crates/interface.md](crates/interface.md) |
| D-5509 | Which rows the tool settings bar shows is decided in Rust, from the mode and the chosen tool | [crates/interface.md](crates/interface.md) |
| D-5520 | An animation channel row carries only the settings its editor gives that kind of channel | [crates/interface.md](crates/interface.md) |
| D-5521 | The eye on a channel row belongs to the value editors, and to groups as well as curves | [crates/interface.md](crates/interface.md) |
| D-5522 | An NLA track's solo is a channel toggle, and the track's lock and mute leave while another track solos or it is tweaked | [crates/interface.md](crates/interface.md) |
| D-5523 | The node editor's overlay defaults are those of a freshly created reference space | [crates/interface.md](crates/interface.md) |
| D-5524 | Compositor nodes answer the Timings overlay as geometry nodes do | [crates/interface.md](crates/interface.md) |
| D-5525 | A node editor with no tree lists no Annotations panel | [crates/interface.md](crates/interface.md) |
| D-5526 | UV editing stops at a render result, and every row and overlay it gates leaves with it | [crates/interface.md](crates/interface.md) |
| D-5527 | The image editor's Samples and Annotations panels arrive closed | [crates/interface.md](crates/interface.md) |
| D-5528 | A sequencer strip's label takes the reference's three colours, and the Auto Keying popover follows its toggle | [crates/interface.md](crates/interface.md) |
| D-5529 | The Info editor's zebra stripes count from the newest report | [crates/interface.md](crates/interface.md) |
| D-5530 | A collapsed channel hides its children from the list only, and the collapse is kept where the reference keeps it | [crates/interface.md](crates/interface.md) |
| D-5531 | A channel toggle is unified across a channel's curves only for the settings its curves carry | [crates/interface.md](crates/interface.md) |
| D-5532 | Word Wrap decides which rows the text editor has, and the row table is rebuilt only when one of its inputs changes | [crates/interface.md](crates/interface.md) |
| D-5533 | Run Script and Syntax Highlight follow the text's own extension, and a shader text takes Update Shader | [crates/interface.md](crates/interface.md) |
| D-5534 | The console's prompt is one more scrollback line, so it wraps and carries the caret by row | [crates/interface.md](crates/interface.md) |
| D-5535 | The sequencer's channels are a list in the snapshot, and a strip's mute and lock include its channel's | [crates/interface.md](crates/interface.md) |
| D-5536 | A strip drag runs a move only when some strip would move | [crates/interface.md](crates/interface.md) |
| D-5537 | A strip's outline has four cases, and an idle strip takes the background shaded down | [crates/interface.md](crates/interface.md) |
| D-5538 | The media editors' sidebar tabs are polled, not a fixed table | [crates/interface.md](crates/interface.md) |
| D-5539 | The editor snapshots read the clip editor's own mode | [crates/interface.md](crates/interface.md) |
| D-5540 | The status bar's warning sentence and its hint input text are decided in Rust | [app/melyth.md](app/melyth.md) |
| D-5541 | The engine client keeps no second copy of the image editor's sampled-pixel readout | [app/melyth.md](app/melyth.md) |
| D-5543 | The status bar's order of precedence is Rust's, and the shell fills only what won | [app/melyth.md](app/melyth.md) |
| D-5544 | Maximizing and focusing an area is one state machine, in Rust | [app/melyth.md](app/melyth.md) |
| D-5545 | The main menu bar's menus, rows, keys and sections are a Rust table | [app/melyth.md](app/melyth.md) |
| D-5546 | Export Project offers the formats Rust lists and reads the chosen one from the path | [app/melyth.md](app/melyth.md) |
| D-5547 | Which handler takes a dropped file, and the sentence refusing one, are decided in Rust | [app/melyth.md](app/melyth.md) |
| D-5684 | One function decides whether a backend can run here and what the person is shown about it | [crates/control.md](crates/control.md) |
| D-5685 | The listing names each capability's default, and only a caller that knows the person's choice reports it | [crates/control.md](crates/control.md) |
| D-5690 | Settings ▸ System ▸ Media Backend offers both backends and marks the one that cannot run with its reason | [crates/interface.md](crates/interface.md) |
| D-5719 | A ratchet counts the decisions the Swift shell makes, so "the shell only draws and wires" is checked | [app/swift-host.md](app/swift-host.md) |
| D-5770 | Settings ▸ Drivers is one panel per driver, drawn from the driver report and answered by operator id | [crates/interface.md](crates/interface.md) |
| D-5771 | Install asks inside the page, and only the answer downloads | [crates/interface.md](crates/interface.md) |
| D-5790 | The latency harness names the build and the machine load its figures came from | [app/melyth.md](app/melyth.md) |
| D-5791 | A viewport chrome snapshot is built again only when something it reads has moved | [app/melyth.md](app/melyth.md) |
| D-5793 | The tool header's kinds are decided in Rust from the tool identity the host sends | [app/melyth.md](app/melyth.md) |
| D-5794 | The viewport's next steps are read once per project revision, in the snapshot that draws them | [app/melyth.md](app/melyth.md) |
| D-5796 | The app bundle records which configuration built it, and the latency harness reads that rather than guessing | [tools.md](tools.md) |
| D-5850 | Generated Swift is formatted once per content, not once per gate run | [app/swift-host.md](app/swift-host.md) |
| D-5880 | The viewport's header keeps its items, its measured widths and its presses between draws | [crates/interface.md](crates/interface.md) |
| D-5881 | The Properties header is built once per shape, and its centring gap is measured only when that shape changes | [crates/interface.md](crates/interface.md) |
| D-5882 | Every latency figure carries the build it was measured in, and the load is sampled around every run | [app/melyth.md](app/melyth.md) |
| D-5900 | The window's column widths and limits are the engine's, and the shell sends only what the person moved | [app/melyth.md](app/melyth.md) |
| D-5901 | A cache file's extensions are the import formats' own | [app/melyth.md](app/melyth.md) |
| D-5902 | What the shell still decides is listed per target with the slice that moves it, beside the ratchet | [app/melyth.md](app/melyth.md) |
| D-5920 | The one header layout gained a number field, so a frame or value field in any header is placed and painted by the shared strip | [crates/interface.md](crates/interface.md) |
| D-5921 | A kept header is given a new number without building its items again | [crates/interface.md](crates/interface.md) |
| D-5922 | The Timeline's trailing group is part of its one header strip, and its own button and field painters are gone | [crates/interface.md](crates/interface.md) |
| D-5923 | One wording for "arrives with", in the header vocabulary | [crates/interface.md](crates/interface.md) |
| D-6000 | The shell's panels and menus are answered from the recorded tables, loaded beside the drawing tables | [crates/interface.md](crates/interface.md) |
| D-6001 | One place decides whether a panel and a row show, whichever table it came from | [crates/interface.md](crates/interface.md) |
| D-6004 | Swift draws the panel and menu rows the session names, and keeps every row of a panel no recorded table holds | [app/melyth.md](app/melyth.md) |
| D-6005 | A drawn operation row takes its wording and its availability from the session, and the shell passes only the engine read | [app/melyth.md](app/melyth.md) |
| D-6006 | Developer extras and the Cycles debug states are decided in the session, beside every other state | [crates/interface.md](crates/interface.md) |
| D-6007 | One hidden set per answer, and one request per draw rather than per panel | [crates/interface.md](crates/interface.md) |
| D-6020 | The workspace layout store is a Rust model, and the host holds its bytes rather than its rules | [crates/interface.md](crates/interface.md) |
| D-6021 | The three policies around a tree edit belong to the store, not to the caller that edits the tree | [crates/interface.md](crates/interface.md) |
| D-6022 | The layout store names the keys it is saved under, and the host only moves the bytes | [crates/interface.md](crates/interface.md) |
| D-6023 | The area-split and area-move gesture bindings live in the keymap table, though the reference hardcodes them in C | [crates/interface.md](crates/interface.md) |
| D-6024 | One place clamps a divider fraction | [crates/interface.md](crates/interface.md) |
| D-6025 | The per-draw region reads are answered by `AreaRegions`, the small value the host caches | [crates/interface.md](crates/interface.md) |
| D-6040 | The + and − of a preset menu are two typed actions, and the presets a person saves are kept with their preferences | [app/melyth.md](app/melyth.md) |
| D-6041 | The presets popover is the panel's own form, and the new preset's name is typed in it, not in one name shared by every panel | [app/melyth.md](app/melyth.md) |
| D-6042 | − is drawn only beside a preset the person saved | [app/melyth.md](app/melyth.md) |
| D-6043 | A preset's name is kept as the person typed it, and its key is the slug the recorded presets already use | [app/melyth.md](app/melyth.md) |
| D-6044 | Saving a preset records the settings Melyth has, and refuses only when it can read none of them | [app/melyth.md](app/melyth.md) |
| D-6045 | Saving or removing a preset is not an undo step | [app/melyth.md](app/melyth.md) |
| D-6060 | The one header layout reads a text selection from the widget crate rather than keeping a second copy | [crates/interface.md](crates/interface.md) |
| D-6061 | A colour swatch and a label are header items, not painting a header does by hand | [crates/interface.md](crates/interface.md) |
| D-6062 | A header number says how it is filled, and the fill decides the arrows and the colours | [crates/interface.md](crates/interface.md) |
| D-6063 | The 3D view's tool settings row is the one header layout, and it scrolls rather than stopping | [crates/interface.md](crates/interface.md) |
| D-6064 | The viewport chrome crate splits into values, items and strip, and loses its second set of painters | [crates/interface.md](crates/interface.md) |
| D-6100 | The autosave timer asks the engine how often to save, and nothing else decides it | [app/melyth.md](app/melyth.md) |
| D-6101 | A tool gizmo payload carries only the keys that tool uses, and the engine fills the rest | [app/melyth.md](app/melyth.md) |
| D-6102 | A number that only the host can know stays in the host, and the handbook says which ones they are | [app/melyth.md](app/melyth.md) |
| D-6103 | The C boundary carries the name of a choice, never its number | [app/melyth.md](app/melyth.md) |
| D-6104 | A member of the engine client with no caller anywhere is deleted, not kept for later | [app/melyth.md](app/melyth.md) |
| D-6105 | The font extensions Melyth reads are named once, in a package the file browser and the importer both read | [app/melyth.md](app/melyth.md) |
| D-6106 | An Edit Mode or placement tool's starting settings are the engine's, asked for once | [app/melyth.md](app/melyth.md) |
| D-6107 | A sentence the engine client shows is composed in the session from a typed message | [app/melyth.md](app/melyth.md) |
| D-6108 | A value the engine already fills is sent absent, not restated by the shell | [app/melyth.md](app/melyth.md) |
| D-6148 | The features the CPU device skips are one list, read by the renderer and by the panels | [crates/interface.md](crates/interface.md) |
| D-6149 | A row is matched to its feature by owner and name, never by name alone | [crates/interface.md](crates/interface.md) |
| D-6150 | While the Device is CPU, a control for a feature the device skips is disabled and names #1793 | [crates/interface.md](crates/interface.md) |
| D-6220 | An unbuilt control's tooltip is worded in one place, the 3D view's tool column included | [crates/interface.md](crates/interface.md) |
| D-6221 | A tool group whose every variant is unbuilt draws one disabled button, not a flyout of unbuilt rows | [crates/interface.md](crates/interface.md) |
| D-6300 | The app shell's operations are named by the engine, and `Operator(words:)` is the only way to name one | [app/melyth.md](app/melyth.md) |
| D-6301 | The status bar's context menu is the Interface preferences page's own rows | [app/melyth.md](app/melyth.md) |
| D-6302 | A preference's fallback is the engine's own default, read through the mirrored type | [app/melyth.md](app/melyth.md) |
| D-6303 | Batch Rename's words and its target list are the engine's | [app/melyth.md](app/melyth.md) |
| D-6305 | Every number and colour the shell draws with comes from the engine | [app/melyth.md](app/melyth.md) |
| D-6306 | An operation built from a family of ids takes its words from the family | [app/melyth.md](app/melyth.md) |
| D-6307 | The words the app says while it is driven come from the engine | [app/melyth.md](app/melyth.md) |
| D-6308 | The Keymap preferences page's words and the Escape key code are the engine's | [app/melyth.md](app/melyth.md) |
| D-6309 | The Check Views window's sentences, thresholds and colours are the engine's | [app/melyth.md](app/melyth.md) |
| D-6310 | The system reports are composed in the engine | [app/melyth.md](app/melyth.md) |
| D-6311 | The animation player's keys are the engine's keymap | [app/melyth.md](app/melyth.md) |
| D-6312 | Bake Action's form is the engine's | [app/melyth.md](app/melyth.md) |
| D-6313 | The Add menus' objects are named by the engine | [app/melyth.md](app/melyth.md) |
| D-6314 | The Swift data-block template went with its last caller | [app/melyth.md](app/melyth.md) |
| D-6315 | The interaction trace's sentences are the engine's | [app/melyth.md](app/melyth.md) |
| D-6316 | The Interface page's choices and the drop and arrival sentences are the engine's | [app/melyth.md](app/melyth.md) |
| D-6317 | The shell menus' words, their separators and the host report are the engine's | [app/melyth.md](app/melyth.md) |
| D-6318 | The numbers and strings left in the interface kit are the host's own, and this entry names every family | [app/melyth.md](app/melyth.md) |
| D-6396 | A window copy holds the area it was asked to duplicate, with the editor the request names | [crates/interface.md](crates/interface.md) |
| D-6421 | The status bar's rows are named once, and both the preferences page and the toggles read them | [crates/interface.md](crates/interface.md) |
| D-6465 | The Marker menu's rows reach the engine through one MarkerOperators registration | [app/melyth.md](app/melyth.md) |
| D-6466 | Move Marker, Duplicate Marker and the Timeline's three View framing rows wait for #38 | [app/melyth.md](app/melyth.md) |
| D-6467 | Duplicate Marker to Scene always lists the scenes as a submenu | [app/melyth.md](app/melyth.md) |
| D-6468 | Jump to Marker is the nearest scene marker, and greys when there is none in that direction | [app/melyth.md](app/melyth.md) |
| D-6469 | The playhead's measures are the reference's own, in one place every frame ruler reads | [crates/interface.md](crates/interface.md) |
| D-6470 | A popover's chevron is the widget's triangle pair, never the panel disclosure icon | [crates/interface.md](crates/interface.md) |
| D-6471 | A header separator is an item in the row, and a menu's stillness is a radius | [crates/interface.md](crates/interface.md) |
| D-6472 | One name per measure: the header's height, the shell's window step, and a value that cannot resize a field | [crates/interface.md](crates/interface.md) |
| D-6483 | The interface's scale has two roots, and the widget unit is derived from them | [crates/interface.md](crates/interface.md) |
| D-6484 | The measured factors are a table the metrics load, not literals in their constructor | [crates/interface.md](crates/interface.md) |
| D-6485 | A factor the loaded table does not hold draws zero rather than a second copy of itself | [crates/interface.md](crates/interface.md) |
| D-6486 | A menu's separator is its own metric, because the reference's menu case is seven points | [crates/interface.md](crates/interface.md) |
| D-6487 | The pixel size is a whole number of lines, and the metrics' `pixel` is a reading of it | [crates/interface.md](crates/interface.md) |
| D-6488 | The interface metrics are public, so the crates holding the same numbers can read them | [crates/interface.md](crates/interface.md) |
| D-6489 | The active tool is one value held per object mode, not seven global flags | [app/melyth.md](app/melyth.md) |
| D-6490 | A theme change makes the window's own bars, sidebar and inspector forget their painting too | [app/melyth.md](app/melyth.md) |
| D-6492 | The theme-drawing turn renders every attached viewport, not just every screen | [app/melyth.md](app/melyth.md) |
| D-6493 | The 3D cursor's ring, crosshair and dash are fractions of the widget unit | [crates/interface.md](crates/interface.md) |
| D-6494 | A modal transform's pointer is the window system's, except where the helpline draws it | [crates/interface.md](crates/interface.md) |
| D-6495 | Nothing the app draws can keep up with the pointer, so a pointer glyph is never drawn where the window system can show one | [crates/interface.md](crates/interface.md) |
| D-6496 | The 3D cursor's rim is one point wide, because the reference's cursor pass is one pixel | [app/melyth.md](app/melyth.md) |
| D-6499 | The shell carries the corner gesture's modifier, and opens the window the duplicate intent asks for | [app/melyth.md](app/melyth.md) |
| D-6507 | The Physics tab's cards come from a layout table, not the panel table | [crates/interface.md](crates/interface.md) |
| D-6509 | A layout table's subpanel names its parent, its condition and whether it starts closed | [crates/interface.md](crates/interface.md) |
| D-6512 | The add grid is drawn from the engine's facts, not from table rows | [crates/interface.md](crates/interface.md) |
| D-6513 | A physics row names its property definition | [crates/interface.md](crates/interface.md) |
| D-6514 | The Rigid Body World's card is written by hand | [crates/interface.md](crates/interface.md) |
| D-6515 | A Cache panel's buttons carry their cache in the operator id | [crates/interface.md](crates/interface.md) |
| D-6516 | The Rigid Body World's cache and field weights follow the shared helpers | [crates/interface.md](crates/interface.md) |
| D-6519 | A physics tab's own operators become actions in the region, and one that takes a choice carries it in its id | [crates/hosting.md](crates/hosting.md) |
| D-6520 | The Scene tab's Rigid Body World panel holds the world card, which the tab's own Rust panels cannot build | [crates/interface.md](crates/interface.md) |
| D-6521 | A content field that changes the panels must be named in the region's rebuild list | [crates/interface.md](crates/interface.md) |
| D-6522 | An operator id's own type lives in its own module, below the panels that build it | [crates/interface.md](crates/interface.md) |
| D-6530 | The window's picture is composed from the engine's own captures, and `cacheDisplay` only adds the AppKit overlays on top | [app/melyth.md](app/melyth.md) |
| D-6531 | A capture that drew nothing is a refusal that names the step, never a saved file | [app/melyth.md](app/melyth.md) |
| D-6532 | The picture writer refuses a buffer too small for its size, and refuses a file it wrote with no bytes in it | [app/melyth.md](app/melyth.md) |
| D-6533 | `save_screenshot` replies with the full path it wrote | [app/melyth.md](app/melyth.md) |
| D-6543 | The Timeline draws its point-cache strips at the foot of the frame area, four points tall, stacked in the order the reference lists an object's caches | [crates/interface.md](crates/interface.md) |
| D-6544 | A cache strip's colour is the reference's per-type colour mixed six tenths toward the frame area's background, with the state carried by the strip's two tones | [crates/interface.md](crates/interface.md) |
| D-6545 | Baking and Previewed, which the reference has no state for, are drawn by alpha below every settled state | [crates/interface.md](crates/interface.md) |
| D-6546 | The Timeline shows only the active object's caches, and the rigid body world's strip only while the active object is a rigid body | [crates/interface.md](crates/interface.md) |
| D-6547 | The Cache menu's eight toggles are the Timeline's own stored settings, each on by default | [crates/interface.md](crates/interface.md) |
| D-6548 | The seven cache-type rows are disabled while Show Cache is off | [crates/interface.md](crates/interface.md) |
| D-6549 | Melyth draws the cached spans alone, not the reference's faint band over a cache's configured frame range | [crates/interface.md](crates/interface.md) |
| D-6600 | A popover hangs centred under its chevron, and a pull-down menu does not | [crates/interface.md](crates/interface.md) |
| D-6601 | A popup is held the reference's ten points from the window, and only the top margin scales | [crates/interface.md](crates/interface.md) |
| D-6602 | A popover is ten widget units wide, scaled by the text style's point size | [crates/interface.md](crates/interface.md) |
| D-6603 | The measured factor table lives in the theme package, where the metrics and the popups both reach it | [crates/interface.md](crates/interface.md) |
| D-6604 | The reference's default text point size is one value | [crates/interface.md](crates/interface.md) |
| D-6605 | Hovering a control shows what it is, read from the guide, instead of a right-click Info link | [crates/interface.md](crates/interface.md) |
| D-6606 | The overlay's padding and width are the reference's tooltip numbers, measured | [crates/interface.md](crates/interface.md) |
| D-6607 | The first panel waits half a second, the next appears quickly | [crates/interface.md](crates/interface.md) |
| D-6608 | The overlay is composed over the editor, never laid out inside it | [crates/interface.md](crates/interface.md) |
| D-6609 | The guide's own text is generated into a table, read by one function | [crates/interface.md](crates/interface.md) |
| D-6615 | The screen finds the hovered control in the area's hit targets, and names it by its action | [crates/interface.md](crates/interface.md) |
| D-6619 | A popover is as wide as its own panel declares, and ten units only when it declares nothing | [crates/interface.md](crates/interface.md) |
| D-6620 | A pointer resting on a control keeps the screen asking for frames until the overlay settles | [crates/interface.md](crates/interface.md) |
| D-6621 | A target that opens a menu is read as that menu, and the prefix that says so is defined once | [crates/interface.md](crates/interface.md) |
| D-6622 | The header strip spaces, spreads and clips its items the way the reference does | [crates/interface.md](crates/interface.md) |
| D-6623 | Every header item takes its own family's pad on the widget unit, and the chevron lives inside it | [crates/interface.md](crates/interface.md) |
| D-6624 | A widget embosses only while its own outline is opaque | [crates/interface.md](crates/interface.md) |
| D-6625 | The disabled factor dims the theme block first, and a panel header's fades and offsets are the reference's own | [crates/interface.md](crates/interface.md) |
| D-6626 | An embossed widget insets its icon by four scaled pixels and its text by a whole icon width and two | [crates/interface.md](crates/interface.md) |
| D-6627 | A toggle, a checkbox and a radio row each draw from their own theme block, and an off icon is dimmed | [crates/interface.md](crates/interface.md) |
| D-6628 | A filled bar, a number field's zones and a progress bar are the reference's own cases, with the outline drawn alone | [crates/interface.md](crates/interface.md) |
| D-6629 | A text field's selection and caret are a whole pixel in from its edges | [crates/interface.md](crates/interface.md) |
| D-6630 | A dropdown draws the arrow pair in its item colour, and a narrow icon-only popover draws none | [crates/interface.md](crates/interface.md) |
| D-6631 | A swatch shows its alpha over the reference's checkerboard, and disabled dims the colour alone | [crates/interface.md](crates/interface.md) |
| D-6632 | A popup overlaps the edge of the button it hangs from by one point, and rounds the corners the button does not touch | [crates/interface.md](crates/interface.md) |
| D-6633 | A header pulldown is as wide as its widest row plus three widget units, and a menu taller than the screen clips and scrolls instead of spilling into columns | [crates/interface.md](crates/interface.md) |
| D-6634 | Menu keyboard navigation wraps at both ends, the Left arrow closes any level, and a key step locks the pointer out for eight points | [crates/interface.md](crates/interface.md) |
| D-6635 | The wheel scrolls a clipped menu and steps the highlight in a menu that fits | [crates/interface.md](crates/interface.md) |
| D-6636 | A menu assigns its own accelerator letters, two passes per block, and never matches one on a disabled row | [crates/interface.md](crates/interface.md) |
| D-6637 | A number key picks the nth row of a menu, and Return with nothing highlighted closes it | [crates/interface.md](crates/interface.md) |
| D-6638 | A submenu opens after a fifth of a second, and closes only once the pointer has stopped heading for it and left every safety rect of its chain | [crates/interface.md](crates/interface.md) |
| D-6639 | The asset shelf's search field is drawn as a text field, by the theme | [crates/interface.md](crates/interface.md) |
| D-6640 | A number field has step zones, drags at the reference's rates, snaps by its soft range, and is restored by Escape or a right press | [crates/interface.md](crates/interface.md) |
| D-6641 | A click applies at the point it was pressed, and an edited field gets the reference's selection, jumps, undo and Tab | [crates/interface.md](crates/interface.md) |
| D-6642 | A viewport popover insets its block by half a widget unit and rounds only the corners away from its button | [crates/interface.md](crates/interface.md) |
| D-6643 | Every header icon button takes the reference's pad factor on the widget unit, decided in one place | [crates/interface.md](crates/interface.md) |
| D-6644 | A tool settings control is as wide as the reference's pad on the widget unit, never a round number | [crates/interface.md](crates/interface.md) |
| D-6645 | The tool column region is the reference's margin plus one icon column, derived from the toolbar icon size | [crates/interface.md](crates/interface.md) |
| D-6646 | The viewport sidebar is a 280 pt region whose category tab strip takes one widget unit of it | [crates/interface.md](crates/interface.md) |
| D-6647 | The Active Tool panel is one panel: the tool's name behind the reference's icon spacing, then its own settings | [crates/interface.md](crates/interface.md) |
| D-6648 | The properties tab column is an aligned strip: its tabs touch, and only its groups part | [crates/interface.md](crates/interface.md) |
| D-6649 | The properties header's search field is the reference's dummy string plus its pad, measured | [crates/interface.md](crates/interface.md) |
| D-6650 | The decorator column is every split row's own, and it sits outside the label split | [crates/interface.md](crates/interface.md) |
| D-6651 | A panel header's preset popover is icon-only, past the header's separator | [crates/interface.md](crates/interface.md) |
| D-6652 | An area edge snaps on the reference's one-point grid, with the truncated header pull and divisions measured from the screen rect | [crates/interface.md](crates/interface.md) |
| D-6653 | One header height, the reference's 26 points, decides every area and region minimum | [crates/interface.md](crates/interface.md) |
| D-6654 | The corner gesture acts on the press; Shift duplicates into a new window and Ctrl swaps | [crates/interface.md](crates/interface.md) |
| D-6655 | Splitting and joining from the corner take the reference's per-axis limits | [crates/interface.md](crates/interface.md) |
| D-6656 | Docking from the corner takes the reference's half-pull band, accelerator and thin and short rules | [crates/interface.md](crates/interface.md) |
| D-6657 | Maximize and Focus Mode refuse what the reference refuses, and Focus Mode hides the global bars | [crates/interface.md](crates/interface.md) |
| D-6658 | A click on a region's handle unhides the region instead of resizing it | [crates/interface.md](crates/interface.md) |
| D-6659 | The status bar is the reference's global header: four points of padding, its gaps, its progress bar and its two flexible spacers | [crates/interface.md](crates/interface.md) |
| D-6660 | The status bar's context menu lists the display toggles the bar can serve | [crates/interface.md](crates/interface.md) |
| D-6661 | A workspace row is the reference's tab, and the active tool is kept per mode | [crates/interface.md](crates/interface.md) |
| D-6662 | The image editor's 2D cursor is the reference's dashed diamond and four dashed arms, sized by the interface scale | [crates/interface.md](crates/interface.md) |
| D-6663 | The sample readout is a full-width monospaced band with the reference's swatch and advances | [crates/interface.md](crates/interface.md) |
| D-6664 | The metadata overlay takes its line pitch from the font it draws in | [crates/interface.md](crates/interface.md) |
| D-6665 | The image editor's popovers ask the shared root for their width, as the reference's panels declare it | [crates/interface.md](crates/interface.md) |
| D-6666 | A channel row is eight tenths of a unit tall and the rows step by a tenth more | [crates/interface.md](crates/interface.md) |
| D-6667 | The node canvas's grid step follows the interface scale, not the widget unit | [crates/interface.md](crates/interface.md) |
| D-6668 | A node's fills are padded half a view unit on every edge, and the padding is in the radius | [crates/interface.md](crates/interface.md) |
| D-6669 | The node header's margins already were the reference's, and the study page's reference column said otherwise | [crates/interface.md](crates/interface.md) |
| D-6670 | The image editor's menu rows already carry every icon the reference's layout calls give | [crates/interface.md](crates/interface.md) |
| D-6671 | A node's outline ring is counted around the node, not anywhere in the region | [crates/interface.md](crates/interface.md) |
| D-6672 | The outliner's filter popover asks the shared root for its width, like every other popover | [crates/interface.md](crates/interface.md) |
| D-6673 | The outliner's header controls declare their widget kind and let the shared strip pad them | [crates/interface.md](crates/interface.md) |
| D-6674 | The outliner's search field is the reference's measured dummy string, floating between two spacers | [crates/interface.md](crates/interface.md) |
| D-6675 | The outliner's merged icons are a one-unit grid, with the count drawn on the icon | [crates/interface.md](crates/interface.md) |
| D-6676 | The outliner's users column is 1.2 units in from the scroll bar | [crates/interface.md](crates/interface.md) |
| D-6677 | A search match draws the selection band over the row, and yields to a drag | [crates/interface.md](crates/interface.md) |
| D-6678 | An empty draws no object-data row, so no OUTLINER_DATA_EMPTY is ever asked for | [crates/interface.md](crates/interface.md) |
| D-6679 | The timeline's header widths are the reference's widget kinds and its scale_x factors | [crates/interface.md](crates/interface.md) |
| D-6680 | The timeline's playhead box, stalk and keys are the reference's pixel counts | [crates/interface.md](crates/interface.md) |
| D-6681 | The top bar is a global header at four points, and its ID selectors are the reference's template | [crates/interface.md](crates/interface.md) |
| D-6682 | The file browser's two popovers ask the shared root for their width, as the panels declare it | [crates/interface.md](crates/interface.md) |
| D-6683 | The file browser's rows, header and path bar are the widget unit and the reference's own path-bar scale | [crates/interface.md](crates/interface.md) |
| D-6684 | A browser tile pads its icon and name by the reference's tile padding, and the prompt box is its message box | [crates/interface.md](crates/interface.md) |
| D-6685 | The console's font size is the reference's `lheight`, over the reference's own range | [crates/interface.md](crates/interface.md) |
| D-6686 | The info log's line height follows the interface scale | [crates/interface.md](crates/interface.md) |
| D-6687 | One scroll-bar width for the text editors, the reference's view2d scroller | [crates/interface.md](crates/interface.md) |
| D-6689 | FBX Tangent Space is never disabled, and the test that pinned it disabled is deleted | [crates/interface.md](crates/interface.md) |
| D-6690 | The status bar reads the scene's duration, between the statistics and the memory | [crates/interface.md](crates/interface.md) |
| D-6691 | A tool tile fills its column, is 1.75 units tall, and joins its group with no gap and no line | [crates/interface.md](crates/interface.md) |
| D-6692 | A guide entry documents a control of its own editor, and the viewport's menus have an entry each | [crates/interface.md](crates/interface.md) |
| D-6693 | The active tool is one value per editor, not one value for the window | [crates/interface.md](crates/interface.md) |
| D-6694 | Two properties tab groups are parted by six points of blank space, with no line | [crates/interface.md](crates/interface.md) |
| D-6695 | The properties search field shows no placeholder, because the reference's property defines none (superseded by D-11785) | [crates/interface.md](crates/interface.md) |
| D-6696 | A row whose value is a string or a data-block reference takes the blank decorator, never a keyframe dot | [crates/interface.md](crates/interface.md) |
| D-6698 | The outliner's type-filter kind menu is greyed, not disabled, so it still opens | [crates/interface.md](crates/interface.md) |
| D-6699 | A menu opened at the pointer is its widest label plus two and a half units | [crates/interface.md](crates/interface.md) |
| D-6900 | The status bar draws the input status, then the warning beside the jobs, then the info | [crates/interface.md](crates/interface.md) |
| D-6901 | The status bar's own menu sets the preference its rows name | [crates/interface.md](crates/interface.md) |
| D-7000 | The Sequencer's sidebar has no Strip tab, because the reference never registers its panel | [crates/interface.md](crates/interface.md) |
| D-7001 | Proxy and Cache are polled on an active strip, not on a non-empty strip list | [crates/interface.md](crates/interface.md) |
| D-7002 | The clip editor's polls read the editor's own clip, not the project's clip list | [crates/interface.md](crates/interface.md) |
| D-7003 | 2D Stabilization stays listed in Mask mode | [crates/interface.md](crates/interface.md) |
| D-7004 | Both media editors' header menus are chosen from the editor's own state | [crates/interface.md](crates/interface.md) |
| D-7005 | The clip editor has no Mask tab until its seven panels exist | [crates/interface.md](crates/interface.md) |
| D-7006 | The sequencer's three strip interactions are deleted, not wired | [crates/interface.md](crates/interface.md) |
| D-7020 | The channel list walks the reference's own offsets, not one padding for every row | [crates/interface.md](crates/interface.md) |
| D-7021 | A channel name's baseline is the row centre dropped a fifth of a unit | [crates/interface.md](crates/interface.md) |
| D-7022 | The channel row's band, group rectangle, slider and Graph Editor inset are the reference's own fractions | [crates/interface.md](crates/interface.md) |
| D-7023 | A channel rename field runs to the region's right edge, never narrower than a unit | [crates/interface.md](crates/interface.md) |
| D-7024 | The keyframe mark's side is half a widget unit, and everything on the key row is a fraction of it | [crates/interface.md](crates/interface.md) |
| D-7025 | A keyframe's outline shape is its handle type's, whether or not interpolation is shown | [crates/interface.md](crates/interface.md) |
| D-7026 | An NLA track is 1.2 units tall and its strip fills the track square | [crates/interface.md](crates/interface.md) |
| D-7027 | The marker band and a marker's name offset are the reference's own measures | [crates/interface.md](crates/interface.md) |
| D-7028 | The active tool is kept per workspace, editor family and mode | [crates/interface.md](crates/interface.md) |
| D-7029 | A header control carries its own horizontal scale, and the mirror axis toggles take the reference's 0.6 | [crates/interface.md](crates/interface.md) |
| D-7030 | An area edge's grab reach is the edge's own width plus three points | [crates/interface.md](crates/interface.md) |
| D-7031 | A corner drop picks its side by the target's own diagonals | [crates/interface.md](crates/interface.md) |
| D-7032 | Hovering brightens the whole colour block before the selected state reads it | [crates/interface.md](crates/interface.md) |
| D-7043 | The Text Editor's no-text menu set is owned by `OtherEditor` and carried to the region through the snapshot | [crates/interface.md](crates/interface.md) |
| D-7044 | The engine-free `OtherEditor.menus` request answers with the no-text set | [crates/interface.md](crates/interface.md) |
| D-7045 | `TEXT_MT_text`'s rows stay listed and disabled with #157 rather than being hidden with no text | [crates/interface.md](crates/interface.md) |
| D-7046 | Sync Selection is a per-area engine flag, and its Outliner filter row is a toggle that runs an operator | [crates/interface.md](crates/interface.md) |
| D-7047 | With Sync Selection off, the Outliner's clicks, box, select-all and drop route to the Outliner-only actions | [crates/hosting.md](crates/hosting.md) |
| D-7048 | `outliner_popup_content`'s menu shape still follows the clicked row, not the Outliner's own selection | [crates/hosting.md](crates/hosting.md) |
| D-7050 | The per-area editor key is `editor_area_key`, because three editors now key state by it | [crates/hosting.md](crates/hosting.md) |
| D-7060 | Which keymap variants a set of choices loads is decided once, in `melyth-keymap` | [crates/interface.md](crates/interface.md) |
| D-7061 | A keymap preference's dependency decides both whether its row is drawn and whether its variant loads | [crates/interface.md](crates/interface.md) |
| D-7062 | The three pointer-only keymap preferences wait for a pointer variant table, measured not assumed | [crates/interface.md](crates/interface.md) |
| D-7063 | A uniform event remap is not how the reference switches select mouse | [crates/interface.md](crates/interface.md) |
| D-7080 | A card's list carries its card in the list id, the way its cache buttons do | [crates/interface.md](crates/interface.md) |
| D-7083 | A physics card's cache slot is the cache it draws, not the first of its kind | [crates/interface.md](crates/interface.md) |
| D-7221 | A control whose driver is missing names the driver, never an arrival | [crates/interface.md](crates/interface.md) |
| D-7222 | A file request names the field the action it carries takes | [crates/hosting.md](crates/hosting.md) |
| D-7225 | The Asset Browser's Source List draws no catalogue rows until it draws the library's tree | [crates/interface.md](crates/interface.md) |
| D-7226 | The asset shelf's library chooser is the engine's libraries, and a Preferences library's row arrives with #156 | [crates/interface.md](crates/interface.md) |
| D-7227 | An Outliner display mode that arrives later says so instead of drawing nothing | [crates/hosting.md](crates/hosting.md) |
| D-7228 | Get Extensions arrives with #157, not with L15's layer-tracking issue | [crates/interface.md](crates/interface.md) |
| D-7231 | Update Shader is a live header button | [crates/interface.md](crates/interface.md) |
| D-7235 | Removing a draw function the reference never had installs its wrapper for good; Melyth's contributions are data | [crates/interface.md](crates/interface.md) |
| D-7250 | The chevron tells a popover from a pulldown, and only a pulldown goes unpainted | [crates/interface.md](crates/interface.md) |
| D-7251 | A header popover pads its label by the compact 1.25 units, a pulldown by 0.75 | [crates/interface.md](crates/interface.md) |
| D-7252 | A header label is clipped to its own button, less the chevron's room | [crates/interface.md](crates/interface.md) |
| D-7253 | A header popover with neither icon nor label is a full widget unit wide | [crates/interface.md](crates/interface.md) |
| D-7280 | A tooltip is a popup region built from the control's typed facts, not a joined status-bar line | [crates/interface.md](crates/interface.md) |
| D-7281 | The tooltip's delays are the reference's half second, fifth-second label pass and tenth-second reopening | [crates/interface.md](crates/interface.md) |
| D-7282 | The tooltip's six text colours are blends of the theme's tooltip text, not fixed greys | [crates/interface.md](crates/interface.md) |
| D-7283 | The tooltip's padding, wrapping, spacer and placement are the reference's TIP_ numbers | [crates/interface.md](crates/interface.md) |
| D-7284 | A tooltip's enum suffix is measured once: the reference counts its separator twice | [crates/interface.md](crates/interface.md) |
| D-7285 | Each tooltip line's baseline is centred in its line box | [crates/interface.md](crates/interface.md) |
| D-7286 | A popup block's padding, row gap and separator are derived once from the reference's measured factors | [crates/interface.md](crates/interface.md) |
| D-7287 | The statistics panel reads MiB, and each heading says whose figure follows it | [crates/interface.md](crates/interface.md) |
| D-7340 | The workspace sidebar's labels are left aligned, on one label column | [crates/interface.md](crates/interface.md) |
| D-7341 | The status bar's "Memory:" is the engine allocator's bytes in use, not the process footprint | [crates/interface.md](crates/interface.md) |
| D-7342 | The status bar's memory figure is formatted in binary byte units, as the reference formats it | [crates/interface.md](crates/interface.md) |
| D-7344 | The top bar's memory button says Process memory, and says MiB because it divides by 1024 | [crates/interface.md](crates/interface.md) |
| D-7370 | Every Melyth window owns the full-screen space macOS gives it, and only a dialog joins another's | [app/melyth.md](app/melyth.md) |
| D-7371 | A workspace switch sends the entered workspace's window facts and places its areas before the screen draws | [app/melyth.md](app/melyth.md) |
| D-7502 | A cropped piece is cropped to the bar the production layout drew, never to a copied height | [tools.md](tools.md) |
| D-7503 | The tooltip shot hovers a real header button and draws the text with the production bubble | [tools.md](tools.md) |
| D-7504 | The pieces that need session state carry a named fixture, because the real state is behind the engine crates | [tools.md](tools.md) |
| D-7505 | The reference's picture comes from a background copy's own window, captured by its id and never fronted | [tools.md](tools.md) |
| D-7506 | A pair's verdict is computed from named readings, never left to the eye | [tools.md](tools.md) |
| D-7508 | A piece the reference does not have says so, and is never counted as a match | [tools.md](tools.md) |
| D-7509 | The background copy is found and quit by its own pid, never by application name | [tools.md](tools.md) |
| D-7510 | `open -g -F -n` and not `-j`, because a hidden application has no backing store | [tools.md](tools.md) |
| D-7511 | A piece the reference will not show stays numbers against numbers, and records exactly what was tried | [tools.md](tools.md) |
| D-7512 | Two pictures are never compared pixel by pixel; the verdict stays with the numbers | [tools.md](tools.md) |
| D-7550 | An editor's active keymaps are the reference's whole region handler stack, recorded as a table | [crates/interface.md](crates/interface.md) |
| D-7551 | A binding's rank is its keymap's place in the handler stack, then its row in the recorded table | [crates/interface.md](crates/interface.md) |
| D-7552 | Which shortcuts work is walked and written down, not pressed one at a time | [crates/interface.md](crates/interface.md) |
| D-7553 | A region toggle acts on the area the key event is in, never on an engine's active viewport | [app/melyth.md](app/melyth.md) |
| D-7726 | Each boid rule type is its own operator id, and the Texture Specials items are the slot clipboard's | [crates/hosting.md](crates/hosting.md) |
| D-7751 | A physics operator reaches the app through one `PhysicsOperators` provider, registered per window | [app/swift-host.md](app/swift-host.md) |
| D-7752 | Each physics menu choice carries its type in the operator id, and nothing else is suffixed | [app/swift-host.md](app/swift-host.md) |
| D-7755 | A Collection pointer row is a `pointer=` flag on the layout table, so every tab's pointers reach it | [crates/interface.md](crates/interface.md) |
| D-7780 | The point-cache strips live in a package, because the reference draws them in two editors from one function | [crates/interface-draw.md](crates/interface-draw.md) |
| D-7781 | The Dope Sheet draws its cache strips at the foot of its canvas, below every channel row, and only in the Dope Sheet | [crates/interface.md](crates/interface.md) |
| D-7782 | The Dope Sheet and the Timeline share the eight Cache settings, where the reference gives each editor its own | [crates/interface.md](crates/interface.md) |
| D-7783 | A Cache menu row is served to the editor its menu id names, so one registration works in both editors | [crates/interface.md](crates/interface.md) |
| D-7870 | The Text Editor's body is edited through the engine's typed text actions, and the drawn body is a snapshot of the text data-block | [crates/interface.md](crates/interface.md) |
| D-7871 | Undo groups a body edit exactly as the reference's operator flags do, so typing undoes one keystroke at a time | [crates/hosting.md](crates/hosting.md) |
| D-7872 | The body's operator ids are the reference's operator names with the recorded rows' dotted variants | [crates/interface.md](crates/interface.md) |
| D-7873 | A page move carries the drawn line count, because the reference reads it from its own draw | [crates/interface.md](crates/interface.md) |
| D-7874 | Cut is a copy and a cut, and a pasted clipboard is pasted rather than typed | [crates/interface.md](crates/interface.md) |
| D-7875 | The region's own text editing is deleted, and with it three behaviours the reference does not have | [crates/interface.md](crates/interface.md) |
| D-7876 | The Text Editor's snapshot names no arrival, because nothing the region draws arrives any more | [crates/interface.md](crates/interface.md) |
| D-7900 | Preferences lists Add-ons and Get Extensions as built sections, in the reference's own groups | [crates/interface.md](crates/interface.md) |
| D-7901 | The Add-ons support filter is three toggles, because Melyth has no multi-select enum control | [crates/interface.md](crates/interface.md) |
| D-7902 | An empty name or path carries an error badge, because Melyth's text field has no alert tint | [crates/interface.md](crates/interface.md) |
| D-7903 | The Official support level carries no icon, because Melyth has no brand icon to draw | [crates/interface.md](crates/interface.md) |
| D-7904 | A missing Python driver prompts to install it and leaves the add-on list live | [crates/interface.md](crates/interface.md) |
| D-7905 | An extension row's own actions are drawn in the expanded row, not a dropdown menu | [crates/interface.md](crates/interface.md) |
| D-7906 | Auto Run Python Scripts is drawn under Save & Load, where the reference shows it | [crates/interface.md](crates/interface.md) |
| D-7907 | Script Directories is its own File Paths panel, not a row inside Data | [crates/interface.md](crates/interface.md) |
| D-7918 | The status bar has no checking state, because Melyth's repository sync is one blocking action | [crates/interface.md](crates/interface.md) |
| D-7919 | The extensions-updates count is drawn beside its icon, not over it | [crates/interface.md](crates/interface.md) |
| D-7930 | Headless mode is the reference's command line, parsed in the app beside the arguments it reads | [app/melyth.md](app/melyth.md) |
| D-7931 | Every headless argument reaches the engine as a registered action, never a second way in | [app/melyth.md](app/melyth.md) |
| D-7932 | `--python-expr` runs its source through the Text Editor's actions, not a direct call into the driver | [app/melyth.md](app/melyth.md) |
| D-7933 | `--run` is Melyth's own argument for a JSON action list | [app/melyth.md](app/melyth.md) |
| D-7934 | A refused headless argument ends the run with a non-zero exit code | [app/melyth.md](app/melyth.md) |
| D-7935 | `-f` renders each frame by setting the frame range and puts the project's own range back | [app/melyth.md](app/melyth.md) |
| D-7936 | `-a` means Render Animation only, because one argument never carries two meanings | [app/melyth.md](app/melyth.md) |
| D-7937 | The headless step parser is in the app, so the deleted crate module stays deleted | [app/melyth.md](app/melyth.md) |
| D-7938 | An unknown engine or format is refused with its choices, instead of a `help` pseudo-value | [app/melyth.md](app/melyth.md) |
| D-7939 | A headless run turns the action endpoint on only while a script needs it | [app/melyth.md](app/melyth.md) |
| D-8020 | The sequencer's snapshot reads `scene.sequence_editor`, and its three interactions run typed actions | [crates/interface.md](crates/interface.md) |
| D-8021 | A strip's fill is its colour tag, else its kind's theme colour with the reference's hue offset | [crates/interface.md](crates/interface.md) |
| D-8022 | The strip hue offset reuses `melyth-mesh`'s colour models rather than a second copy | [crates/interface.md](crates/interface.md) |
| D-8023 | A channel's mute and lock widgets are live, and each sends the flag it is about to show | [crates/interface.md](crates/interface.md) |
| D-8024 | The clip editor's drawing is a `ClipCanvas` snapshot in normalised frame coordinates | [crates/interface.md](crates/interface.md) |
| D-8025 | The clip's markers, pattern, search box, paths, plane tracks and 2D cursor follow `clip_draw.cc` | [crates/interface.md](crates/interface.md) |
| D-8026 | The stabilised clip view is not drawn, and nothing on screen offers it | [crates/interface.md](crates/interface.md) |
| D-8027 | The clip editor's view type and marker display take the reference's `SpaceClip` defaults | [crates/interface.md](crates/interface.md) |
| D-8028 | The clip sidebar's three tabs poll the CLIP view, as the reference's panels do | [crates/interface.md](crates/interface.md) |
| D-8029 | The media editors' region tests share one helper module, so no test file passes 1,000 lines | [crates/interface.md](crates/interface.md) |
| D-8031 | The clip's decoded frame reaches the screen as an uploaded picture keyed by clip and frame, not a new picture source | [crates/interface.md](crates/interface.md) |
| D-8032 | A clip whose footage will not decode says why and still draws its tracks | [crates/interface.md](crates/interface.md) |
| D-8057 | The eight Cache settings stay one stored set in R14.12 | [crates/interface.md](crates/interface.md) |
| D-8080 | The Asset Browser's tiles are the reference's widget-unit geometry, read from one tile metric | [crates/interface.md](crates/interface.md) |
| D-8081 | A library chooser row and a catalogue row are places, with a depth | [crates/interface.md](crates/interface.md) |
| D-8082 | The reference's "Melyth IDs" filter row is named "Data-Blocks" | [crates/interface.md](crates/interface.md) |
| D-8083 | An unreadable library file is a warning row above the tiles | [crates/interface.md](crates/interface.md) |
| D-8084 | The Asset Browser opens with its Source List shown | [crates/interface.md](crates/interface.md) |
| D-8085 | The Link and Append option panels are Rust layouts, and their defaults are the app's one copy | [crates/interface.md](crates/interface.md) |
| D-8086 | The eleven Asset Browser menu rows still arrive with #156 | [crates/interface.md](crates/interface.md) |
| D-8087 | The Asset Details button is drawn disabled with #156 | [crates/interface.md](crates/interface.md) |
| D-8088 | The Asset Browser keeps its own per-area view state | [crates/interface.md](crates/interface.md) |
| D-8089 | The data-block filters live on the view state, not on the mirrored settings | [crates/interface.md](crates/interface.md) |
| D-8091 | Listing one group inside a library file bypasses the asset index | [crates/interface.md](crates/interface.md) |
| D-8120 | The text and console menu rows go live by being offered in the operator registry, not by the engine growing a path | [app/melyth.md](app/melyth.md) |
| D-8121 | Each row's availability is the reference operator's own poll, not a judgement about when it should be usable | [app/melyth.md](app/melyth.md) |
| D-8122 | A text or console operator claims no keyboard shortcut, because the focused region already routes the key | [app/melyth.md](app/melyth.md) |
| D-8123 | The shell reads the Text Editor's and the console's facts through their read-only describe actions | [app/melyth.md](app/melyth.md) |
| D-8124 | text.open and text.save_as get their file dialogs from the shell, so both rows go live | [app/melyth.md](app/melyth.md) |
| D-8125 | Three rows stay disabled with #157, because what they do is the host's, not the action's | [app/melyth.md](app/melyth.md) |
| D-8126 | The catch-all text. and console. arrivals are gone, and the ratchet fell from six to four | [app/melyth.md](app/melyth.md) |
| D-8127 | Copy, Cut and Copy as Script read the engine's reply for the clipboard, then take the step that changes the text | [app/melyth.md](app/melyth.md) |
| D-8128 | A row performed from a menu applies its action directly, and the region keeps its own path | [app/melyth.md](app/melyth.md) |
| D-8190 | The clip editor's toolbar, header popovers and Mask panels are declared once, in the panel inventory | [crates/interface.md](crates/interface.md) |
| D-8191 | `show_stable` has its control in Clip Display, disabled with #1211 until the draw list can rotate a picture | [crates/interface.md](crates/interface.md) |
| D-8192 | `CLIP_PT_2d_cursor`'s pivot-point poll is a property condition in `melyth-interface-panels` | [crates/interface.md](crates/interface.md) |
| D-8193 | The mask operators are routed per operator, never by a `mask.` catch-all | [crates/interface.md](crates/interface.md) |
| D-8194 | Six clip pie menus, not five | [crates/interface.md](crates/interface.md) |
| D-8195 | The Mask panels arrive as titled, disabled panels, because the inventory does not read an inherited `draw` | [crates/interface.md](crates/interface.md) |
| D-8231 | Melyth has one look on every system, and an interface is an installed extension over one painter | [app/melyth.md](app/melyth.md) |
| D-8404 | The clip view picker and the display filters are grouped header toggles | [crates/interface.md](crates/interface.md) |
| D-8405 | The Dope Sheet's channel geometry is the reference's, converted once into points | [crates/interface.md](crates/interface.md) |
| D-8406 | The clip editor's new view state is carried on `ClipCanvas` | [crates/interface.md](crates/interface.md) |
| D-8523 | The arrivals ledger drops the twenty-two rows that work and keeps the fifty-eight that do not | [app/melyth.md](app/melyth.md) |
| D-8594 | A mode shows its own default tool, and a tool that has left the mode's list is replaced rather than left dead | [crates/interface.md](crates/interface.md) |
| D-8595 | The reference's chevron-menu numbers are a gate step that names the control and the number | [crates/interface.md](crates/interface.md) |
| D-8630 | The active pointer table follows the chosen keymap preferences, in one memoised slot | [crates/interface.md](crates/interface.md) |
| D-8631 | The pointer rows of each keymap variant are generated beside the keyboard rows | [crates/interface.md](crates/interface.md) |
| D-8632 | The variant recorder dropped optional modifiers, which hid 47 of Alt Tool Access's rows | [crates/interface.md](crates/interface.md) |
| D-8634 | Texture Type ▸ World resolves no texture, so Melyth says so rather than drawing nothing | [crates/interface.md](crates/interface.md) |
| D-8636 | The texture editor edits the tree its path names, and the active node is its selection | [crates/hosting.md](crates/hosting.md) |
| D-8953 | Every Grease Pencil and mask property row is drawn disabled against its issue, because no property path serves one | [crates/interface.md](crates/interface.md) |
| D-8954 | A panel the reference draws from a mixin carries no rows, because the inventory records none | [crates/interface.md](crates/interface.md) |
| D-8955 | A style-switched panel declares its default branch, and a row the reference draws twice is declared once | [crates/interface.md](crates/interface.md) |
| D-8991 | The sequencer's preview is a region of the media editor, drawn from a plain-data snapshot of the rendered frame | [crates/interface.md](crates/interface.md) |
| D-8992 | The preview's key bindings are read from the recorded keymap table, and the numpad flag the host never sends is dropped | [crates/interface.md](crates/interface.md) |
| D-8993 | The five view-navigation operators are answered in the region, beside the view rectangle they move | [crates/interface.md](crates/interface.md) |
| D-8994 | The sequencer footer's chevron popover is 20 points wide, the reference's own widget unit | [crates/interface.md](crates/interface.md) |
| D-8995 | The Strip tab is the Properties editor's last tab, shown only when a sequencer scene has an active strip | [crates/interface.md](crates/interface.md) |
| D-9000 | The media editors' snapshot module is owned by arm, and its two clip-facing lines are the file owner's | [crates/hosting.md](crates/hosting.md) |
| D-9030 | The Asset Details region is the File Browser's sidebar region, because Melyth's region kinds have no TOOL_PROPS | [crates/interface.md](crates/interface.md) |
| D-9031 | The Asset Details region is 240 points wide, right-aligned, and off until it is asked for | [crates/interface.md](crates/interface.md) |
| D-9032 | Clear Asset is offered whenever data-blocks are selected, and the engine reports what was not an asset | [app/swift-host.md](app/swift-host.md) |
| D-9037 | A declared menu row is read by the row-facts reader and arrives with #157 until a declared operator runs | [crates/interface.md](crates/interface.md) |
| D-9071 | A Grease Pencil row is rooted by its panel, not by its definition's owner, because the definition table arrives with the recording | [crates/hosting.md](crates/hosting.md) |
| D-9110 | The Outliner paints its own value cell instead of calling the Properties editor's painter | [crates/interface.md](crates/interface.md) |
| D-9111 | The value column is pinned to the right at the reference's 7.5 widget units | [crates/interface.md](crates/interface.md) |
| D-9112 | A library root also appears in Unused Data, which the reference cannot show | [crates/interface.md](crates/interface.md) |
| D-9113 | The warning column draws the ERROR icon and folds its text into the row's tooltip | [crates/interface.md](crates/interface.md) |
| D-9114 | A system override is skipped by both of the reference's conditions, the animated one read through `property_key_states` | [crates/interface.md](crates/interface.md) |
| D-9115 | An override base row carries only the "unused" warning, because Melyth has no resync-leftover flag | [crates/interface.md](crates/interface.md) |
| D-9116 | The Hierarchies form nests an override by the relations Melyth can read | [crates/interface.md](crates/interface.md) |
| D-9117 | A Data API row is keyed by its property path behind an `rna:` prefix | [crates/interface.md](crates/interface.md) |
| D-9118 | Relocate is shown disabled with #1954, because a region cannot open a file browser | [crates/interface.md](crates/interface.md) |
| D-9119 | The invalid-override warning names `.melyth`, the format Melyth saves | [crates/interface.md](crates/interface.md) |
| D-9120 | The driver and keying-set rows act on the Data API row they were invoked from | [crates/interface.md](crates/interface.md) |
| D-9121 | The two drawn display modes drop their arrival in the Outliner's own snapshot | [crates/interface.md](crates/interface.md) |
| D-9151 | The reference's 66 per-node item operators are one Melyth action, reached by alias | [crates/interface.md](crates/interface.md) |
| D-9152 | An aliased item move names its direction in the id | [crates/interface.md](crates/interface.md) |
| D-9153 | The eight data-block node adds are not aliased | [crates/interface.md](crates/interface.md) |
| D-9300 | The Rust-drawn editors publish their operators through the same window provider the viewport uses, with the reference's own names derived in Rust | [app/melyth.md](app/melyth.md) |
| D-9301 | An editor-region row is published only when its action runs with no argument the pointer has to supply | [app/melyth.md](app/melyth.md) |
| D-9302 | The Sequencer, Clip and Mask rows let the engine report when there is nothing to act on, and only the Grease Pencil rows carry an availability gate | [app/melyth.md](app/melyth.md) |
| D-9303 | A newly published editor-region row is reachable by id and in its menu, and takes no keyboard shortcut | [app/melyth.md](app/melyth.md) |
| D-9304 | The node editors publish Read View Layers alone, because every other node operator needs a node or a socket the pointer picks | [app/melyth.md](app/melyth.md) |
| D-9440 | The node editor's item, zone and interface operators are published, because they act on the active node and need no pointer pick | [crates/interface.md](crates/interface.md) |
| D-9441 | A published node operator's words live in their own table, so the Clip and Mask table stays one owner's | [crates/interface.md](crates/interface.md) |
| D-9442 | Removing, duplicating and toggling an interface item name the tree's active item, read where the edit is resolved | [crates/interface.md](crates/interface.md) |
| D-9443 | A panel toggle is one typed operation each, not a sequence the boundary composes | [crates/interface.md](crates/interface.md) |
| D-9444 | The node editor's published rows resolve their tree through the one route the app already uses | [crates/interface.md](crates/interface.md) |
| D-9445 | The node editor's remaining operator-id gaps stay gaps, each for a reason already recorded | [crates/interface.md](crates/interface.md) |
| D-9446 | Resolving a consolidated node operator id is its own module at the boundary | [crates/interface.md](crates/interface.md) |
| D-9501 | Merge Edge carries the reference's `screen.edge_merge`, and the registry lists it disabled until the edge menu is drawn | [app/melyth.md](app/melyth.md) |
| D-9502 | Changing the Properties editor's tab is one id per tab, named for the tab's own help text | [app/melyth.md](app/melyth.md) |
| D-9503 | Save Autosave writes only when the project has unsaved changes | [app/melyth.md](app/melyth.md) |
| D-9504 | The reference's drop operators and its history reload have no argument-free id in Melyth | [app/melyth.md](app/melyth.md) |
| D-9506 | The view's picking queries are their own action group, so the interface enum stays under the file limit | [app/melyth.md](app/melyth.md) |
| D-9560 | Setting an area's editor by id stays the menu's operation, because the reference has no plain space-type setter | [app/melyth.md](app/melyth.md) |
| D-9563 | A new plain enum blocks the whole Swift action mirror, one type per rebuild | [app/swift-host.md](app/swift-host.md) |
| D-9565 | `taggedOperation` lives with the types it decodes, so every target that reads a tagged operation can see it | [app/melyth.md](app/melyth.md) |
| D-9568 | The operator recording opens every editor by its menu row, and an area that offers no row is not an area | [app/melyth.md](app/melyth.md) |
| D-9700 | The playhead tip's row width is one division, so the lowest row is exactly half a point | [crates/interface.md](crates/interface.md) |
| D-9701 | A strip's in-place number field does not claim a plain wheel, so the strip scrolls | [crates/interface.md](crates/interface.md) |
| D-9702 | Two tests that move the one drawn shade hold it in turn | [crates/interface.md](crates/interface.md) |
| D-10100 | A tooltip is armed only for a control with something to say, and only when the preference, the block and the drag allow it | [crates/interface.md](crates/interface.md) |
| D-10101 | A tooltip's lines are wrapped by the reference's own rules, hard limit included | [crates/interface.md](crates/interface.md) |
| D-10102 | The tooltip's maximum width is 600 points at every display scale, and the wrap width has no floor | [crates/interface.md](crates/interface.md) |
| D-10103 | A quick tip rearmed while one is on screen skips the label pass | [crates/interface.md](crates/interface.md) |
| D-10104 | A quick tip keeps its tip line, so the test that wanted the label alone was wrong | [crates/interface.md](crates/interface.md) |
| D-10105 | The screen arms the tooltip and asks for the region, the popup stack owns the region | [crates/interface.md](crates/interface.md) |
| D-10106 | A tooltip is anchored to the hovered control's rect, and its spec comes from the hit target | [crates/interface.md](crates/interface.md) |
| D-10107 | The Tooltips preference reaches the screen as a host fact | [crates/interface.md](crates/interface.md) |
| D-10108 | A press holds tooltips back until the pointer moves again, on the screen's own timing | [crates/interface.md](crates/interface.md) |
| D-10109 | A shown tooltip closes when the pointer leaves the control's rect | [crates/interface.md](crates/interface.md) |
| D-10250 | A Grease Pencil operator whose reference invoke reads the pointer is registered disabled with #158 | [app/swift-host.md](app/swift-host.md) |
| D-10252 | The Grease Pencil mode toggles poll on the active object, the weight direction toggle also on the mode | [app/swift-host.md](app/swift-host.md) |
| D-10355 | Clip ▸ Open Clip is listed and unavailable until a file path is given | [app/swift-host.md](app/swift-host.md) |
| D-10401 | An Asset Browser operator row resolves its subject from the read and refuses in the reference's words | [app/swift-host.md](app/swift-host.md) |
| D-10450 | The Text Editor's pointer rows take their subject from the editor's own state | [app/swift-host.md](app/swift-host.md) |
| D-10451 | Inserting nothing changes nothing, which is what the reference's own exec does | [app/swift-host.md](app/swift-host.md) |
| D-10457 | The two text rows that need a file are offered only for a text that has one | [app/swift-host.md](app/swift-host.md) |
| D-10460 | The three text rows once held back now run from their own exec | [app/swift-host.md](app/swift-host.md) |
| D-10500 | The extensions rows run over the actions the session already applies | [app/swift-host.md](app/swift-host.md) |
| D-10503 | The Add-ons page reads the merged `addons` list, not `legacy_addons` | [app/swift-host.md](app/swift-host.md) |
| D-10505 | A duplicate add-on names both files, each with its own folder button | [crates/interface.md](crates/interface.md) |
| D-10506 | A package operator takes its subject from the page's own state | [app/swift-host.md](app/swift-host.md) |
| D-10507 | A pose asset's subject waits on the Asset Browser's read until #156 | [app/swift-host.md](app/swift-host.md) |
| D-10508 | `extensions.package_uninstall_system` is registered and refuses, as the reference's own poll does | [app/swift-host.md](app/swift-host.md) |
| D-10510 | The dropped extension URL is read from the pasteboard the host hands over | [app/swift-host.md](app/swift-host.md) |
| D-10552 | The pointer leaving the window closes a shown tooltip over the reply the screen already answers with | [crates/interface.md](crates/interface.md) |
| D-10554 | Object Mode leaves every other mode's keymap out, as every other mode already does | [crates/interface.md](crates/interface.md) |
| D-10555 | A panel row with no recorded definition takes its label and default from the panel table, and its tooltip is not the reference's | [crates/interface.md](crates/interface.md) |
| D-10557 | The outliner's two module cycles are broken by moving the shared names down, not by a re-export | [crates/interface.md](crates/interface.md) |
| D-10576 | Melyth's help links are one table in the words crate | [app/melyth.md](app/melyth.md) |
| D-10601 | The 3D viewport's twenty-one recordable gap panels arrive through the panel config, not a second mechanism | [crates/interface.md](crates/interface.md) |
| D-10602 | A panel the recording never found shown is recorded as shown when never, not left out | [crates/interface.md](crates/interface.md) |
| D-10603 | VIEW3D_PT_curves is a C panel the extraction cannot carry, and arrives with #154 | [crates/interface.md](crates/interface.md) |
| D-10604 | VIEW3D_PT_gpencil_brush_presets is not recorded from an empty preset search path | [crates/interface.md](crates/interface.md) |
| D-10605 | The topbar's four shadow symmetry panels are recorded, and their rows wait on the generator reading TOPBAR | [crates/interface.md](crates/interface.md) |
| D-10650 | A Preferences panel carries the reference's class name, so the measured surface can see it | [crates/interface.md](crates/interface.md) |
| D-10651 | `USERPREF_PT_experimental_virtual_reality` and `USERPREF_PT_experimental_tweaks` are text inside string blocks, not registered classes | [crates/interface.md](crates/interface.md) |
| D-10652 | The studio-light editor becomes the sub-panel the reference nests it in | [crates/interface.md](crates/interface.md) |
| D-10653 | A theme row the reference's grid tells apart by column takes the reference's own name for it | [crates/interface.md](crates/interface.md) |
| D-10654 | The theme tree is drawn in full and waits on #1238; a per-index colour collection draws one row per member | [crates/interface.md](crates/interface.md) |
| D-10655 | Display Graphics waits on #1248 and Operating System Settings on #1251 | [crates/interface.md](crates/interface.md) |
| D-10656 | The Experimental section is listed rather than hidden behind a build kind | [crates/interface.md](crates/interface.md) |
| D-10657 | Asset Libraries is drawn on File Paths, where its class name says it belongs | [crates/interface.md](crates/interface.md) |
| D-10658 | The two extension popovers and VR Navigation are drawn as panels and wait on #157 | [crates/interface.md](crates/interface.md) |
| D-10659 | The four extension menus arrive through the editors' menu roots, not from Rust source | [crates/interface.md](crates/interface.md) |
| D-10905 | The node editor's operator macros are region commands, not actions | [crates/interface.md](crates/interface.md) |
| D-10908 | The node editor has one file drop, which splits the paths by extension | [crates/hosting.md](crates/hosting.md) |
| D-10917 | The Node Wrangler menu rows are read as one row id | [crates/hosting.md](crates/hosting.md) |
| D-10926 | Every action enum the registry reaches is named for the Swift generator | [app/swift-host.md](app/swift-host.md) |
| D-10928 | A search filter dims the groups that do not match and drops the panels with none | [crates/interface.md](crates/interface.md) |
| D-10929 | The Preferences window filters its pages, and Command-F and Option-F name the two operators | [crates/interface.md](crates/interface.md) |
| D-10930 | The spreadsheet's pin keeps the part it shows, and lets go of one that has gone | [crates/interface.md](crates/interface.md) |
| D-10931 | Choosing a dataset row is the reference's change_spreadsheet_data_source | [crates/interface.md](crates/interface.md) |
| D-10932 | The Properties editor owns its pin | [crates/interface.md](crates/interface.md) |
| D-10947 | Reloading the history drops the files that have gone | [app/swift-host.md](app/swift-host.md) |
| D-10963 | The node editor's outcome is its own module | [crates/interface.md](crates/interface.md) |
| D-10991 | The XR session state stays in the reference's axes | [crates/interface.md](crates/interface.md) |
| D-10994 | The viewer scale is the navigation scale | [crates/interface.md](crates/interface.md) |
| D-10996 | The viewfinder's actions cycle in the order the lists show | [crates/interface.md](crates/interface.md) |
| D-10997 | Flying does not raise the vignette | [crates/interface.md](crates/interface.md) |
| D-11253 | A property scale row carries the reference's keymap factor, not the property default | [crates/interface.md](crates/interface.md) |
| D-11254 | A device-driven operator's control is its keymap row, not a menu entry | [crates/interface.md](crates/interface.md) |
| D-11255 | The 2D view's space-mouse motion is one typed action over the view rectangle | [crates/interface.md](crates/interface.md) |
| D-11256 | The project's linked libraries reach the interface as their own engine reading | [crates/interface.md](crates/interface.md) |
| D-11257 | A menu caller's control is the keymap row that names the menu | [crates/interface.md](crates/interface.md) |
| D-11258 | A control-click in the UV editor picks the shortest path, not a plain select | [crates/interface.md](crates/interface.md) |
| D-11259 | The Object Solver's inverse is its own pair of constraint reset kinds | [crates/interface.md](crates/interface.md) |
| D-11264 | The link helpers and the zone swap are rows over the node editor's own reading of the tree under the pointer | [crates/interface.md](crates/interface.md) |
| D-11265 | A linked data-block is relocated through the library browser, so Swift holds no table of library directories | [app/swift-host.md](app/swift-host.md) |
| D-11270 | One export answers what the pointer is over, and the host's hover store reads it | [crates/interface.md](crates/interface.md) |
| D-11296 | Jump to Target and Edit Property Value take the subject the host can read | [app/swift-host.md](app/swift-host.md) |
| D-11298 | The Properties editor opens the property field menu on a secondary press, from the field under the pointer | [crates/interface.md](crates/interface.md) |
| D-11299 | An area's corner is the action zone, and it starts the gesture the area menu already starts | [crates/interface.md](crates/interface.md) |
| D-11300 | A click that selects and then expands is one action, merged into one undo step | [crates/interface.md](crates/interface.md) |
| D-11301 | A pointer gesture's control is the command name it sends | [crates/interface.md](crates/interface.md) |
| D-11302 | The space mouse pans the image and UV editors through the image view's own action | [crates/interface.md](crates/interface.md) |
| D-11303 | The translation catalogue rows act on the first installed add-on | [crates/interface.md](crates/interface.md) |
| D-11304 | The graph editor's cursor and channel framing are gestures that write what already exists | [crates/interface.md](crates/interface.md) |
| D-11305 | Click-insert is the insert-at-cursor operation, reached by the click that names the cursor | [crates/interface.md](crates/interface.md) |
| D-11306 | Dragging a gizmo handle is the Transform tool's operator | [crates/interface.md](crates/interface.md) |
| D-11307 | The edge-pan maths is a package, with the action as one caller | [crates/interface.md](crates/interface.md) |
| D-11308 | The NLA editor's view, preview range and duplicate-move are keyboard gestures in the region | [crates/interface.md](crates/interface.md) |
| D-11309 | A node's item list answers the reference's per-family item operators through one consolidated edit | [crates/interface.md](crates/interface.md) |
| D-11310 | Region scaling, quad-view resizing and the Info editor's pick are gestures, not rows, and three screen operators stay unbuilt | [crates/interface.md](crates/interface.md) |
| D-11311 | Two more eyedropper subjects ride the one picker, and the bone eyedropper waits for a bone pick | [crates/interface.md](crates/interface.md) |
| D-11312 | A dropped colour is written through the field under the pointer, and the tree-view drop has no view to drop on | [crates/interface.md](crates/interface.md) |
| D-11313 | The add-on owner ids the workspace operators switch do not exist | [crates/interface.md](crates/interface.md) |
| D-11314 | The Outliner's relocate row reads the active object's linked header | [crates/interface.md](crates/interface.md) |
| D-11315 | A job summary says whether it is a render, so the cancel can name it | [crates/interface.md](crates/interface.md) |
| D-11316 | The translation tools work over two folders, not two checkouts | [crates/interface.md](crates/interface.md) |
| D-11317 | The add-on translation invoke is the host's add-on chooser | [crates/interface.md](crates/interface.md) |
| D-11318 | The hovered control's manual page is the manual's own search until Melyth has its own pages | [crates/interface.md](crates/interface.md) |
| D-11319 | The field under the pointer offers its own eyedropper | [crates/interface.md](crates/interface.md) |
| D-11320 | The editable theme colour model lives in interface-theme and the theme file is read by io | [crates/interface.md](crates/interface.md) |
| D-11321 | Keymap configurations store override maps beside HeldKeymap and load through built_tables | [crates/interface.md](crates/interface.md) |
| D-11322 | Tree and grid views share ItemView in interface-widgets with view and list filter actions | [crates/interface.md](crates/interface.md) |
| D-11323 | Node Wrangler connect, mix and factor operators enter modal gestures in the node editor | [crates/interface.md](crates/interface.md) |
| D-11330 | A viewport operator the Rust region publishes is recorded as a control, not restated as a Swift row | [crates/interface.md](crates/interface.md) |
| D-11331 | The 2D view's five device and timer operators wait for a region event that carries time and a scroller | [crates/interface.md](crates/interface.md) |
| D-11332 | The studio light rows carry the reference's own operator names | [crates/interface.md](crates/interface.md) |
| D-11333 | A preset panel's add row is built from the preset table, so its reference id exists only at run time | [crates/interface.md](crates/interface.md) |
| D-11334 | The bone eyedropper picks from the viewport's element pick, not a second bone pick | [crates/interface.md](crates/interface.md) |
| D-11335 | A help link carries the preset key the reference's menus name, and only the links the menus reach get a preset row | [crates/interface.md](crates/interface.md) |
| D-11336 | Copy Data Path is one action with a root flag, and the path it copies is the one the engine resolves | [crates/interface.md](crates/interface.md) |
| D-11337 | Update Reports Display is the banner's own refresh, not the Info editor's list | [crates/interface.md](crates/interface.md) |
| D-11347 | Edit Source opens the Rust line that draws the control, read from a generated table | [crates/interface.md](crates/interface.md) |
| D-11348 | A two-dimensional view's change is flown, and the three view2d operators are counted where each is really reached | [crates/interface.md](crates/interface.md) |
| D-11349 | Three of #1958's operators belong to the features their own rows already name | [crates/interface.md](crates/interface.md) |
| D-11350 | A drawn control's id is its operator's id and the subject it names, and the registry resolves the longest it knows | [crates/interface.md](crates/interface.md) |
| D-11351 | Replaying a report needs the operator the report does not keep | [crates/interface.md](crates/interface.md) |
| D-11352 | An editor that draws its own header has no planned control list in screen-layout | [crates/interface.md](crates/interface.md) |
| D-11353 | A row that only the Asset Browser leaves unbuilt names its issue by row, not by menu class | [crates/interface.md](crates/interface.md) |
| D-11354 | Viewport Debug is drawn disabled because Melyth has no experimental viewport preference | [crates/interface.md](crates/interface.md) |
| D-11355 | The shell-decisions baseline records the files no scoped run had ever read | [crates/interface.md](crates/interface.md) |
| D-11357 | The app build uses every core, and says what the crates cost | [app/swift-host.md](app/swift-host.md) |
| D-11372 | A point with no entry in a group that exists weighs nothing, and only a missing group names no weight | [crates/interface.md](crates/interface.md) |
| D-11373 | The drawn picture is premultiplied, so reading a pixel straight divides by its alpha | [crates/interface.md](crates/interface.md) |
| D-11374 | A scope point is scaled from the frame to the view once, not divided and then multiplied | [crates/interface.md](crates/interface.md) |
| D-11376 | A pie of choices is read from the property reply the shell already asks for | [app/melyth.md](app/melyth.md) |
| D-11377 | A drawn scroll bar scrolls its region, with the reference's content-over-track ratio | [crates/interface.md](crates/interface.md) |
| D-11378 | An overlapping region fades with the reference's timer, stepped by screen.region_blend | [crates/interface.md](crates/interface.md) |
| D-11379 | Capture review places the viewport's own camera, with no temporary camera object | [crates/interface.md](crates/interface.md) |
| D-11380 | Toggling the VR session stops it, and starting one names the driver it needs | [crates/interface.md](crates/interface.md) |
| D-11381 | Replaying a report repeats the operator the report records | [crates/interface.md](crates/interface.md) |
| D-11382 | Copy Previous Settings reads a version folder beside this version's own | [crates/interface.md](crates/interface.md) |
| D-11392 | The latency harness asks what the machine is doing now, and judges by the usual sample | [tools.md](tools.md) |
| D-11393 | Each configuration owns its bundle, and the watcher drives any of them | [app/swift-host.md](app/swift-host.md) |
| D-11410 | A key press reads one small index per provider, never a rebuilt table | [app/melyth.md](app/melyth.md) |
| D-11411 | The screen surface resizes only when its size changes | [app/melyth.md](app/melyth.md) |
| D-11414 | The whole application is Rust, with no Swift, no C of ours and no connector | [app/melyth.md](app/melyth.md) |
| D-11415 | Operator preparation happens off the event path | [app/melyth.md](app/melyth.md) |
| D-11417 | The design control is written by the components themselves | [app/melyth.md](app/melyth.md) |
| D-11418 | A component composes the reference's controls, it never repaints them | [app/melyth.md](app/melyth.md) |
| D-11419 | The whole window composes in Rust, and its draw is held at 2 ms | [app/melyth.md](app/melyth.md) |
| D-11420 | A region is prepared once and held, never rebuilt to draw it | [app/melyth.md](app/melyth.md) |
| D-11421 | The session holds the window, and the host only carries events to it | [app/melyth.md](app/melyth.md) |
| D-11423 | The window waits for an event and paints only what changed | [app/melyth.md](app/melyth.md) |
| D-11424 | The window is painted when it reaches the screen, and sized from the view it got | [app/melyth.md](app/melyth.md) |
| D-11425 | Both hosts run the same refresh and the same event path | [app/melyth.md](app/melyth.md) |
| D-11426 | A pointer event is converted by the view it lands in | [app/melyth.md](app/melyth.md) |
| D-11427 | The interface layer is see-through so the viewport beneath it shows | [app/melyth.md](app/melyth.md) |
| D-11428 | The host translates keys itself instead of implementing a text input client | [app/melyth.md](app/melyth.md) |
| D-11429 | The workspaces are read from Rust, not parsed back out of JSON | [crates/hosting.md](crates/hosting.md) |
| D-11430 | A pointer event says whether its point is in a window or on the screen | [app/melyth.md](app/melyth.md) |
| D-11432 | The application icon is committed artwork, not a program that draws it | [app/melyth.md](app/melyth.md) |
| D-11433 | The application activates, owns the menu bar and re-lays out when its window changes size | [app/melyth.md](app/melyth.md) |
| D-11434 | The host drives view navigation and follows the shown workspace | [app/melyth.md](app/melyth.md) |
| D-11435 | A menu's rows are built in Rust from the recorded tables, not by the platform | [crates/interface.md](crates/interface.md) |
| D-11436 | A popup spec is a typed value, never a JSON string | [crates/interface.md](crates/interface.md) |
| D-11438 | A viewport layer follows its area for as long as the area is shown | [app/melyth.md](app/melyth.md) |
| D-11439 | The Rust host answers the interface requests the control socket queues | [crates/control.md](crates/control.md) |
| D-11440 | A viewport header popover opens the hosted region the chrome already builds | [crates/hosting.md](crates/hosting.md) |
| D-11441 | The icon atlas is packed from the popups' drawing as well as the screen's | [app/melyth.md](app/melyth.md) |
| D-11442 | A workspace opens in the mode it is for, in its own viewport | [crates/hosting.md](crates/hosting.md) |
| D-11443 | AppKit's own run loop drives the window's turns | [app/melyth.md](app/melyth.md) |
| D-11444 | A control's id carries the area it is drawn in | [app/melyth.md](app/melyth.md) |
| D-11447 | A scroll reaches the 3D view only when the area passes it through | [app/melyth.md](app/melyth.md) |
| D-11448 | A window shot is the interface over the 3D views rendered off-screen | [app/melyth.md](app/melyth.md) |
| D-11449 | The workspaces are tabs in the top bar | [crates/interface.md](crates/interface.md) |
| D-11451 | Melyth's areas are the sizes the reference lays out | [crates/interface.md](crates/interface.md) |
| D-11452 | A key the focused area passes through runs the keymap | [app/melyth.md](app/melyth.md) |
| D-11453 | A viewport whose area was rebuilt binds again | [app/melyth.md](app/melyth.md) |
| D-11454 | A pressed binding names the operator Melyth already has | [crates/hosting.md](crates/hosting.md) |
| D-11456 | A mode is set whether or not a view is bound | [crates/hosting.md](crates/hosting.md) |
| D-11457 | The areas sit where the reference's margins put them | [crates/interface.md](crates/interface.md) |
| D-11458 | The second outliner has a share of its own | [crates/interface.md](crates/interface.md) |
| D-11459 | A workspace cycles in the order of its tab | [app/melyth.md](app/melyth.md) |
| D-11460 | A layer change is shown at once, never animated | [app/melyth.md](app/melyth.md) |
| D-11461 | An empty popup stack counts as painted | [app/melyth.md](app/melyth.md) |
| D-11463 | A viewport layer is never hidden while it moves | [app/melyth.md](app/melyth.md) |
| D-11464 | An injected wheel notch is the points AppKit delivers | [app/melyth.md](app/melyth.md) |
| D-11466 | Only the views on screen are drawn | [app/melyth.md](app/melyth.md) |
| D-11467 | A view that cannot present does no work | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-11468 | A command from the control socket tags the view it changed | [app/melyth.md](app/melyth.md) |
| D-11469 | The interface wanting frames does not redraw the 3D view | [app/melyth.md](app/melyth.md) |
| D-11470 | The state colours are the reference's wcol_state bytes, not a second palette | [crates/interface.md](crates/interface.md) |
| D-11471 | The menu shadow is the reference's own width and strength | [crates/interface.md](crates/interface.md) |
| D-11472 | The unreadable fallbacks are exact, not approximations of the reference | [crates/interface.md](crates/interface.md) |
| D-11473 | The reference's bytes are pinned as a table, not sampled | [crates/interface.md](crates/interface.md) |
| D-11480 | A popover hangs half a widget unit clear of its button, to leave room for its arrow | [crates/interface.md](crates/interface.md) |
| D-11481 | The open direction is decided against the whole window, not the margin-inset area | [crates/interface.md](crates/interface.md) |
| D-11482 | A submenu overlaps its row by a point and clears its top edge by one menu padding | [crates/interface.md](crates/interface.md) |
| D-11483 | A block within half a widget unit of its button's width is trimmed to it | [crates/interface.md](crates/interface.md) |
| D-11484 | A menu with no owning button is at least nine widget units wide | [crates/interface.md](crates/interface.md) |
| D-11485 | A popup's region leaves UI_POPUP_MARGIN on three sides and UI_POPUP_MENU_TOP on top | [crates/interface.md](crates/interface.md) |
| D-11486 | A tooltip that avoids its control clamps against the full text padding | [crates/interface.md](crates/interface.md) |
| D-11490 | Redraws are counted as they are asked for, not as they stand | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-11491 | The debug build names every section on screen | [crates/interface.md](crates/interface.md) |
| D-11492 | A section label carries its number alone | [crates/interface.md](crates/interface.md) |
| D-11493 | The debug build steps through the sections one at a time | [crates/interface.md](crates/interface.md) |
| D-11494 | Controls with no container of their own form the area's bar section | [crates/interface.md](crates/interface.md) |
| D-11495 | A scroll re-places the panels without rebuilding their layout | [crates/interface.md](crates/interface.md) |
| D-11496 | The host binary installs the counted allocator | [crates/interface.md](crates/interface.md) |
| D-11497 | Keys go to the area under the pointer, not the area last pressed | [crates/interface.md](crates/interface.md) |
| D-11498 | The screen activates a tool; nothing is left to a host that does not handle it | [crates/interface.md](crates/interface.md) |
| D-11499 | The keymap reads the key name the window delivers | [crates/interface.md](crates/interface.md) |
| D-11500 | The Outliner header scrolls sideways when it is wider than its strip | [crates/interface.md](crates/interface.md) |
| D-11501 | The Timeline header scrolls sideways when it is wider than its strip | [crates/interface.md](crates/interface.md) |
| D-11502 | The top bar's workspace run scrolls under the wheel and the right-hand group stays put | [crates/interface.md](crates/interface.md) |
| D-11503 | The Properties tab rail scrolls vertically, hit targets and all | [crates/interface.md](crates/interface.md) |
| D-11510 | A menu column is its widest row's drawn text plus the block's bounds, nothing else | [crates/interface.md](crates/interface.md) |
| D-11511 | A menu's minimum width follows its button's width only when that button shows text | [crates/interface.md](crates/interface.md) |
| D-11512 | A popup is cut at the window's margins vertically and shifted horizontally | [crates/interface.md](crates/interface.md) |
| D-11513 | A submenu arrow sits against the menu item's own padded edge | [crates/interface.md](crates/interface.md) |
| D-11514 | A clipped menu's arrows are draw_icon_tri's six-point triangles at the block's edges | [crates/interface.md](crates/interface.md) |
| D-11515 | A popover paints the arrow that points back at its button, and rounds all four corners | [crates/interface.md](crates/interface.md) |
| D-11516 | The ID browse button and the browsers' choice menus draw the chevron pair, not a disclosure icon | [crates/interface.md](crates/interface.md) |
| D-11530 | The light preset is read whole, not dressed onto the dark theme's chrome and state | [crates/interface.md](crates/interface.md) |
| D-11531 | A widget's shade is the reference's byte offset, and counts only when the block is shaded | [crates/interface.md](crates/interface.md) |
| D-11532 | The five remaining widget blocks and the two region blocks are modelled, not substituted | [crates/interface.md](crates/interface.md) |
| D-11533 | A scroller's slider is wcol_scroll, drawn at the block's own roundness | [crates/interface.md](crates/interface.md) |
| D-11534 | The Properties tab rail is drawn from wcol_tab, through the one widget-state resolver | [crates/interface.md](crates/interface.md) |
| D-11535 | A toolbar tool button is wcol_toolbar_item, not wcol_tool | [crates/interface.md](crates/interface.md) |
| D-11536 | A header is cleared with its own editor's header colour, and carries no rule under it | [crates/interface.md](crates/interface.md) |
| D-11537 | The top bar is a header-sized global area, not 1.3 widget units | [crates/interface.md](crates/interface.md) |
| D-11538 | A label's measured width is truncated, as the reference's BLF_width is | [crates/interface.md](crates/interface.md) |
| D-11540 | A tooltip carries the control's own name, not one crammed string | [crates/interface.md](crates/interface.md) |
| D-11541 | The quick tooltip is for a control that draws no text | [crates/interface.md](crates/interface.md) |
| D-11542 | A key press or a view change clears the tooltip | [crates/interface.md](crates/interface.md) |
| D-11543 | A tooltip's words are the reference's own, read from the recorded operators | [crates/interface.md](crates/interface.md) |
| D-11544 | The guide overlay is gone; a control says what the reference says and nothing more | [crates/interface.md](crates/interface.md) |
| D-11545 | A tool's tooltip carries the reference's own Shortcut and Shortcut Cycle lines | [crates/interface.md](crates/interface.md) |
| D-11546 | The pointer reaches the keymap the way the keyboard does | [crates/interface.md](crates/interface.md) |
| D-11547 | An operator no region handles is run by the app, not reported | [crates/interface.md](crates/interface.md) |
| D-11548 | A header is one component that owns its own scrolling, not a habit each area repeats | [crates/interface.md](crates/interface.md) |
| D-11549 | One scrolling strip, not three spellings of it | [crates/interface.md](crates/interface.md) |
| D-11550 | The properties pin sits in the header until the data-block row arrives | [crates/interface.md](crates/interface.md) |
| D-11551 | The status bar and the workspace sidebar scroll like every other strip | [crates/interface.md](crates/interface.md) |
| D-11554 | The control path returns typed outcomes; JSON is only for the C boundary | [crates/interface.md](crates/interface.md) |
| D-11555 | A property edit builds its action; only name-indexed buttons still decode | [crates/interface.md](crates/interface.md) |
| D-11556 | Name-indexed buttons build their actions; the chrome's own glue too | [crates/interface.md](crates/interface.md) |
| D-11557 | The file browser's display and filter popovers draw the chevron pair, and a clipped menu hides only the rows wholly under its arrows | [crates/interface.md](crates/interface.md) |
| D-11558 | A pointer event redraws only the 3D viewports it reached | [crates/interface.md](crates/interface.md) |
| D-11559 | A grouped tool draws the reference's hold-action triangle, not an icon | [crates/interface.md](crates/interface.md) |
| D-11560 | The tool-group menu's doubled rows are decided once, beside the menu's own prefix | [crates/interface.md](crates/interface.md) |
| D-11561 | The typed outcome carries the cursor, and the host sets it | [crates/interface.md](crates/interface.md) |
| D-11562 | The host carries a drag, and the target under the pointer draws the accent | [crates/interface.md](crates/interface.md) |
| D-11563 | The brush shelf is docked from the engine's paint mode, with one shelf-spec builder | [crates/interface.md](crates/interface.md) |
| D-11564 | The splash is a popup over the window, not a window of its own | [crates/interface.md](crates/interface.md) |
| D-11565 | A second window is a panel screen the session drives, and Preferences is the first of them | [crates/interface.md](crates/interface.md) |
| D-11566 | The text caret blinks, which the reference's does not, and its colour has one owner | [crates/interface.md](crates/interface.md) |
| D-11567 | An operator a region leaves over reaches the app table | [crates/interface.md](crates/interface.md) |
| D-11568 | The Rust host steps region blends | [crates/interface.md](crates/interface.md) |
| D-11569 | Operator reach is swept and written down, and an area no longer swallows an id it cannot run | [crates/interface.md](crates/interface.md) |
| D-11570 | The operator sweep reads what Melyth draws and registers, never what was scraped out of Swift | [crates/interface.md](crates/interface.md) |
| D-11571 | A choices row, a control id and an argument variant each reach an operator, and the sweep counts them apart | [crates/interface.md](crates/interface.md) |
| D-11572 | A shortcut reaches an operator only where a key press runs it, and the keymap's bound ids are swept too | [crates/interface.md](crates/interface.md) |
| D-11573 | A gizmo adjusts the last operation by typed field, never by name | [crates/interface.md](crates/interface.md) |
| D-11574 | The viewport chrome names a control with a typed command, never with an encoded action | [crates/interface.md](crates/interface.md) |
| D-11575 | The pose panel's iTASC state is read typed, and the request that carried it is gone | [crates/interface.md](crates/interface.md) |
| D-11576 | An event that reached no viewport tags no viewport | [crates/interface.md](crates/interface.md) |
| D-11577 | A panel window hides its area's editor-switcher header | [crates/interface.md](crates/interface.md) |
| D-11578 | Only the scene camera fills its up triangle | [crates/interface.md](crates/interface.md) |
| D-11579 | A quick tip keeps the tip; only the shortcut and the Python line are the detail | [crates/interface.md](crates/interface.md) |
| D-11580 | A popup taller than the window is cut at the margins, not slid up | [crates/interface.md](crates/interface.md) |
| D-11581 | A text-editing binding is not a key the Preview swallows | [crates/interface.md](crates/interface.md) |
| D-11582 | The browser scrolls the active entry into view once it knows its own size | [crates/interface.md](crates/interface.md) |
| D-11583 | An asset browser always has its filter bar, and the bar is disabled while the library is not there | [crates/interface.md](crates/interface.md) |
| D-11584 | Inside a library file the data-block filter decides, not the file-kind filter | [crates/interface.md](crates/interface.md) |
| D-11585 | A texture node's property and input actions are sent the value key they declare | [crates/interface.md](crates/interface.md) |
| D-11586 | A remembered transform carries its typed action, so it can be adjusted | [crates/interface.md](crates/interface.md) |
| D-11587 | A bound toggle flips its own setting, so the key does not have to know the value | [crates/interface.md](crates/interface.md) |
| D-11588 | A serialised object's field order is not a claim a test may make | [crates/interface.md](crates/interface.md) |
| D-11589 | An action's area is one of the names the registry lists, and the interface's name is ui | [crates/interface.md](crates/interface.md) |
| D-11590 | A shell row that waits on another stage says so in the arrivals table | [crates/interface.md](crates/interface.md) |
| D-11591 | The Keymap preferences no longer wait on a later stage, so the test that pinned the wait goes | [crates/interface.md](crates/interface.md) |
| D-11592 | The active tool tells every view which gizmo to show, and the tool decides its own modes | [crates/interface.md](crates/interface.md) |
| D-11593 | A view's own frame is the screenshot, not a second renderer built beside it | [crates/interface.md](crates/interface.md) |
| D-11594 | Every view takes the window's scale when it is bound and when the scale changes | [crates/interface.md](crates/interface.md) |
| D-11595 | The Edit Mode tool names its own gizmo, and the kind lives beside the object one | [crates/interface.md](crates/interface.md) |
| D-11596 | A viewport layer belongs to one workspace's area, not to an area number | [crates/interface.md](crates/interface.md) |
| D-11597 | The host routes the gizmo press, drag, release and hover | [crates/interface.md](crates/interface.md) |
| D-11598 | Routes B, C, D, E and F complete the Rust host's view-operator and modal dispatch | [crates/interface.md](crates/interface.md) |
| D-11599 | The Rust host persists user state in melyth-io and drives NSOpenPanel from typed requests | [crates/interface.md](crates/interface.md) |
| D-11600 | Adjust Last Operation keeps reflective field access as the reference does | [crates/interface.md](crates/interface.md) |
| D-11703 | `twin_start`, `twin_digest` and `twin_show_editor`: what the twin harness asks the host | [app/melyth.md](app/melyth.md) |
| D-11704 | melyth-app depends on melyth-engine-jobs-core and melyth-interface-viewport-chrome for the digest | [app/melyth.md](app/melyth.md) |
| D-11706 | An area split lands on a whole device pixel, measured from the side the reference measures from | [crates/interface.md](crates/interface.md) |
| D-11707 | The AI client count, the memory figure and the statistics are hidden until the interface matches the reference | [app/melyth.md](app/melyth.md) |
| D-11708 | A menu button's arrow is the reference's chevron, drawn by its widget shader's rule | [crates/interface-draw.md](crates/interface-draw.md) |
| D-11710 | The scene field carries the workspace pin, and a disabled button fades as a whole | [crates/interface.md](crates/interface.md) |
| D-11711 | Status bar hints are spaced by the reference's labels and separators, on its own back colour | [crates/interface.md](crates/interface.md) |
| D-11720 | A workspace's 3D-view tool is kept per context mode and is the mode's default until one is chosen | [crates/interface.md](crates/interface.md) |
| D-11721 | A new or opened project starts with the workspaces' default tools | [crates/interface.md](crates/interface.md) |
| D-11722 | Font Edit Mode's toolbar is the reference's: Select Text and Cursor, then the annotation tools and Measure | [crates/interface.md](crates/interface.md) |
| D-11724 | A twin case starts where its set-up ends: no operator registered, nothing unsaved | [app/melyth.md](app/melyth.md) |
| D-11725 | The pointer code of the interface session lives in one module per concern | [app/melyth.md](app/melyth.md) |
| D-11726 | Box and lasso select are a gesture begun at the press and applied once on release | [crates/interface.md](crates/interface.md) |
| D-11727 | The debug build draws no section outlines | [app/melyth.md](app/melyth.md) |
| D-11728 | Every keymap variant of `view3d.select` reads its mode from its own words | [crates/interface.md](crates/interface.md) |
| D-11750 | Interface glyph pixels are FreeType 2.13.3's light autohinter and smooth renderer, rewritten in Rust | [crates/interface.md](crates/interface.md) |
| D-11751 | The interface font is Inter's variable font at the optical size of its pixel size | [crates/interface.md](crates/interface.md) |
| D-11752 | Text is placed with the reference's 26.6 pen, hinting deltas and whole-pixel rounding | [crates/interface.md](crates/interface.md) |
| D-11760 | The font loader is FreeType's unscaled TrueType path, function by function | [crates/interface.md](crates/interface.md) |
| D-11761 | The cmap and the table directory are read through ttf-parser, nothing with arithmetic | [crates/interface.md](crates/interface.md) |
| D-11762 | Variations are FreeType's avar normalisation, gvar deltas with IUP, HVAR and MVAR | [crates/interface.md](crates/interface.md) |
| D-11766 | The smooth rasteriser is ftgrays as compiled on arm64 | [crates/interface.md](crates/interface.md) |
| D-11767 | Overlapping outlines take FreeType's 4× oversampling path, wrap included | [crates/interface.md](crates/interface.md) |
| D-11768 | The bitmap box is ft_glyphslot_preset_bitmap's, and the renderer shifts the outline itself | [crates/interface.md](crates/interface.md) |
| D-11770 | The light autohinter follows the reference's FreeType without HarfBuzz, fallback style hani | [crates/interface.md](crates/interface.md) |
| D-11771 | Only light mode is ported | [crates/interface.md](crates/interface.md) |
| D-11772 | One autohinter per set of variation coordinates, re-scaled per size as FreeType does | [crates/interface.md](crates/interface.md) |
| D-11773 | Autohinter defects kept for bit-exactness | [crates/interface.md](crates/interface.md) |
| D-11774 | The Latin and CJK writing systems share segments, widths and blue alignment | [crates/interface.md](crates/interface.md) |
| D-11775 | A new size's autohinter starts from the face's style coverage, computed once | [crates/interface.md](crates/interface.md) |
| D-11776 | Bar icons are centred on whole pixels, not whole points | [crates/interface.md](crates/interface.md) |
| D-11780 | A window's title bar is the colour of the header it opens on | [crates/interface.md](crates/interface.md) |
| D-11781 | A frame ruler's label gap is measured from three-decimal labels plus six pixels | [crates/interface.md](crates/interface.md) |
| D-11782 | The outliner reserves its mode column whenever the filter shows it, two pixels below the header | [crates/interface.md](crates/interface.md) |
| D-11783 | Every editor's pointer hints come from the keymaps its main region registers | [crates/interface.md](crates/interface.md) |
| D-11784 | A label with no icon insets its text by one pixel, not the text padding | [crates/interface.md](crates/interface.md) |
| D-11785 | The Properties context row is a header-less panel's row, with the pin at its right | [crates/interface.md](crates/interface.md) |
| D-11786 | A row splits its first labelled property, as the property-split row hack does | [crates/interface.md](crates/interface.md) |
| D-11787 | The rotation mode row is Mode, its menu and a blank, with the decorator after | [crates/interface.md](crates/interface.md) |
| D-11788 | The timeline's playback and settings popovers open, and its toggles take the reference's icons | [crates/interface.md](crates/interface.md) |
| D-11789 | A short timeline draws the playhead box without its stalk or tip | [crates/interface.md](crates/interface.md) |
| D-11790 | The outliner highlights the scene's selection only once it has changed since load | [crates/interface.md](crates/interface.md) |
| D-11791 | A 3D view mode leaves out every keymap gated on another mode | [crates/interface.md](crates/interface.md) |
| D-11792 | A key press passes over a binding whose operator does not poll | [crates/interface.md](crates/interface.md) |
| D-11793 | A tool setting's context toggle key is one registered, undoable step | [crates/interface.md](crates/interface.md) |
| D-11794 | Hide and the subdivision levels run from their keymap rows | [crates/interface.md](crates/interface.md) |
| D-11796 | A numpad key keeps its numeric-pad identity from the window to the keymap | [crates/interface.md](crates/interface.md) |
| D-11797 | The live mode keymaps follow the active object's type, Grease Pencil modes included | [crates/interface.md](crates/interface.md) |
| D-11798 | Frames and User Interface are region keymaps, and User Interface answers only over a control | [crates/interface.md](crates/interface.md) |
| D-11799 | The hovered animation editor brings its own keymaps, and View2D operators do not poll over a 3D view | [crates/interface.md](crates/interface.md) |
| D-11801 | Select More and Select Less do not take their key when they would change nothing | [crates/interface.md](crates/interface.md) |
| D-11802 | An operator is logged when it registers or pushes its own undo step, not a grouped one | [crates/interface.md](crates/interface.md) |
| D-11803 | A cancelled run takes its key and runs nothing; only a failing poll passes the key on | [crates/interface.md](crates/interface.md) |
| D-11804 | The window's delete is Backspace, forward_delete is Delete and enter is the keypad's Enter | [crates/interface.md](crates/interface.md) |
| D-11805 | Numpad orbit and roll turn by the reference's 15-degree Rotation Angle | [crates/interface.md](crates/interface.md) |
| D-11807 | Detail Flood Fill polls only with dynamic topology and a constant or manual detail | [crates/interface.md](crates/interface.md) |
| D-11808 | A key row is cancelled when the reference's operator would find nothing to act on | [crates/interface.md](crates/interface.md) |
| D-11809 | The animation editors' select, hide, NLA and bake keys build the reference's operators | [crates/interface.md](crates/interface.md) |
| D-11810 | Grease Pencil Edit Mode keys build the reference's operators, and interpolation needs keys on both sides | [crates/interface.md](crates/interface.md) |
| D-11811 | Outliner, 3D View and console keys that found no action are wired, and collection number keys cancel past the last collection | [crates/interface.md](crates/interface.md) |
| D-11812 | Shift Z and Numpad 5 toggle the view's shading and projection, and Ctrl Alt B clears the view's own border | [crates/interface.md](crates/interface.md) |
| D-11813 | The paint-mask toggles reach the active mesh, not the tool settings | [crates/interface.md](crates/interface.md) |
| D-11814 | An orthographic view's region matrix is centred on its pivot, not on the eye | [crates/interface.md](crates/interface.md) |
| D-11815 | Plain Outliner walks, Delete without confirmation and Delete All Frames have rows | [crates/interface.md](crates/interface.md) |
| D-11816 | Local View and the view's Clear Render Region are typed actions the view table records | [crates/interface.md](crates/interface.md) |
| D-11817 | The Properties tab the twin digest reports is the tab the editor shows | [crates/interface.md](crates/interface.md) |
| D-11818 | Ctrl Shift T triangulates with fixed quads and clipped n-gons | [crates/interface.md](crates/interface.md) |
| D-11819 | Text Delete is cancelled where the reference finds no character to delete | [crates/interface.md](crates/interface.md) |
| D-11901 | One generic component per kind of region, used by every editor | [crates/interface.md](crates/interface.md) |
| D-11905 | The region frame comes first, then the toolbar region, then the tabbed sidebar | [crates/interface.md](crates/interface.md) |
| D-11906 | Icons are rasterised the way the reference rasterises them | [crates/interface.md](crates/interface.md) |
| D-11908 | Every editor's regions are placed, resized and hidden by one region frame, ported from the reference's area code | [crates/interface.md](crates/interface.md) |
| D-11909 | The region frame does not reuse screen-layout's region drag | [crates/interface.md](crates/interface.md) |
| D-11910 | Each editor's regions are one table of frames, in the reference's order | [crates/interface.md](crates/interface.md) |
| D-11913 | The toolbar's arrangement follows its width, and each workspace opens it at the reference's width | [crates/interface.md](crates/interface.md) |
| D-11915 | Every editor lists the reference's regions from the start, hidden or shown as each workspace opens them | [crates/interface.md](crates/interface.md) |
| D-11916 | A press the screen takes never also starts the viewport's tool | [crates/interface.md](crates/interface.md) |
| D-11932 | The area header's height is screen geometry, not theme | [crates/interface.md](crates/interface.md) |
| D-11935 | The theme parses its own XML; io only reads the file | [crates/interface.md](crates/interface.md) |
| D-11936 | Interface state the session changes is applied at the seam, in interface-app-windows | [crates/interface.md](crates/interface.md) |
| D-11962 | The interface is one retained tree per window, and a change redoes only its blast radius | [crates/interface.md](crates/interface.md) |
| D-11963 | A component is the existing control painter, callable for one widget and held in the retained tree | [crates/interface.md](crates/interface.md) |
| D-11964 | A region keeps its own surface and its widgets' instances, and a frame redraws only the damage | [crates/interface.md](crates/interface.md) |
| D-11969 | Each part is built to a record of the reference's finished interface, taken in the running app | [crates/interface.md](crates/interface.md) |
| D-11970 | The 130 MB, 1 ms and 2 ms budgets are split into one slice per transition part | [crates/interface.md](crates/interface.md) |
| D-11971 | The Swift host is deleted; the apps are Melyth's own and the connected reference app | [app/swift-host.md](app/swift-host.md) |
| D-11972 | Melyth owns the top bar and status bar areas: the reference stops drawing them and Melyth draws each in a Metal layer of its own over the window | [crates/interface.md](crates/interface.md) |
| D-11973 | Events inside a Melyth area go to Melyth before the reference's area handlers, and a bar runs the reference's operators by name | [crates/interface.md](crates/interface.md) |
| D-11974 | Undo stays the reference's history until Melyth owns object creation; Melyth follows every step | [crates/interface.md](crates/interface.md) |
| D-11975 | The tooling stops reading Swift; what only the Swift host drew arrives with #2241 | [app/swift-host.md](app/swift-host.md) |
| D-11976 | The bars' look rules are measured from the interface record and the reference's own pixels, never fitted to a test | [crates/interface.md](crates/interface.md) |
| D-11977 | The connected app loads Melyth's engine as a dynamic library, so a change to Melyth relinks only the library | [crates/interface.md](crates/interface.md) |
| D-11978 | Opening a .melyth opens the .blend saved beside it and loads Melyth's copy, and the layout check records the undo steps an interactive call would | [crates/interface.md](crates/interface.md) |
| D-11979 | The connected app is named Melyth, with Melyth's icon and bundle identifier | [crates/interface.md](crates/interface.md) |
| D-12135 | interface-app-windows answers its own error, not the engine's | [crates/interface.md](crates/interface.md) |
| D-12204 | A region is kept as an `InterfaceTree` of its placed pieces, and a value change repaints only the pieces that read it | [crates/interface.md](crates/interface.md) |
| D-12206 | App windows, preferences pages and options windows are tables read by one form loader | [crates/interface.md](crates/interface.md) |
| D-12207 | The header panel table is generated from the recording, and the view and tool settings answer to the reference's names | [crates/interface.md](crates/interface.md) |
| D-12208 | The sidebar table is generated with its layout, and the orientation, gizmo, shading and sculpt snapping popovers are drawn from the header table | [crates/interface.md](crates/interface.md) |
| D-12209 | Recorded enum choices, Tool Options and the 3D sidebar's tabs are drawn from tables | [crates/interface.md](crates/interface.md) |
| D-12220 | C exports that only the deleted Swift host called, and that carried JSON, are removed | [crates/hosting.md](crates/hosting.md) |
| D-12225 | The animation and clip editors build typed animation and clip actions | [crates/hosting.md](crates/hosting.md) |
| D-12237 | The layout-nodes baseline is raised to 1,327 for the merge of the control path and the F4 sidebar tables | [crates/interface.md](crates/interface.md) |
| D-12251 | Published data keys reach only the areas that read them; the global interface revision is gone | [crates/interface.md](crates/interface.md) |
| D-12256 | The tracer work has its own gate: a control is done only when every chain is proved by code that runs | [app/melyth.md](app/melyth.md) |
| D-12263 | A press carries a typed operation from where the control is built to where it is dispatched | [crates/interface.md](crates/interface.md) |
| D-12264 | Viewport chrome presses are typed, and the chrome text parser is gone | [crates/interface.md](crates/interface.md) |
| D-12265 | Row operations decode by their family word, once, when a table loads | [crates/interface.md](crates/interface.md) |
| D-12307 | A turn redraws a viewport only when a key a view reads changed, or an event reached it | [app/melyth.md](app/melyth.md) |
| D-12309 | Preferences is its own editor part, and a media editor's kind is typed | [crates/interface.md](crates/interface.md) |
| D-12311 | Each reference space type is its own part, and its modes are a typed enum the part owns | [crates/interface.md](crates/interface.md) |
| D-12313 | The window paints through one retained surface, damage only, and presents nothing when nothing changed | [crates/interface.md](crates/interface.md) |
| D-12316 | A typed press reaches its editor typed; the editor-type menu is a typed press | [crates/interface.md](crates/interface.md) |
| D-12317 | Parts prepare their regions on their own workers; layout measures text without the atlas | [crates/interface.md](crates/interface.md) |
| D-12320 | Every header strip is on the retained tree, one widget per item with its read keys | [crates/interface.md](crates/interface.md) |
| D-12321 | Placed widgets build a tree for any laid-out region; the outliner's rows are on it with the keys each row reads | [crates/interface.md](crates/interface.md) |
| D-12322 | The shared region painters group each hit's drawing into its widget, putting the data browsers and text editors on the tree | [crates/interface.md](crates/interface.md) |
| D-12325 | The spreadsheet and text editor bodies read their owner's keys | [crates/interface.md](crates/interface.md) |
| D-12326 | A published key reaches an area when one of its widgets reads it; the family table is the fallback for unmapped regions | [crates/interface.md](crates/interface.md) |
| D-12327 | The window's turn refreshes its areas only when a key arrived or something asked | [app/melyth.md](app/melyth.md) |
| D-12329 | The window bars, top bar, media editors and reference editor place their widgets on the tree through one placer | [crates/interface.md](crates/interface.md) |
| D-12349 | Every area's widgets sit on one retained tree with the keys they read | [crates/interface.md](crates/interface.md) |
| D-12355 | A published key reaches only the areas whose widgets read it; the refresh by area kind is deleted | [crates/interface.md](crates/interface.md) |
| D-12356 | A 3D view redraws only when a key it reads changes, its layer moves, or it is the view being worked in | [crates/interface.md](crates/interface.md) |
| D-12357 | The window and the panel windows paint only through the retained region, one paint group per widget | [crates/interface.md](crates/interface.md) |
| D-12358 | Each editor is a typed part that prepares its drawing on its own worker | [crates/interface.md](crates/interface.md) |
| D-12359 | An editor shows its last finished drawing until its part's worker returns | [crates/interface.md](crates/interface.md) |
| D-12360 | Each editor part's region is its own type behind one `PartRegion` trait; the region enum is gone | [crates/interface.md](crates/interface.md) |
| D-12361 | A part's region is boxed once, when its area is made, by one factory keyed by the screen editor | [crates/interface.md](crates/interface.md) |
| D-12362 | A part reaches its concrete region only through a typed downcast inside its own code | [crates/interface.md](crates/interface.md) |
| D-12363 | The application's per-part code is one host per part, picked by `EditorPart` | [crates/interface.md](crates/interface.md) |
| D-12364 | Node and media editors keep their kind beside their region, and hosts export the one accessor app code uses | [crates/interface.md](crates/interface.md) |
| D-12365 | An editor's header, tool settings strip and popover rows are panel rows, translated once into the header strip | [crates/interface.md](crates/interface.md) |
| D-12366 | A row's operation and a widget's press are one type, `PressedOperation` | [crates/interface.md](crates/interface.md) |
| D-12367 | The properties editor answers a header press by the target's typed action, never its id | [crates/interface.md](crates/interface.md) |
| D-12368 | The viewport's header, tool settings and suggestion strip are bar rows, each press its typed chrome command | [crates/interface.md](crates/interface.md) |
| D-12369 | A press built from a family of ids is a typed operation of that family, never a control-id string | [crates/interface.md](crates/interface.md) |
| D-12370 | The reference editor's sidebar is panel rows drawn by the generic renderer, its presses a typed control | [crates/interface.md](crates/interface.md) |
| D-12371 | Every editor header of the second group is panel rows with typed presses, its popovers opened by their typed press | [crates/interface.md](crates/interface.md) |
| D-12372 | No press is a control-id string: `PressedOperation::Control` is deleted and text is read into a typed operation once, where a table or an edge holds it | [crates/interface.md](crates/interface.md) |
| D-12373 | Every editor places its controls as panel rows through the generic components; a presented row's look carries flat, arrow, pressed, alert and default-action | [crates/interface.md](crates/interface.md) |
| D-12374 | The file browser's display and filter popovers are panel data, and Sort By is a one-column choice grid | [crates/interface.md](crates/interface.md) |
| D-12375 | Region category tabs are one rail of generic tab rows, and the top bar is panel rows | [crates/interface.md](crates/interface.md) |
| D-12376 | The properties rail, context row, toolbar, node body, outliner cells and image editor panels are panel rows | [crates/interface.md](crates/interface.md) |
| D-12377 | A menu choice is typed: rows carry their operation, the image editor's menus are a typed table | [crates/interface.md](crates/interface.md) |
| D-12378 | Shelf picks, popups and hosted popovers are typed; the image editor uses the engine's UV types | [crates/interface.md](crates/interface.md) |
| D-12404 | A part reads the published snapshot on its own worker; the host only queues the read | [crates/interface.md](crates/interface.md) |
| D-12408 | An editor whose builder reads the app's own state reads a copy on the main thread, then builds on its worker | [crates/hosting.md](crates/hosting.md) |
| D-12414 | Test helpers live in the tests that use them | [crates/hosting.md](crates/hosting.md) |
| D-12417 | Surfaces and the background flag are made by the host, never by a test | [app/melyth.md](app/melyth.md) |
| D-12429 | Setting paths and menu keys are parsed once into typed fields | [crates/interface.md](crates/interface.md) |
| D-12433 | A press, a setting path and a form key are parsed once into a typed value | [crates/interface.md](crates/interface.md) |
| D-12540 | The Properties editor's regions are nodes of one part tree, not one tree per panel region | [crates/interface.md](crates/interface.md) |
| D-12541 | Properties panels are recorded one at a time, and only the panels whose layout or top changed | [crates/interface.md](crates/interface.md) |
| D-12542 | The Properties context path is a panel of the window region | [crates/interface.md](crates/interface.md) |
| D-12543 | A Properties widget reads its path's engine keys, and a change set repaints only its readers | [crates/interface.md](crates/interface.md) |
| D-12544 | The Properties host re-reads content only when a change reaches the structure fields | [crates/interface.md](crates/interface.md) |
| D-12545 | The Properties window region no longer reads every field | [crates/interface.md](crates/interface.md) |
| D-12546 | A region's own drawing is a decoration that reads nothing, for every part | [crates/interface.md](crates/interface.md) |
| D-12547 | Properties tabs are a typed enum inside the editor, never matched by string during an event | [crates/interface.md](crates/interface.md) |
| D-12580 | The retained surface keeps its widgets across a resize and presents only on damage or an owed frame | [crates/interface.md](crates/interface.md) |
| D-12581 | A blink, a closed popup or a window shown again repaints only what changed, never the whole screen | [app/melyth.md](app/melyth.md) |
| D-12582 | A turn that moves a viewport layer presents the interface and the viewports in one transaction | [app/melyth.md](app/melyth.md) |
| D-12600 | One retained tree per window, owned by the screen; each area is a subtree of it | [crates/interface.md](crates/interface.md) |
| D-12601 | A part with its own tree is grafted node for node; parts without one keep their derived widgets | [crates/interface.md](crates/interface.md) |
| D-12602 | An area whose shape changed is rebuilt alone; the others keep their node ids and revisions | [crates/interface.md](crates/interface.md) |
| D-12603 | Changed keys reach areas through the window tree's index; region reads through the area reader index | [crates/interface.md](crates/interface.md) |
| D-12604 | A removed subtree frees children before parents, and region slots are reused | [crates/interface.md](crates/interface.md) |
| D-12605 | An area keeps its last widgets while its part prepares | [crates/interface.md](crates/interface.md) |
| D-12606 | Every reference Properties context is a typed tab | [crates/interface.md](crates/interface.md) |
| D-12634 | A panel field's key is numbered past every data field | [crates/interface.md](crates/interface.md) |
| D-12635 | A panel table row's shown column may be the draw condition it was traced with | [crates/interface.md](crates/interface.md) |
| D-12636 | A template the interface draws no widget for yet is shown disabled with the part it arrives in | [crates/interface.md](crates/interface.md) |
| D-12641 | A shown condition's clauses are typed tests | [crates/interface.md](crates/interface.md) |
| D-12644 | A wildcard read of a data field reaches no local owner | [crates/interface.md](crates/interface.md) |
| D-12645 | Reference sidebar and image editor field keys are numbered past every data field | [crates/interface.md](crates/interface.md) |
| D-12646 | The Strip Modifiers tab is named `stripModifier`, as the record names it | [crates/interface.md](crates/interface.md) |
| D-12701 | A popup closed without a choice tells the area that opened it, and a hovered neighbouring menu replaces the open one | [crates/interface.md](crates/interface.md) |
| D-12704 | The host runs the colour and depth eyedroppers as modal sessions: a press starts, a release samples, Escape or the secondary button cancels | [crates/interface.md](crates/interface.md) |
| D-12711 | The viewport and sequencer parts are grafted from section-cut part trees; each drawn run is a widget with its control's reads | [crates/interface.md](crates/interface.md) |
| D-12712 | An area whose part draws a canvas holds a viewport layer node beside its regions | [crates/interface.md](crates/interface.md) |
| D-12719 | View Lock Clear, Lock to Active, Flip MatCap, Active Object as Camera and Camera to View are view operators | [crates/interface.md](crates/interface.md) |
| D-12903 | The clip editor shows its Mask sidebar tab in mask mode | [crates/interface.md](crates/interface.md) |
| D-12904 | Types two modules share live in their own module below both | [crates/interface.md](crates/interface.md) |
| D-12911 | Mask mode draws the reference's header, toolbar and tools; the regions do not change with the mode | [crates/interface.md](crates/interface.md) |
| D-12913 | The image editor's Mask tab shows the reference's panels; what is not built yet is shown with #2300 | [crates/interface.md](crates/interface.md) |
| D-12930 | The Preferences editor is its own part with the reference's four regions | [crates/interface.md](crates/interface.md) |
| D-12931 | The section is the typed `Preferences.active_section` enum, chosen by its option's property press | [crates/interface.md](crates/interface.md) |
| D-12932 | Each section's panels are the drawn table generated from the record, bound to `Preferences.*` paths | [crates/interface.md](crates/interface.md) |
| D-12933 | A preference change is undo-less, reaches only the widgets reading its key, and saving runs `wm.save_userpref` | [crates/interface.md](crates/interface.md) |
| D-12934 | The media editor has no Preferences mode | [crates/interface.md](crates/interface.md) |
| D-12950 | A file-select operator opens the file browser part in its own window, never the system open panel | [crates/interface.md](crates/interface.md) |
| D-12951 | One typed operation per file-select operator, its flags read from the operator's file-select properties | [crates/interface.md](crates/interface.md) |
| D-12952 | Executing the browser runs the same typed action the operator runs, with the operator panel's flags | [crates/interface.md](crates/interface.md) |
| D-12953 | TOOL_PROPS is the file browser's right-hand column in operator mode | [crates/interface.md](crates/interface.md) |
| D-12954 | A file operator pressed from a menu or panel row is a typed browser command | [crates/interface.md](crates/interface.md) |
| D-12955 | file.filenum renumbers the file name as the reference's sequence encoding does | [crates/interface.md](crates/interface.md) |
| D-13301 | A part's preparation checks its cancel flag and gives the glyph metrics it measured back to the window | [crates/interface.md](crates/interface.md) |
| D-13302 | A kept region compares its placement in place and copies only the values that changed | [crates/interface.md](crates/interface.md) |
| D-13304 | The architecture graph program prints the time of each phase, operation and key | [crates/hosting.md](crates/hosting.md) |
| D-13305 | A part's preparation lands by the generation it was asked for, and a paint leaves the window current | [crates/interface.md](crates/interface.md) |
| D-13307 | A panel row is dropped as unrooted only when its owner type has no root | [crates/interface.md](crates/interface.md) |
| D-13308 | A kept region is placed by its layout's revision and repaints the values its owner lists | [crates/interface.md](crates/interface.md) |
| D-13309 | A panel-state clause is prepared once when its condition is parsed, and a condition is shared, not copied | [crates/interface.md](crates/interface.md) |
| D-13310 | The region layout decides which panels stand without evaluating their rows | [crates/interface.md](crates/interface.md) |
| D-13312 | A traced row is edited at the path the Properties editor roots it to | [crates/interface.md](crates/interface.md) |
| D-14806 | Adaptive UI, MeshFlow collapsible history, collaborator presence, 3DFlow away summary, and VoiceOver accessibility | [crates/interface.md](crates/interface.md) |
| D-15000 | The viewport resolves a toolbar tool within the active mode | [crates/interface.md](crates/interface.md) |
| D-15001 | Twin setup selects the sequencer view through its existing operation | [crates/interface.md](crates/interface.md) |
| D-15002 | The sequencer exposes the registered color-tag menu | [crates/interface.md](crates/interface.md) |
| D-15100 | Text, Console and Info graft their own retained region trees | [crates/interface.md](crates/interface.md) |
| D-15101 | File Browser and Spreadsheet graft their prepared sections | [crates/interface.md](crates/interface.md) |
| D-15102 | The Node Editor grafts its canvas, header and sidebar from its part | [crates/interface.md](crates/interface.md) |
| D-15103 | The File Browser options toggle acts on the TOOL_PROPS frame | [crates/interface.md](crates/interface.md) |
| D-16000 | Properties builds rows once per layout and reuses the rail search across tab switches | [crates/interface.md](crates/interface.md) |
| D-16020 | An atlas prepares its thread's glyph renderer when it is built, not at the first measure | [crates/interface.md](crates/interface.md) |
| D-16021 | The autohinter's per-size style analysis stays deferred: priming it once would share metrics across optical sizes | [crates/interface.md](crates/interface.md) |
| D-16040 | An array row's shown numbers become the property's own element kind before they are sent | [crates/interface.md](crates/interface.md) |
| D-16041 | The traced row test steps a value inward when its step would leave the property's range | [crates/hosting.md](crates/hosting.md) |
| D-16180 | The architecture graph compares retained observations only for areas reached by a key | [crates/hosting.md](crates/hosting.md) |
| D-16240 | Image and UV editors graft their own retained region trees | [crates/interface.md](crates/interface.md) |
| D-16300 | The NLA and Animation editors graft their retained Window, Channels, Header and UI regions | [crates/interface.md](crates/interface.md) |
| D-16320 | Timeline grafts its retained frame-area and header sections | [crates/interface.md](crates/interface.md) |
| D-16340 | The Outliner grafts its own retained region tree | [crates/interface.md](crates/interface.md) |
| D-16380 | The Top bar grafts its own retained region tree | [crates/interface.md](crates/interface.md) |
| D-16400 | The Status bar owns its retained Window region | [crates/interface.md](crates/interface.md) |
| D-16740 | The Add menu's snapshot slice is mapped; the move waits for a compiler | [crates/interface.md](crates/interface.md) |
| D-16820 | The add-cube edge proofs need an interface-free production JSON-RPC receiver | [crates/control.md](crates/control.md) |
| D-16962 | The glyph atlas prepares the printable glyph metrics of the default text size when it is made | [crates/interface.md](crates/interface.md) |
| D-17140 | The viewport header popovers and sidebar tabs load the panel tables of their own tabs, never of the family name | [crates/interface.md](crates/interface.md) |
| D-17141 | Panel item conditions are reduced against the states a properties editor can be in, not the states of the viewport header popovers | [crates/interface.md](crates/interface.md) |
| D-17142 | The sequencer and the clip editor list a hidden PREVIEW region | [crates/interface.md](crates/interface.md) |
| D-17143 | The `icon` and `node_operator_registration_errors` templates parse and are shown as arriving | [crates/interface.md](crates/interface.md) |
| D-17720 | Sculpt Curves is a chrome mode of hair-curves objects | [crates/interface.md](crates/interface.md) |
| D-17721 | The media editor shows its PREVIEW frame from the view type | [crates/interface.md](crates/interface.md) |
| D-17722 | A part's status advances through one workflow action | [crates/interface.md](crates/interface.md) |
| D-17760 | The Parts list panel reads only the custom-property key of its bound parts | [crates/interface.md](crates/interface.md) |
| D-17761 | ViewportMode has a Sculpt Curves case | [crates/interface.md](crates/interface.md) |
| D-17820 | The tool strip, the drawing pad and the two-suns warning are drawn by the viewport's Hud section from the host-held tool state | [crates/interface.md](crates/interface.md) |
| D-18000 | The tool context, the brush shelf and the docks are read only when a view input moved | [crates/interface.md](crates/interface.md) |
| D-18020 | The timeline and the outliner patch the widgets that read a changed key | [crates/interface.md](crates/interface.md) |
| D-18040 | The node editor, image and text hosts patch the pieces a changed key reaches | [crates/interface.md](crates/interface.md) |
| D-18080 | A layout with changed keys pending lays out the rows' reads again instead of reusing the hit list | [crates/interface.md](crates/interface.md) |
| D-18100 | A write's reply names the object it made as `id`, taken from the first created id | [crates/control.md](crates/control.md) |
| D-18110 | A toolbar member is named by the mode it is shown in | [crates/interface.md](crates/interface.md) |
| D-18120 | The parts list picks the next part for Auto Outline and sets the outline step | [crates/interface.md](crates/interface.md) |
| D-18460 | A tab's panels load from a line index prepared once, and each distinct condition is parsed once | [crates/interface.md](crates/interface.md) |
| D-18461 | The viewport's tool panels are read from the mode's own tool tab, and the Options popover is built with the header popovers | [crates/interface.md](crates/interface.md) |
| D-18480 | The media editors' PREVIEW frame is placed by the view type, as the reference's region polls place it | [crates/interface.md](crates/interface.md) |
| D-18491 | A panel's chain of parents is read from an index prepared once per panel list | [crates/interface.md](crates/interface.md) |
| D-18493 | A twin case's image editor mode is chosen on the area, as the reference's ui_mode is | [app/melyth.md](app/melyth.md) |
| D-18494 | The loft exponent of a lofted part steps from the viewport's L16 strip through one undoable SetLoft | [crates/interface.md](crates/interface.md) |
| D-18700 | Split, Close, Maximize and Back to Previous edit the shown workspace's area tree in the interface, with no undo step | [crates/interface.md](crates/interface.md) |
| D-18701 | A corner drag splits, joins or swaps on release, with the reference's thresholds and modifiers | [crates/interface.md](crates/interface.md) |
| D-18702 | Ctrl and the wheel over the 3D view's sidebar step through its tabs, one notch a tab, without wrapping | [crates/interface.md](crates/interface.md) |
| D-18705 | The status bar shows the running transform's modal hints, and the window facts say when an area is maximized | [app/melyth.md](app/melyth.md) |
| D-18805 | The twin's tool step picks an image editor's mask tool by the reference's idname | [app/melyth.md](app/melyth.md) |
| D-18809 | The Sculpt Curves toolbar lists the reference's five tools in its order with its icons | [crates/interface.md](crates/interface.md) |
| D-18901 | The gap-list rows that only change a view's own state are the interface's, with no engine function | [app/melyth.md](app/melyth.md) |
| D-18902 | Preferences, session files, screenshots and the file browser's own requests are the session's and the edge's, not engine operations | [app/melyth.md](app/melyth.md) |
| D-18903 | Undo History, Redo Last, the repeat operators and Report Replay belong to the history, not to an engine function | [app/melyth.md](app/melyth.md) |
| D-18904 | Clipboard copies, menu dispatchers, text-edit starts, spreadsheet filters and workspaces are interface state | [app/melyth.md](app/melyth.md) |
| D-18905 | The `wm.context_*` operators are property writes the interface turns into the typed property action | [app/melyth.md](app/melyth.md) |
| D-18908 | Replay Recipe replies with its plan's answer, so a dry run says what it would change | [crates/control.md](crates/control.md) |
| D-18911 | A width change keeps the viewport toolbar column's layout, which no width reads | [crates/interface.md](crates/interface.md) |
| D-19005 | A running knife or loop cut shows its modal-map hints in the status bar | [app/melyth.md](app/melyth.md) |
| D-19100 | A view pan steps the reference's 32 by 25 pixels, and a wheel notch pans the way the reference's wheel does | [app/melyth.md](app/melyth.md) |
| D-19101 | The session holds a viewport's middle-button navigation, so injected and real drags navigate alike | [app/melyth.md](app/melyth.md) |
| D-19102 | A wheel notch no region takes runs the reference's wheel row of the live keymaps | [app/melyth.md](app/melyth.md) |
| D-19103 | A key row whose operator the reference opens as an enum menu opens that menu | [crates/interface.md](crates/interface.md) |
| D-19104 | Focus Mode maximizes the area and hides the top bar and status bar until toggled back | [crates/interface.md](crates/interface.md) |
| D-19105 | A running bevel shows its modal-map hints in the status bar | [app/melyth.md](app/melyth.md) |
| D-19207 | Each Status and Top bar run reads the data keys of what it shows | [crates/interface.md](crates/interface.md) |
| D-19300 | The collection menus of Ctrl G list the collections that hold the active object, by name | [crates/interface.md](crates/interface.md) |
| D-19301 | W in the 3D View cycles the select tools the reference's way | [crates/interface.md](crates/interface.md) |
| D-19405 | The view distance through the camera is the free view's | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-19406 | C waits for the circle before it selects | [crates/hosting.md](crates/hosting.md) |
| D-19407 | Shift B waits for the box it zooms to | [crates/hosting.md](crates/hosting.md) |
| D-19507 | Export Rigid Body World has no engine function: the reference never registers it | [app/melyth.md](app/melyth.md) |
| D-20000 | The middle button navigates as the reference's keymap says: no emulation unless asked, Option and the middle button left to their rows | [app/melyth.md](app/melyth.md) |
| D-20001 | The back and forward buttons and a smart zoom run their reference rows, and the twin sends them | [app/melyth.md](app/melyth.md) |
| D-20100 | An animation editor's pointer runs only the rows the reference's handlers and polls let through | [crates/interface.md](crates/interface.md) |
| D-20102 | A double click in the Outliner renames only over the name and only without a modifier key | [crates/interface.md](crates/interface.md) |
| D-20103 | An image.new press from a key row opens the New Image dialog in the Image Editor | [crates/interface.md](crates/interface.md) |
| D-20200 | A node editor with no edited tree starts no tool, click select or link gesture | [crates/interface.md](crates/interface.md) |
| D-20201 | A Shift right press in the Graph Editor is one graph.cursor_set carrying the frame and the cursor value | [crates/interface.md](crates/interface.md) |
| D-20202 | F and Shift F open the UV sculpt tools' radial control in the Image Editor | [crates/interface.md](crates/interface.md) |
| D-20203 | The media keys and the APP key have rows, and the host reads the system's play, previous and next keys | [app/melyth.md](app/melyth.md) |
| D-20300 | A pointer press an operator handled gives no click after it, and only a select that passed through keeps the drag | [app/melyth.md](app/melyth.md) |
| D-20301 | The UV Cursor tool's drag moves the 2D cursor as the area's view state and registers no step | [crates/interface.md](crates/interface.md) |
| D-20303 | A Transform tool drag off its gizmo moves the selection, the drag action's default | [crates/interface.md](crates/interface.md) |
| D-20304 | Ctrl and a right drag in the UV Editor lasso-select, Shift subtracting; the curves point is set only outside Edit Mode | [crates/interface.md](crates/interface.md) |
| D-20305 | A Weight Paint or Vertex Paint press drives the paint stroke along the drag, as a sculpt brush does | [crates/hosting.md](crates/hosting.md) |
| D-20306 | A pointer row whose operator passes the event through hands it to the next matching row | [app/melyth.md](app/melyth.md) |
| D-20400 | The Timeline runs the Dope Sheet's key rows in the Dope Sheet's Timeline mode | [crates/interface.md](crates/interface.md) |
| D-20402 | A Texture Paint press in the 3D View drives the paint stroke along the drag | [crates/hosting.md](crates/hosting.md) |
| D-20404 | The 3D cursor press finishes and passes the press through, so its drag moves the cursor | [app/melyth.md](app/melyth.md) |
| D-20450 | A `prop_search` row is a Search control whose options are the property's live choices | [crates/interface.md](crates/interface.md) |
| D-20451 | A recorded menu row carries its operator as a typed `OperatorId`, resolved when the table is read | [crates/interface.md](crates/interface.md) |
| D-20505 | A press in a Grease Pencil paint mode captures the drag and strokes once at the release | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-20600 | The Graph Editor's View panel and the Dope Sheet's Action tab are built from their generated tables | [crates/interface.md](crates/interface.md) |
| D-20651 | Toggle Style without a text selection flips the next typed style and cancels; Console Execute finishes without an interpreter | [crates/interface.md](crates/interface.md) |
| D-20653 | F and Shift F open a radial control on the active mode's brush size and strength in the 3D View | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-20655 | The Pen and Gradient tools capture their drag, and a captured stroke draws as a preview while it is dragged | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-20656 | An unmodified press in the Timeline's keys click-selects, and a drag from a key moves the keys | [crates/interface.md](crates/interface.md) |
| D-20700 | The node editor's sidebar tabs are built from their generated tables | [crates/interface.md](crates/interface.md) |
| D-20701 | The viewport sidebar's Collections, Stereoscopy, Quad View and Properties panels are their tables' panels | [crates/interface.md](crates/interface.md) |
| D-20750 | The Graph Editor's sidebar draws its F-Curve, Drivers, Modifiers and View tabs, one category at a time | [crates/interface.md](crates/interface.md) |
| D-20751 | New Window, New Main Window and Duplicate Area into New Window open a second OS window with its own retained screen | [crates/interface.md](crates/interface.md) |
| D-20752 | Join and Swap from a menu pick the other area with the pointer, as the reference's modal area operators do | [crates/interface.md](crates/interface.md) |
| D-20753 | The Timeline's Only Show Selected is the scene's switch, edited from the View menu, and the drawn keys and the Timeline-mode filter read it | [crates/interface.md](crates/interface.md) |
| D-20754 | Shift Space and the header's brush selector open the brush asset shelf as a popover built from the docked shelf's panel data | [crates/interface.md](crates/interface.md) |
| D-20800 | The image editor's sidebar is built from its generated tables | [crates/interface.md](crates/interface.md) |
| D-21000 | The control socket and its token file live in io-core; engine-rpc only answers requests | [crates/control.md](crates/control.md) |
| D-21001 | engine-rpc's tests do not link engine-library | [crates/control.md](crates/control.md) |
| D-21005 | The workspace tab menu duplicates, deletes and reorders on the engine's shelf | [crates/interface.md](crates/interface.md) |
| D-21007 | Copy Data Path and Copy Full Data Path run from a property field's menu and reach the system pasteboard | [crates/interface.md](crates/interface.md) |
| D-21009 | After a workspace operation the window shows the workspace the engine entered, copying the source's screen for a duplicate | [crates/interface.md](crates/interface.md) |
| D-21010 | A name, selection or active change patches the node editor's header, references and context path | [crates/interface.md](crates/interface.md) |
| D-21013 | The viewport chrome's and top bar's button menu assigns, changes and removes an operator's shortcut by capturing the next key | [crates/interface.md](crates/interface.md) |
| D-21014 | Hosting names the face-set visibility change through sculpt-paint-core | [crates/hosting.md](crates/hosting.md) |
| D-21606 | A recorded image-editor tool is decoded once where the twin's set-up is read, never by a text lookup in the interface | [app/melyth.md](app/melyth.md) |
| D-21619 | An image editor popover is sized by its own layout, never by a separate estimate | [crates/interface.md](crates/interface.md) |
| D-21620 | A header colour swatch is a colour widget | [crates/interface.md](crates/interface.md) |
| D-21621 | Each panel lays out with the property split its own draw code sets | [crates/interface.md](crates/interface.md) |
| D-21622 | A panel drawn by a template keeps only its template row | [crates/interface.md](crates/interface.md) |
| D-21623 | The L16 tool strip is kept until its buttons, status, origin or states change | [crates/interface.md](crates/interface.md) |
| D-21625 | A section laid out the same again is not adopted again | [crates/interface.md](crates/interface.md) |
| D-21626 | Section reads are borrowed and a changed run's marks are written once | [crates/interface.md](crates/interface.md) |
| D-21627 | The viewport header is three sections: its opening, its fixed group and the rest | [crates/interface.md](crates/interface.md) |
| D-21628 | A change to the viewport guides alone keeps the chrome's snapshot generation | [crates/interface.md](crates/interface.md) |
| D-21629 | The auto-keying popover is dimmed while auto-keying is off, never disabled | [crates/interface.md](crates/interface.md) |
| D-21636 | The top bar and the status bar draw in one header region each | [crates/interface.md](crates/interface.md) |
| D-21640 | One running-jobs template for the status bar and the top bar | [crates/interface.md](crates/interface.md) |
| D-21641 | Every header keeps a Show Menus flag, and its collapsed menu opens the menus it shows | [crates/interface.md](crates/interface.md) |
| D-21642 | Region menus carry their area, and every editor places its header from the area's frames | [crates/interface.md](crates/interface.md) |
| D-21717 | Derive the next reference action from the current project | [crates/interface.md](crates/interface.md) |
| D-21735 | The likely next edit is one strip button, typed from the suggestion to the action | [crates/interface.md](crates/interface.md) |
| D-21736 | Interface pieces with fixed numbers and no caller are deleted, not counted as started | [crates/interface.md](crates/interface.md) |
| D-21777 | Every L16 strip command carries its own tooltip, and the strip shows it wherever the command is placed | [crates/interface.md](crates/interface.md) |
| D-21781 | The cut-out sidebar's Magnetic Lasso toggle traces from the last point to the click | [crates/interface.md](crates/interface.md) |
| D-21782 | Holding ⌥ while placing a pen point puts it on the edge, and Refine is offered once the outline closes | [crates/interface.md](crates/interface.md) |
| D-21903 | Every area-kind question is answered by the kind or by its part | [crates/interface.md](crates/interface.md) |
| D-21904 | A turn visits an area only when a key it reads moved or it asked | [crates/interface.md](crates/interface.md) |
| D-21905 | A window paints only through its retained region | [crates/interface.md](crates/interface.md) |
| D-21906 | Screen geometry lives in the contract crates, not the geometry kernel | [crates/interface.md](crates/interface.md) |
| D-21907 | Data-path quoting is the interface's own | [crates/interface.md](crates/interface.md) |
| D-22000 | The interface side of D-11: What the session owns, and what stays at the C boundary | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22001 | The interface side of D-109: Picking renders one pixel into an id buffer, and each mesh is its own instance | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22002 | The interface side of D-112: The gizmo is screen-sized, sits on the part's pivot, and turns pointer pixels into a placement | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22003 | The interface side of D-121: The outline error on the model is the gap between the two edges, across a band at each view's rim | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22004 | The interface side of D-123: Re-sending the gizmo's mode does not end a drag in progress | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22005 | The interface side of D-141: The solved skeleton is drawn in front of the model, hollow until the checklist measures it | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22006 | The interface side of D-188: The 3D view uses the reference's viewport lens, its factory start view, and orbits all the way round | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22007 | The interface side of D-189: Lights are drawn as constant-size screen markers with a ground line; the camera's up triangle is filled | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22008 | The interface side of D-211: The active object's origin is a rimmed orange dot on top; the 3D view follows the light and dark appearance | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22009 | The interface side of D-226: Lights, cameras and empties are picked by their projected wires, on the CPU | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22010 | The interface side of D-227: Modal transform: one batch per frame about the median origin, in the reference's global axes; cancel drops the step | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22011 | The interface side of D-228: Memory is measured on a release build by a background copy, against target ceilings | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22012 | The interface side of D-242: Meshes are uploaded once per solve and drawn with a placement; moving a part uploads nothing | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22013 | The interface side of D-246: Join waits for the user's drag to end; the parts are drawn meanwhile | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22014 | The interface side of D-252: One renderer per device and colour format, shared by every viewport | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22015 | The interface side of D-303: With Proportional Editing on, every nearby object is in every frame's batch | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22016 | The interface side of D-306: ⇧ right-click finds the surface on the CPU and the cursor is drawn by the interface | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22017 | The interface side of D-315: Snapping is settled per transform: targets gathered once, the base chosen per frame | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22018 | The interface side of D-470: A light is picked anywhere inside its dashed ring and along its ground line, as measured live | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22019 | The interface side of D-493: Local View is a per-view filter the engine reads only while that view is speaking | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22020 | The interface side of D-500: The Move gizmo's view circle and plane squares, laid out as the reference's | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22021 | The interface side of D-540: A gizmo handle drag is the modal transform, started constrained to the handle, confirmed on release | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22022 | The interface side of D-547: The gizmo snaps by the popover too, through the same rules on `Snapping` | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22023 | The interface side of D-575: The 3D view is encoded for Display P3 and tagged so, and every other render stays sRGB | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22024 | The interface side of D-582: An orientation is a set of axes chosen when a transform begins; Local keeps one set per object | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22025 | The interface side of D-590: Duplicate Objects and Duplicate Linked copy the selection and move it, as one step | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22026 | The interface side of D-592: Overlays are per-view flags the scene filling and the floor shader read | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22027 | The interface side of D-630: Tab follows the reference's toggle, and in Edit Mode objects are neither selected nor transformed as objects | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22028 | The interface side of D-655: Switching G, R and S keeps the constraint and the first press, as the reference does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22029 | The interface side of D-685: While a transform runs, selected objects are outlined and drawn in the transform colour | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22030 | The interface side of D-741: During a transform the gizmo shows only the part matching its kind and constraint, built from the transform | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22031 | The interface side of D-776: A gizmo handle grabs on a drag, not a press: a click on it selects what's under it | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22032 | The interface side of D-813: An element is picked on the CPU, as the reference's solid-shading pick measured: 75 points by Manhattan distance, hidden elements skipped, a face only under the pointer | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22033 | The interface side of D-845: ⌘-click selects by origin: the nearest origin within 100 pt, cycling past the active object | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22034 | The interface side of D-865: ⌥-click opens the Select Menu: every object under the pointer, nearest first, from a CPU pick | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22035 | The interface side of D-900: Gizmo handles rest at alpha 0.6 and the one under the pointer shows at 1.0; the trackball shows a faint disc only while hovered | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22036 | The interface side of D-911: A view picks a camera, light or empty only while it draws its extras | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22037 | The interface side of D-917: Face Orientation blends the reference's back-face red over the shading, in scene-linear colour | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22038 | The interface side of D-919: Dragging the 3D cursor is a move of the cursor: the modal transform with the cursor as its only target | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22039 | The interface side of D-993: The overlay's lines and fills are written into buffers a view keeps | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22040 | The interface side of D-995: Wireframe is one shared edge buffer per mesh, filtered and coloured in the vertex shader as the reference measures | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22041 | The interface side of D-1066: Melyth ▸ System holds the reference's system tools | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22042 | The interface side of D-1094: Tool settings are the project's, as the reference keeps them in the scene | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22043 | The interface side of D-1100: HDR displays: PQ and HLG on a half-float surface while one is chosen, and views matched by name | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22044 | The interface side of D-1106: Off-screen frames reuse the window's renderer, read back as RGBA, and free their targets at once | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22045 | The interface side of D-1169: Redraw Timer submits without waiting, run_operator returns reports, and scripted input draws what a hidden window would | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22046 | The interface side of D-1200: An orbit that starts upside down turns the other way round | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22047 | The interface side of D-1202: Orbit and zoom are gestures that follow the Navigation preferences | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22048 | The interface side of D-1204: View steps, framing, Zoom Region and View Lock | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22049 | The interface side of D-1205: Camera view looks through the scene camera with the reference's framing | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22050 | The interface side of D-1213: Walk and Fly are the reference's navigation, as pure state machines driven from the view | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22051 | The interface side of D-1214: A 3D mouse navigates as the reference's four NDOF operators, through the installed 3Dconnexion driver | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22053 | The interface side of D-1234: An orthographic axis view draws the grid in its own plane; Subdivisions divides it without units | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22054 | The interface side of D-1251: Look at Surface aims by the surface the pointer is over, from the start each frame | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22055 | The interface side of D-1252: To Sphere, Shear, Bend and Push/Pull are modal kinds whose motion is worked out per point | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22056 | The interface side of D-1254: Typed values during a transform are the reference's numeric input: a value per component, a cursor, and expressions | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22057 | The interface side of D-1259: Cursor to Grid and Selection to Grid take the view's grid step as an argument | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22058 | The interface side of D-1267: Holding ⌥ unclamps Bend, as the reference's alternate-transform flag does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22059 | The interface side of D-1270: ⇧Tab during a transform switches Snap without an undo step | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22060 | The interface side of D-1295: Auto Merge & Split is the reference's intersection pass, with brute-force overlap in place of its tree | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22061 | The interface side of D-1321: Rip ports the reference's invoke, measuring in the view's pixels and walking corners for loops | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22062 | The interface side of D-1326: The interactive knife is a view's modal, drawn on a tool layer, driven by the reference's modal map | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22063 | The interface side of D-1331: Offset Edge Slide is the reference's zero-width offset followed by a one-sided Edge Slide | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22064 | The interface side of D-1351: A turn keeps counting past half a circle, and the Rotation field winds on with it | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22065 | The interface side of D-1406: Point to Target and Rotate Normals capture the corners when they start | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22066 | The interface side of D-1471: The Mesh Edit Mode overlays are per-view settings beside the others, drawn as the reference's edit-mesh shaders decide | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22067 | The interface side of D-1563: The Bevel and Inset tools start their modals from the tool's settings | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22068 | The interface side of D-1564: The Loop Cut tool's preview is kept per view and rebuilt when the mesh or the cuts change | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22069 | The interface side of D-1565: Bisect's plane passes through the eye and both ends of the line, as the reference's does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22070 | The interface side of D-1607: Frame Selected fits the selection's box as the reference's view3d_from_minmax does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22071 | The interface side of D-1651: Frame All fits every shown object as the reference's view_all does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22072 | The interface side of D-1660: The Add Cube tool group places a primitive in two steps, ported from the reference's placement modal | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22073 | The interface side of D-1666: Poly Build highlights the element nearest the pointer ray as the reference's preselect gizmo does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22074 | The interface side of D-1685: Edit Mode tool gizmos are the reference's gizmo shapes, drawn and hit in the session | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22075 | The interface side of D-1790: Fresnel ▸ Edit Mode carries a world normal with every Edit Mode edge end, vertex and face dot | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22076 | The interface side of D-1813: The Extrude Region tool and its buttons run Extrude Context and Move; a rip has no panel | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22077 | The interface side of D-1814: Extrude's adjust gizmo redoes the last Extrude Context and Move from where its move ended | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22079 | The interface side of D-1941: Angles between vectors and between rotations are measured without acos, in one helper each, and glam's approximations are refused | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22080 | The interface side of D-2039: Curve points transform with their handles, and cancelling puts the handle types back | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22081 | The interface side of D-2319: A click places the text cursor on the text's plane in the view it lands in | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22082 | The interface side of D-2334: A click near a text box's edge makes it the active box | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22083 | The interface side of D-2385: The stroke is drawn as the reference draws it, from the tool overlay | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22084 | The interface side of D-2386: The Curve Pen is a modal over a copy of the curve, applied in one gesture | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22085 | The interface side of D-2829: With X-ray on, Edit Mode picks through the mesh and repeated clicks cycle, as EDBM's find-nearest does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22086 | The interface side of D-2954: A click picks the bone part it lands on from the shapes as drawn | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22087 | The interface side of D-3072: A brush stroke is one replayable action, and a drag shows itself as one gesture | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22088 | The interface side of D-3179: Rendered shading accumulates while the view is still, through F12's own sampled render | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22089 | The interface side of D-3193: Overscan widens the camera by a border, renders it and crops it away | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22090 | The interface side of D-3203: The Rendered view blurs through the camera without jitter, as the reference's does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22091 | The interface side of D-3221: Pixel Size renders the interactive view at a fraction of its pixels and scales it up | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22092 | The interface side of D-3223: Temporal Reprojection carries the Rendered view's image through camera moves | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22093 | The interface side of D-3234: Solid's Attribute colour reads the active colour attribute, for meshes and curves | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22094 | The interface side of D-3236: Material Preview runs the real-time engine, whatever the scene renders with | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22095 | The interface side of D-3321: A camera's background images name image data-blocks and sit in the camera's frame | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22096 | The interface side of D-3328: Paint-mode overlays: weight opacity and contours in the weight pass, wire as edit lines, vertex mask opacity stored | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22097 | The interface side of D-3614: Workbench's viewport anti-aliasing follows the scene in Rendered and Material Preview | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22098 | The interface side of D-3650: The Rendered view shows a pass or a composite from film snapshots taken at doubling sample counts | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22099 | The interface side of D-3805: The path tracer's camera samples a thin lens as the reference's does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22100 | The interface side of D-3842: A 3D view looking through one eye frames that eye's camera | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22101 | The interface side of D-3843: The 3D view combines both eyes on the GPU, per view and in any window size | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22102 | The interface side of D-3875: The Rendered view through a panoramic camera traces the panorama across the camera frame | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22103 | The interface side of D-3920: Move and Scale Texture Space are a modal transform of the active object's texture space | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22104 | The interface side of D-4003: Every reader decodes the view it draws, and each eye of the 3D view gets its own textures | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22105 | The interface side of D-4014: Edit Voxel Size and Edit Dyntopo Detail Size draw the reference's grid preview | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22106 | The interface side of D-4120: The rendered view denoises its path-traced samples off the main thread, from its start sample | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22107 | The interface side of D-4157: The 3D view's colour management follows its shading, as the reference's draw manager's does | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22108 | The interface side of D-4982: A screenshot says what each 3D view in it actually is | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22110 | The interface side of D-6491: The drawn theme alone decides the 3D viewport's shade | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22111 | The interface side of D-7661: The sliced view axis is resolved in the scene fill, and a change to it refills the scene | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22120 | Viewport chrome panels and buttons are form tables the chrome fills with values | [crates/interface.md](crates/interface.md) |
| D-22122 | The viewport header and tool header are the recorded bars, bound by values | [crates/interface.md](crates/interface.md) |
| D-22123 | A bar operation can bind one recorded key to several presses | [crates/interface.md](crates/interface.md) |
| D-22124 | Header bar trace: branch-chosen names, listed constants, local draw functions and settings hooks | [crates/interface.md](crates/interface.md) |
| D-22125 | Layout states apply whole, a loop over a literal tuple is unrolled, and recorded viewport rows carry their traced states | [crates/interface.md](crates/interface.md) |
| D-22126 | Quad view and stereoscopy are the recorded panels bound to the view's settings | [crates/interface.md](crates/interface.md) |
| D-22127 | The active tool's name is its recorded template, filled from content values | [crates/interface.md](crates/interface.md) |
| D-22135 | The hand-built-rows gate reads patterns, loader calls and value-only templates exactly | [crates/interface.md](crates/interface.md) |
| D-22136 | Fifteen panel files are generic templates of the reference's C templates and take values only | [crates/interface.md](crates/interface.md) |
| D-22137 | Bar rows are built only by the header-bar builder, and a header's region-relative spacer is drawn from the record | [crates/interface.md](crates/interface.md) |
| D-22139 | The interface side of D-12202: the 3D view holds its viewport behind a box | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22140 | The hand-built-rows gate fails when a row owner it lists has no source file | [crates/interface.md](crates/interface.md) |
| D-22150 | An icon-only property records no label | [crates/interface.md](crates/interface.md) |
| D-22151 | Cells the reference draws in C go through one generic cell component | [crates/interface.md](crates/interface.md) |
| D-22152 | A text field's clear button is drawn inside the field | [crates/interface.md](crates/interface.md) |
| D-22153 | A name-suffix test and a method read are recorded clauses | [crates/interface.md](crates/interface.md) |
| D-22154 | One recorded control can draw an aligned group of presses | [crates/interface.md](crates/interface.md) |
| D-22155 | Editor headers are resolved from their recorded bar tables | [crates/interface.md](crates/interface.md) |
| D-22156 | A column's heading is recorded | [crates/interface.md](crates/interface.md) |
| D-22157 | File and asset browser popovers are traced whole, with their labels' icons and the ID-filter loop | [crates/interface.md](crates/interface.md) |
| D-22158 | A layout heading is drawn where the reference's item code puts it | [crates/interface.md](crates/interface.md) |
| D-22159 | The asset browser's sidebar panels are traced whole and resolved from the sidebar table | [crates/interface.md](crates/interface.md) |
| D-22160 | Readability of a property is a recorded clause | [crates/interface.md](crates/interface.md) |
| D-22161 | Draw calls read constants through their bindings | [crates/interface.md](crates/interface.md) |
| D-22162 | An ID-filter loop with a compound guard is unrolled over the listed struct | [crates/interface.md](crates/interface.md) |
| D-22163 | The image editor's header popovers are traced whole and bound through the header bar resolver | [crates/interface.md](crates/interface.md) |
| D-22164 | The image editor's C-drawn templates, dialogs and tool settings are rows of one form table | [crates/interface.md](crates/interface.md) |
| D-22165 | Melyth's own window forms are rows of the form table | [crates/interface.md](crates/interface.md) |
| D-22166 | Bars a painter places cell by cell read one cell table | [crates/interface.md](crates/interface.md) |
| D-22167 | The reference editor header is a form table, and the media and top bar headers are recorded bars | [crates/interface.md](crates/interface.md) |
| D-22168 | A helper's returned tuple binds each unpacked name in the traced draw code | [crates/interface.md](crates/interface.md) |
| D-22169 | A call to a table loader is no hand-built row | [crates/interface.md](crates/interface.md) |
| D-22180 | Editor sidebars, template rows and canvas controls are form tables the editor fills with values | [crates/interface.md](crates/interface.md) |
| D-22181 | A sidebar panel's poll is read through its panel condition, never an editor enum | [crates/interface.md](crates/interface.md) |
| D-22182 | A form snapshot carries one map each for commands, controls, looks and scopes | [crates/interface.md](crates/interface.md) |
| D-22183 | The interface side of D-12405: A press is translated into a typed plan in the interface; the host only performs it | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22184 | The interface side of D-1686: Extrude Region's buttons follow the selection's normal or the scene's axes | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22185 | The interface side of D-1687: Spin's rings start a spin, and its redo gizmo adjusts the last one | [crates/interface-orchestrator.md](crates/interface-orchestrator.md) |
| D-22187 | The control edge answers JSON-RPC on the engine it reaches through the host | [crates/control.md](crates/control.md) |
| D-22197 | Tests that run the interface over the real engine live in hosting's connection tests | [crates/hosting.md](crates/hosting.md) |
| D-22198 | Hosting holds the engine behind the engine host, and the app's start-up builds it | [crates/hosting.md](crates/hosting.md) |
| D-22211 | The engine refuses an interface generated from another contract, the other repository's half | [app/melyth.md](app/melyth.md) |
| D-22220 | The media region runs the operation a menu choice carries, never matching the menu's id | [crates/interface.md](crates/interface.md) |
| D-22221 | A panel is found by its tab and id in one index built when the tab loads | [crates/interface.md](crates/interface.md) |
| D-22222 | The media editor's poll values are made from plain facts, not from the engine snapshot | [crates/interface.md](crates/interface.md) |
| D-22225 | A character no drawn face has is drawn with a listed stand-in | [crates/interface.md](crates/interface.md) |
| D-22231 | A tab's panels parse each recorded condition once | [crates/interface.md](crates/interface.md) |
| D-22400 | A trackpad twist turns the selection only while the trackpad moves objects | [crates/interface.md](crates/interface.md) |
| D-22401 | A long menu shows the rows chosen most at once and fades the rest in | [crates/interface.md](crates/interface.md) |
| D-22402 | A control with no words of its own says what its action is recorded as | [crates/interface.md](crates/interface.md) |
| D-22403 | VoiceOver reads the list of shown controls, in the words the tooltips use | [crates/interface.md](crates/interface.md) |
| D-22404 | The interface uses Melyth's names, and one table maps each reference name to it | [crates/interface.md](crates/interface.md) |
| D-22405 | The interface and its icons are a choice, and Melyth's are the default | [crates/interface.md](crates/interface.md) |
| D-22406 | The app keeps the session on quit, saves unsaved work on a timer, and opens both again | [app/melyth.md](app/melyth.md) |
| D-22407 | Edit > Repeat Last, Repeat History and Adjust Last Operation run in the app | [app/melyth.md](app/melyth.md) |
| D-22408 | The File menu saves, starts and reopens projects | [app/melyth.md](app/melyth.md) |
| D-22409 | New, Open, Recover and Quit ask before they drop unsaved work | [app/melyth.md](app/melyth.md) |
| D-22410 | Commands that cannot be taken back ask first, in the words the engine records | [app/melyth.md](app/melyth.md) |
| D-22411 | The Window menu goes full screen and saves screenshots | [app/melyth.md](app/melyth.md) |
| D-22412 | Edit > Batch Rename opens its dialog | [app/melyth.md](app/melyth.md) |
| D-22413 | Menu Search finds a command by typing | [app/melyth.md](app/melyth.md) |
| D-22414 | Open Recent can be cleared, and web rows open Melyth's own pages | [app/melyth.md](app/melyth.md) |
