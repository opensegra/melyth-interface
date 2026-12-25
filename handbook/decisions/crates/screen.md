# Decisions: screen

## D-3857 · The Shader Editor's Line Style type edits the active line set's line style
**Where:** crates/screen/src/editor_area_state/node_area_store.rs, crates/interface/src/viewport_chrome/header_layout.rs

The reference's Line Style shader type shows the tree of the active view layer's active line set's line
style, with that line style's Use Nodes in the header and no ID template. Melyth follows that tree as it
follows the active material's and the world's, and shows nothing while the line style has no tree.

## D-2612 · The node editor's Modifier view follows the active modifier unless pinned
**Where:** crates/screen/src/editor_area_state/node_area_store.rs, crates/interface/src/viewport_chrome/header_layout.rs

As in the reference, the Geometry Node Editor in its Modifier view shows the group of the active
object's active modifier when that is a Geometry Nodes modifier, and nothing otherwise. Groups
entered from there stay on the area's path while the root still matches. Pin freezes the current
path, and choosing a tree with no such modifier pins it. New adds a Geometry Nodes modifier with a
new group in one undo step.
