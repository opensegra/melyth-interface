# The mapping: every reference node and its Melyth owner

Written by `python3 tools/control-map/reference_mapping.py` from `reference-graph/`. A node is `mapped` only
when its owner sits on the target architecture (answer 9): an operator whose `OperatorId`'s `Action` is applied
by an engine-orchestrator crate (rank 500), a property or container in the interface's panel data, an evaluation type in an engine-rank
crate. Code off the target does not count. `written` and `proved` follow when a pass writes and tests it.

| Editor | Nodes | UI only | UI and engine | Engine only | Mapped | Unmapped |
|---|---|---|---|---|---|---|
| clip-editor | 160 | 66 | 94 | 0 | 57 | 103 |
| console | 30 | 9 | 21 | 0 | 5 | 25 |
| dopesheet-editor | 151 | 35 | 116 | 0 | 27 | 124 |
| evaluation-constraint | 30 | 0 | 0 | 30 | 16 | 14 |
| evaluation-modifier | 85 | 0 | 0 | 85 | 54 | 31 |
| evaluation-nodes-composite | 87 | 0 | 0 | 87 | 87 | 0 |
| evaluation-nodes-function | 48 | 0 | 0 | 48 | 48 | 0 |
| evaluation-nodes-geometry | 225 | 0 | 0 | 225 | 215 | 10 |
| evaluation-nodes-shader | 98 | 0 | 0 | 98 | 98 | 0 |
| evaluation-nodes-texture | 23 | 0 | 0 | 23 | 23 | 0 |
| evaluation-shader-effect | 9 | 0 | 0 | 9 | 0 | 9 |
| file-browser | 88 | 27 | 61 | 0 | 37 | 51 |
| graph-editor | 94 | 27 | 67 | 0 | 20 | 74 |
| image-editor | 169 | 60 | 109 | 0 | 99 | 70 |
| info | 16 | 9 | 7 | 0 | 5 | 11 |
| nla-editor | 60 | 21 | 39 | 0 | 14 | 46 |
| node-editor | 171 | 41 | 130 | 0 | 39 | 132 |
| outliner | 94 | 20 | 74 | 0 | 40 | 54 |
| preferences | 119 | 81 | 38 | 0 | 61 | 58 |
| properties | 463 | 451 | 12 | 0 | 442 | 21 |
| properties-action | 85 | 0 | 85 | 0 | 83 | 2 |
| properties-animation | 43 | 0 | 43 | 0 | 43 | 0 |
| properties-animviz | 28 | 0 | 28 | 0 | 28 | 0 |
| properties-annotations | 28 | 0 | 28 | 0 | 28 | 0 |
| properties-armature | 142 | 0 | 142 | 0 | 142 | 0 |
| properties-asset | 25 | 0 | 25 | 0 | 24 | 1 |
| properties-attribute | 51 | 0 | 51 | 0 | 45 | 6 |
| properties-blendfile-import | 13 | 0 | 13 | 0 | 13 | 0 |
| properties-boid | 56 | 0 | 56 | 0 | 55 | 1 |
| properties-brush | 314 | 0 | 314 | 0 | 314 | 0 |
| properties-cachefile | 18 | 0 | 18 | 0 | 18 | 0 |
| properties-camera | 93 | 0 | 93 | 0 | 93 | 0 |
| properties-cloth | 81 | 0 | 81 | 0 | 77 | 4 |
| properties-collection | 26 | 0 | 26 | 0 | 26 | 0 |
| properties-color | 48 | 0 | 48 | 0 | 47 | 1 |
| properties-constraint | 319 | 0 | 319 | 0 | 319 | 0 |
| properties-context | 20 | 0 | 20 | 0 | 20 | 0 |
| properties-curve | 122 | 0 | 122 | 0 | 122 | 0 |
| properties-curveprofile | 10 | 0 | 10 | 0 | 10 | 0 |
| properties-curves | 25 | 0 | 25 | 0 | 25 | 0 |
| properties-depsgraph | 25 | 0 | 25 | 0 | 25 | 0 |
| properties-dynamicpaint | 84 | 0 | 84 | 0 | 84 | 0 |
| properties-fcurve | 115 | 0 | 115 | 0 | 115 | 0 |
| properties-fluid | 196 | 0 | 196 | 0 | 196 | 0 |
| properties-grease-pencil | 67 | 0 | 67 | 0 | 67 | 0 |
| properties-id | 74 | 0 | 74 | 0 | 73 | 1 |
| properties-image | 64 | 0 | 64 | 0 | 64 | 0 |
| properties-key | 28 | 0 | 28 | 0 | 28 | 0 |
| properties-lattice | 17 | 0 | 17 | 0 | 17 | 0 |
| properties-layer | 71 | 0 | 71 | 0 | 71 | 0 |
| properties-light | 76 | 0 | 76 | 0 | 63 | 13 |
| properties-lightprobe | 42 | 0 | 42 | 0 | 42 | 0 |
| properties-linestyle | 471 | 0 | 471 | 0 | 387 | 84 |
| properties-main | 11 | 0 | 11 | 0 | 10 | 1 |
| properties-mask | 49 | 0 | 49 | 0 | 49 | 0 |
| properties-material | 89 | 0 | 89 | 0 | 89 | 0 |
| properties-mesh | 119 | 0 | 119 | 0 | 119 | 0 |
| properties-meta | 25 | 0 | 25 | 0 | 24 | 1 |
| properties-modifier | 1219 | 0 | 1219 | 0 | 1217 | 2 |
| properties-movieclip | 28 | 0 | 28 | 0 | 28 | 0 |
| properties-nla | 43 | 0 | 43 | 0 | 43 | 0 |
| properties-node-socket | 29 | 0 | 29 | 0 | 24 | 5 |
| properties-node-tree-interface | 33 | 0 | 33 | 0 | 33 | 0 |
| properties-nodetree | 184 | 0 | 184 | 0 | 150 | 34 |
| properties-object | 138 | 0 | 138 | 0 | 137 | 1 |
| properties-object-force | 158 | 0 | 158 | 0 | 142 | 16 |
| properties-packedfile | 2 | 0 | 2 | 0 | 2 | 0 |
| properties-palette | 5 | 0 | 5 | 0 | 5 | 0 |
| properties-particle | 304 | 0 | 304 | 0 | 304 | 0 |
| properties-pointcloud | 8 | 0 | 8 | 0 | 8 | 0 |
| properties-pose | 93 | 0 | 93 | 0 | 91 | 2 |
| properties-render | 82 | 0 | 82 | 0 | 66 | 16 |
| properties-rigidbody | 79 | 0 | 79 | 0 | 79 | 0 |
| properties-rna | 101 | 0 | 101 | 0 | 59 | 42 |
| properties-scene | 598 | 0 | 598 | 0 | 595 | 3 |
| properties-screen | 35 | 0 | 35 | 0 | 35 | 0 |
| properties-sculpt-paint | 144 | 0 | 144 | 0 | 144 | 0 |
| properties-sequencer | 405 | 0 | 405 | 0 | 339 | 66 |
| properties-shader-fx | 55 | 0 | 55 | 0 | 55 | 0 |
| properties-sound | 6 | 0 | 6 | 0 | 6 | 0 |
| properties-space | 644 | 0 | 644 | 0 | 634 | 10 |
| properties-speaker | 13 | 0 | 13 | 0 | 13 | 0 |
| properties-test | 12 | 0 | 12 | 0 | 0 | 12 |
| properties-text | 14 | 0 | 14 | 0 | 14 | 0 |
| properties-texture | 119 | 0 | 119 | 0 | 118 | 1 |
| properties-timeline | 4 | 0 | 4 | 0 | 4 | 0 |
| properties-tracking | 146 | 0 | 146 | 0 | 146 | 0 |
| properties-ui | 74 | 0 | 74 | 0 | 74 | 0 |
| properties-usd | 3 | 0 | 3 | 0 | 3 | 0 |
| properties-userdef | 796 | 0 | 796 | 0 | 787 | 9 |
| properties-vfont | 2 | 0 | 2 | 0 | 2 | 0 |
| properties-volume | 39 | 0 | 39 | 0 | 39 | 0 |
| properties-wm | 144 | 0 | 144 | 0 | 132 | 12 |
| properties-wm-gizmo | 39 | 0 | 39 | 0 | 39 | 0 |
| properties-workspace | 19 | 0 | 19 | 0 | 19 | 0 |
| properties-world | 24 | 0 | 24 | 0 | 24 | 0 |
| properties-xr | 92 | 0 | 92 | 0 | 92 | 0 |
| script | 3 | 3 | 0 | 0 | 0 | 3 |
| sequence-editor | 185 | 73 | 112 | 0 | 61 | 124 |
| spreadsheet | 16 | 9 | 7 | 0 | 2 | 14 |
| statusbar | 4 | 4 | 0 | 0 | 0 | 4 |
| text-editor | 63 | 20 | 43 | 0 | 14 | 49 |
| topbar | 12 | 12 | 0 | 0 | 8 | 4 |
| view-3d | 1370 | 346 | 1024 | 0 | 755 | 615 |
| window | 674 | 80 | 594 | 0 | 197 | 477 |
| **total** | 13650 | 1394 | 11651 | 605 | 11181 | 2469 |

Controls, one row per drawn control with its panel row, component, key and operation, written by
`python3 tools/control-map/properties_mapping.py` and `python3 tools/control-map/editors_mapping.py` from
`tools/bin/trace`:

| Editor | Controls | Mapped | Missing |
|---|---|---|---|
| clip-editor | 346 | 249 | 97 |
| console | 38 | 35 | 3 |
| dopesheet-editor | 229 | 102 | 127 |
| file-browser | 88 | 6 | 82 |
| graph-editor | 171 | 39 | 132 |
| image-editor | 291 | 182 | 109 |
| info | 21 | 3 | 18 |
| nla-editor | 105 | 78 | 27 |
| node-editor | 214 | 111 | 103 |
| outliner | 116 | 39 | 77 |
| preferences | 313 | 8 | 305 |
| properties | 2688 | 2468 | 220 |
| sequence-editor | 370 | 295 | 75 |
| spreadsheet | 8 | 4 | 4 |
| statusbar | 4 | 0 | 4 |
| text-editor | 98 | 79 | 19 |
| topbar | 47 | 5 | 42 |
| unspaced | 561 | 307 | 254 |
| view-3d | 2309 | 1739 | 570 |
| window | 83 | 5 | 78 |
| **total** | 8100 | 5754 | 2346 |
