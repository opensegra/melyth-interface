# The reference's graph

Written by `python3 tools/control-map/reference_graph.py` from the reference's source (`MELYTH_REFERENCE`).
Each file of `reference-graph/` holds one editor's edges (`layer`, `from`, `edge`, `to`, `where`).

- Spaces: 19 (CLIP_EDITOR, CONSOLE, DOPESHEET_EDITOR, FILE_BROWSER, GRAPH_EDITOR, IMAGE_EDITOR, INFO, NLA_EDITOR, NODE_EDITOR, OUTLINER, PREFERENCES, PROPERTIES, SCRIPT, SEQUENCE_EDITOR, SPREADSHEET, STATUSBAR, TEXT_EDITOR, TOPBAR, VIEW_3D).
- Edges: 62804 in 141 files over 109 groups.

| Layer | Edges |
|---|---|
| back-to-screen | 9610 |
| editor | 752 |
| evaluation | 3666 |
| layout | 1298 |
| operator | 7600 |
| property | 26575 |
| toolkit | 141 |
| widget | 13162 |

## The toolkit (TRACER §3.1)

- Button types: 49; mapped to a Melyth component or container: 49.
- Unmapped button types: none.
- Templates in the script API: 84; drawn by the reference's scripts: 63.
- Containers: 8 (row, column, split, box, grid_flow, column_flow, menu_pie, panel), all laid out by the retained tree.
