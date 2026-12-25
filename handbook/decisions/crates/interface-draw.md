# Decisions: interface-draw

## D-11708 · A menu button's arrow is the reference's chevron, drawn by its widget shader's rule

**Where:** crates/interface-draw/src/draw_list.rs, crates/interface/src/layout/widget_shape_presets.rs, crates/interface/src/render_interface_painter/menu_chevron_instances.rs, crates/interface/src/render_interface_painter/interface_painter.wgsl, crates/interface/src/render_interface_painter/paint_batch.rs

Melyth drew a menu button's arrow as the ↕ pair from `g_shape_preset_menu_arrow_vert`
(`interface_widgets.cc:363-371`). Those vertices are not what 5.2.2 draws: `shape_preset_trias_from_rect_menu`
(`interface_widgets.cc:919-948`) only sets the centre, the size (0.4 of the height, centred 0.52 of the
height in from the left, or 0.32 in from the right on a button wider than 1.1 heights) and the type
`ROUNDBOX_TRIA_MENU`, and the widget shader draws the shape
(`gpu/shaders/gpu_shader_2D_widget_base.bsl.hh:169-178`): one diamond quad turned a quarter, moved
−0.05 and scaled by 0.8, whose two triangles map a rounded bar (0.74 × 0.17, radius 0.01, every figure
times the size) onto its two arms, so the arms of a ▾ chevron. The twin pictures show the chevron on every
menu button of every header and on the top bar's scene and view-layer pickers.

A menu button now emits one `MenuChevron` item holding its rect and colour. The painter turns it into the
same two triangles in device pixels from the button's pixel rect, carrying each corner's bar coordinate,
and the fragment shader evaluates the reference's rounded-bar distance with its 0.5-pixel smoothstep.
Corners 0 and 3 share their bar coordinate as in the reference's `arrow_uvs`.

## D-7780 · The point-cache strips live in a package, because the reference draws them in two editors from one function

**Where:** crates/interface-draw/src/cache_strips/cache_strip.rs, crates/interface-draw/src/cache_strips/cache_strip_colours.rs, crates/interface-draw/src/cache_strips/cache_strip_rows.rs, crates/interface/src/timeline/cache_strip_layout.rs, crates/interface/src/animation_editors/cache_strip_canvas.rs

`timeline_draw_cache` is one function on `SpaceAction`
(`../blender/source/blender/editors/space_action/action_draw.cc:840`), called from
`action_main_region_draw_overlay`
(`../blender/source/blender/editors/space_action/space_action.cc:301-312`), which is the overlay draw
of the action editor's main region in every one of its modes: the Timeline and the Dope Sheet both
reach it. Melyth draws the two editors in two crates — `melyth-interface-timeline` and
`melyth-interface-animation-editors` — neither of which may depend on the other (R-1), so the strips'
model, colours and rows moved out of the Timeline into `melyth-cache-strips`, the lowest package both
already depend on through `melyth-interface-draw-list` and `melyth-interface-theme` (R-8).

The package stops at the rectangles. `laid_out_cache_strips` takes the strips, the display settings,
the foot of the area in points and a frame-to-x mapping, and returns a rect per strip; each editor
keeps its own painter call, because the Timeline paints through `TimelinePainter` and the animation
editors through `EditorPainter`, and the two draw lists are the editors' own.

`cache_strip_foot_y` is the one place `V2D_SCROLL_HANDLE_HEIGHT` is applied
(`../blender/source/blender/editors/include/UI_view2d.hh:92`), so both editors anchor their strips at
the same height above the foot of their frame area, as the reference's single `GPU_matrix_translate_2f`
does (`action_draw.cc:699`).
