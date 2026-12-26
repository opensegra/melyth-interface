use crate::image_editor_drawing::canvas_controls::{PRESENTED_ACTION, SHOWN_TEXT};
use crate::image_editor_drawing::image_editor_colours::{
    BOX_OUTLINE, GIZMO_BACK, GRID_EMPHASIS_OPACITY, GRID_LINE_OPACITY, TILE_FRAME, TRANSPARENT, UV_CURSOR_ARM_DASH,
    UV_CURSOR_ARM_GAP, UV_CURSOR_DIAMOND_DASH, UV_CURSOR_DIAMOND_GAP, canvas_back, faded, grid_line,
};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::layout::default_theme::default_theme;
use crate::mask_overlay::mask_overlay_picture::mask_overlay_mark;
use crate::mask_overlay::mask_spline_drawing::mask_spline_items;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{PictureId, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::canvas_overlays::{
    paint_brush_ring, paint_lasso, paint_metadata, paint_readout, paint_sample_line, paint_sample_square,
    paint_tinted_picture,
};
use crate::image_editor::generated_pictures::UvBounds;
use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_controls::{FRAME_ALL_ICON, ImageEditorPress, ZOOM_ICON};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_pictures::{picture_id_of, picture_placements};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::mask_gestures::point_of_mask;
use crate::image_editor::node_gizmo::paint_node_gizmo;
use crate::image_editor::node_gizmo_shown::NodeGizmoShown;
use crate::image_editor::render_guides::{paint_render_region, paint_text_info};
use crate::image_editor::uv_layout_painter::{UvLayoutStyle, paint_uv_editing, paint_uv_guide};
use crate::image_editor::uv_stitch_painter::paint_uv_stitch;
use crate::region::annotation_canvas::annotation_lines;
use melyth_action_values::node_editor::compositor_gizmo_drag::CompositorGizmoHandle;
use melyth_interface_orchestrator::annotation_gesture::AnnotationGesture;
use melyth_screen_values::image_view_geometry::image_grid_lines::{grid_levels, grid_positions, grid_steps};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

const SMALLEST_CHECKER_POINTS: f32 = 2.0;
const CURSOR_VIEW_POINTS: f32 = 256.0;
const CURSOR_DIAMOND_SHARE: f32 = 0.05;
const CURSOR_ARM_INNER_SHARE: f32 = 0.020;
const CURSOR_ARM_OUTER_SHARE: f32 = 0.1;
const CURSOR_DIAMOND_DASH_POINTS: f32 = 8.0;
const CURSOR_ARM_DASH_POINTS: f32 = 2.0;
const CURSOR_DASH_SHARE: f32 = 0.5;
const CURSOR_LINE_WIDTH_POINTS: f32 = 1.0;
const GIZMO_SIDE_POINTS: f32 = 26.0;
const GIZMO_MARGIN_POINTS: f32 = 8.0;
const GIZMO_GAP_POINTS: f32 = 4.0;
const DASH_POINTS: f32 = 4.0;
const CUSTOM_REGION_DASH_POINTS: f32 = 6.0;

pub struct CanvasInputs<'inputs> {
    pub snapshot: &'inputs ImageEditorSnapshot,
    pub settings: &'inputs ImageAreaSettings,
    pub view: ImageViewTransform,
    pub drawn_box: Option<(RegionPoint, RegionPoint)>,
    pub drawn_lasso: Option<&'inputs [RegionPoint]>,
    pub drawn_line: Option<(RegionPoint, RegionPoint)>,
    pub brush_ring: Option<(RegionPoint, f32)>,
    pub annotation: Option<&'inputs AnnotationGesture>,
    pub stretch: Option<(PictureId, UvBounds)>,
    pub node_gizmo: Option<(&'inputs NodeGizmoShown, Option<CompositorGizmoHandle>)>,
}

pub fn shows_uv_guide(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> bool {
    let mode = settings.mode(snapshot.in_texture_paint);

    settings.shows_uv
        && ((snapshot.is_uv_editor && !snapshot.in_edit_mode)
            || (!snapshot.is_uv_editor && mode == ImageEditorMode::Paint))
}

pub fn navigate_gizmo_rects(canvas: PointRect) -> [PointRect; 2] {
    let x = canvas.max_x() - GIZMO_MARGIN_POINTS - GIZMO_SIDE_POINTS;
    let first_y = canvas.y + GIZMO_MARGIN_POINTS;

    [
        PointRect::new(x, first_y, GIZMO_SIDE_POINTS, GIZMO_SIDE_POINTS),
        PointRect::new(x, first_y + GIZMO_SIDE_POINTS + GIZMO_GAP_POINTS, GIZMO_SIDE_POINTS, GIZMO_SIDE_POINTS),
    ]
}

fn paint_checker(painter: &mut ImageEditorPainter<'_>, canvas: PointRect, rect: PointRect) {
    let shown = PointRect::new(
        rect.x.max(canvas.x),
        rect.y.max(canvas.y),
        (rect.max_x().min(canvas.max_x()) - rect.x.max(canvas.x)).max(0.0),
        (rect.max_y().min(canvas.max_y()) - rect.y.max(canvas.y)).max(0.0),
    );
    if shown.width <= 0.0 || shown.height <= 0.0 {
        return;
    }

    let theme = default_theme();
    let square_points = theme.checker_points.max(SMALLEST_CHECKER_POINTS);
    let first_column = (shown.x / square_points).floor() as i64;
    let last_column = (shown.max_x() / square_points).ceil() as i64;
    let first_row = (shown.y / square_points).floor() as i64;
    let last_row = (shown.max_y() / square_points).ceil() as i64;

    painter.push_flat_box(shown, theme.checker_primary);

    for row in first_row..last_row {
        for column in (first_column..last_column).filter(|column| (column + row).rem_euclid(2) == 1) {
            let left = (column as f32 * square_points).max(shown.x);
            let top = (row as f32 * square_points).max(shown.y);
            let right = ((column + 1) as f32 * square_points).min(shown.max_x());
            let bottom = ((row + 1) as f32 * square_points).min(shown.max_y());

            painter.push_flat_box(PointRect::new(left, top, right - left, bottom - top), theme.checker_secondary);
        }
    }
}

fn covered_box(placements: &[PointRect]) -> Option<PointRect> {
    let first = placements.first()?;
    let (left, top, right, bottom) = placements.iter().fold(
        (first.x, first.y, first.max_x(), first.max_y()),
        |(left, top, right, bottom), placed| {
            (left.min(placed.x), top.min(placed.y), right.max(placed.max_x()), bottom.max(placed.max_y()))
        },
    );

    Some(PointRect::new(left, top, right - left, bottom - top))
}

fn paint_picture(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>, rect: PointRect) {
    let Some(picture) = &inputs.snapshot.picture else { return };

    let canvas = inputs.view.canvas;
    let placements: Vec<PointRect> = picture_placements(rect, canvas, inputs.settings.shows_repeat)
        .into_iter()
        .filter(|placed| {
            placed.max_x() > canvas.x
                && placed.x < canvas.max_x()
                && placed.max_y() > canvas.y
                && placed.y < canvas.max_y()
        })
        .collect();
    let Some(covered) = covered_box(&placements) else { return };

    paint_checker(painter, canvas, covered);
    if !picture.has_pixels {
        return;
    }

    let id = picture_id_of(picture.image, inputs.settings.channels);

    for placed in placements {
        painter.push_picture(placed, id);
    }
}

fn paint_grid(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let view = &inputs.view;
    let rect = view.image_rect();
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }

    let canvas = view.canvas;
    let settings = inputs.settings;
    let tiles = [settings.tile_grid[0].max(1), settings.tile_grid[1].max(1)];
    let steps = grid_steps(
        settings.grid_shape,
        settings.grid_subdivisions,
        [view.image_width_pixels, view.image_height_pixels],
    );
    let uv_per_pixel = 0.5
        * (1.0 / (f64::from(rect.width) * view.pixels_per_point)
            + 1.0 / (f64::from(rect.height) * view.pixels_per_point));

    for level in grid_levels(&steps, uv_per_pixel).into_iter().filter(|level| level.alpha > 0.0) {
        let opacity = (f64::from(GRID_LINE_OPACITY)
            + f64::from(GRID_EMPHASIS_OPACITY - GRID_LINE_OPACITY) * level.emphasis)
            * level.alpha;
        let colour = faded(grid_line(), opacity as f32);

        for u in grid_positions(level.step.width_uv, tiles[0]) {
            let x = rect.x + u as f32 * rect.width;
            if x >= canvas.x && x <= canvas.max_x() {
                painter.push_line(
                    RegionPoint { x, y: (rect.max_y() - tiles[1] as f32 * rect.height).max(canvas.y) },
                    RegionPoint { x, y: rect.max_y().min(canvas.max_y()) },
                    1.0,
                    colour,
                );
            }
        }

        for v in grid_positions(level.step.height_uv, tiles[1]) {
            let y = rect.max_y() - v as f32 * rect.height;
            if y >= canvas.y && y <= canvas.max_y() {
                painter.push_line(
                    RegionPoint { x: rect.x.max(canvas.x), y },
                    RegionPoint { x: (rect.x + tiles[0] as f32 * rect.width).min(canvas.max_x()), y },
                    1.0,
                    colour,
                );
            }
        }
    }

    for column in 0..tiles[0] {
        for row in 0..tiles[1] {
            let tile = PointRect::new(
                rect.x + column as f32 * rect.width,
                rect.y - row as f32 * rect.height,
                rect.width,
                rect.height,
            );
            painter.push_outline_box(tile, faded(grid_line(), GRID_EMPHASIS_OPACITY));
        }
    }
}

fn paint_stretch(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let Some((picture, bounds)) = inputs.stretch else { return };

    let low = inputs.view.point_of_uv(bounds.low);
    let high = inputs.view.point_of_uv(bounds.high);

    paint_tinted_picture(
        painter,
        box_between(low, high),
        picture,
        inputs.settings.stretch_opacity * inputs.settings.uv_opacity,
    );
}

fn paint_annotations(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let canvas = &inputs.snapshot.annotation.canvas;
    let lines = inputs.view.with_annotation_places(|places| annotation_lines(canvas, places, inputs.annotation));

    for line in lines {
        painter.push_line(line.from, line.to, line.width_points, line.colour);
    }
}

fn paint_gestures(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    if let Some((start, end)) = inputs.drawn_box {
        paint_dashed_box(painter, box_between(start, end), DASH_POINTS);
    }
    if let Some(points) = inputs.drawn_lasso {
        paint_lasso(painter, points);
    }
    if let Some((start, end)) = inputs.drawn_line {
        painter.push_line(start, end, 1.0, BOX_OUTLINE);
    }
    if let Some((centre, radius_points)) = inputs.brush_ring {
        paint_brush_ring(painter, centre, radius_points);
    }
}

fn paint_dashed_over_solid(
    painter: &mut ImageEditorPainter<'_>,
    from: RegionPoint,
    to: RegionPoint,
    dash_points: f32,
    dash_colour: Rgba,
    gap_colour: Rgba,
) {
    painter.push_line(from, to, CURSOR_LINE_WIDTH_POINTS, gap_colour);
    painter.push_dashed_line(from, to, dash_points * CURSOR_DASH_SHARE, dash_colour);
}

fn paint_uv_cursor(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let centre = inputs.view.point_of_uv(inputs.settings.uv_cursor);
    let span = CURSOR_VIEW_POINTS * reference_scale_roots().ui_scale_factor;
    let half = CURSOR_DIAMOND_SHARE * span;
    let inner = CURSOR_ARM_INNER_SHARE * span;
    let outer = CURSOR_ARM_OUTER_SHARE * span;
    let at = |x: f32, y: f32| RegionPoint { x: centre.x + x, y: centre.y + y };
    let diamond = [at(-half, 0.0), at(0.0, half), at(half, 0.0), at(0.0, -half)];

    for (index, corner) in diamond.iter().enumerate() {
        paint_dashed_over_solid(
            painter,
            *corner,
            diamond[(index + 1) % diamond.len()],
            CURSOR_DIAMOND_DASH_POINTS,
            UV_CURSOR_DIAMOND_DASH,
            UV_CURSOR_DIAMOND_GAP,
        );
    }

    let arms = [
        (at(-inner, 0.0), at(-outer, 0.0)),
        (at(inner, 0.0), at(outer, 0.0)),
        (at(0.0, -inner), at(0.0, -outer)),
        (at(0.0, inner), at(0.0, outer)),
    ];

    for (from, to) in arms {
        paint_dashed_over_solid(painter, from, to, CURSOR_ARM_DASH_POINTS, UV_CURSOR_ARM_DASH, UV_CURSOR_ARM_GAP);
    }
}

fn paint_dashed_box(painter: &mut ImageEditorPainter<'_>, rect: PointRect, dash_points: f32) {
    let corners = [
        RegionPoint { x: rect.x, y: rect.y },
        RegionPoint { x: rect.max_x(), y: rect.y },
        RegionPoint { x: rect.max_x(), y: rect.max_y() },
        RegionPoint { x: rect.x, y: rect.max_y() },
    ];

    for index in 0..corners.len() {
        painter.push_dashed_line(corners[index], corners[(index + 1) % corners.len()], dash_points, BOX_OUTLINE);
    }
}

pub fn box_between(first: RegionPoint, second: RegionPoint) -> PointRect {
    PointRect::new(first.x.min(second.x), first.y.min(second.y), (second.x - first.x).abs(), (second.y - first.y).abs())
}

fn paint_custom_region(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let tools = &inputs.snapshot.uv_tools;
    if !tools.use_custom_region {
        return;
    }

    let region = tools.custom_region;
    let low = inputs.view.point_of_uv([region[0], region[1]]);
    let high = inputs.view.point_of_uv([region[2], region[3]]);

    paint_dashed_box(painter, box_between(low, high), CUSTOM_REGION_DASH_POINTS);
}

fn paint_navigate_gizmo(painter: &mut ImageEditorPainter<'_>, canvas: PointRect) {
    let [zoom_rect, frame_rect] = navigate_gizmo_rects(canvas);

    for (rect, press, icon, tooltip) in [
        (zoom_rect, ImageEditorPress::GizmoZoom, ZOOM_ICON, "Zoom: zoom in on the image"),
        (frame_rect, ImageEditorPress::GizmoViewAll, FRAME_ALL_ICON, "Frame All: show the whole image"),
    ] {
        painter.push_round_box(RoundBox {
            rect,
            radius_points: 0.5 * rect.width,
            corners: RoundedCorners::ALL,
            fill_top: GIZMO_BACK,
            fill_bottom: GIZMO_BACK,
            outline: TRANSPARENT,
            emboss: None,
        });

        let texts = [("tooltip", tooltip), ("enabled", SHOWN_TEXT), ("icon", icon)];

        painter.place_table_control(PRESENTED_ACTION, &texts, Some(press.into()), RowLook::PLAIN.flat(), rect);
    }
}

fn paint_mask(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let shown = &inputs.snapshot.mask.canvas;
    let scale = reference_scale_roots().ui_scale_factor;
    let place = |position: [f32; 2]| point_of_mask(&inputs.view, position);

    painter.draw.items.extend(mask_overlay_mark(shown, inputs.view.image_rect()));
    painter.draw.items.extend(mask_spline_items(shown, scale, &place));
}

pub fn lay_out_canvas(painter: &mut ImageEditorPainter<'_>, inputs: &CanvasInputs<'_>) {
    let canvas = inputs.view.canvas;
    if canvas.width <= 0.0 || canvas.height <= 0.0 {
        return;
    }

    let settings = inputs.settings;
    let snapshot = inputs.snapshot;
    let picture_rect = snapshot.picture.as_ref().map(|_| inputs.view.image_rect());
    let shows_grid = settings.shows_overlays && settings.shows_grid;
    let grid_over_picture = picture_rect.is_some() && settings.grid_over_image;

    painter.push_clip(canvas);
    painter.push_flat_box(canvas, canvas_back());
    if shows_grid && !grid_over_picture {
        paint_grid(painter, inputs);
    }
    if let Some(rect) = picture_rect {
        paint_picture(painter, inputs, rect);
        painter.push_outline_box(rect, TILE_FRAME);
    }
    if shows_grid && grid_over_picture {
        paint_grid(painter, inputs);
    }
    if snapshot.is_uv_editor && snapshot.in_edit_mode {
        if settings.shows_overlays {
            let mut style = UvLayoutStyle::of(settings, &snapshot.uv_tools);

            if settings.shows_stretch {
                paint_stretch(painter, inputs);
                style.shows_faces = false;
            }

            paint_uv_editing(painter, &snapshot.uv_meshes, &inputs.view, &style);
        }
        if let Some(preview) = &snapshot.uv_stitch {
            paint_uv_stitch(painter, preview, &inputs.view);
        }

        paint_uv_cursor(painter, inputs);
        paint_custom_region(painter, inputs);
    } else if shows_uv_guide(snapshot, settings) && settings.shows_overlays {
        paint_uv_guide(painter, &snapshot.uv_meshes, &inputs.view, settings.uv_face_opacity, settings.uv_edge_opacity);
    }

    let mode = settings.mode(snapshot.in_texture_paint);
    let shows_guides = settings.shows_overlays
        && !snapshot.is_uv_editor
        && snapshot.shows_compositing()
        && matches!(mode, ImageEditorMode::View | ImageEditorMode::Mask);

    if picture_rect.is_some() && shows_guides {
        if settings.shows_render_region {
            paint_render_region(painter, &inputs.view, snapshot.render_size, settings.passepartout_alpha);
        }
        if settings.shows_text_info {
            paint_text_info(painter, &inputs.view, snapshot.render_size, settings.shows_toolbar);
        }
    }
    if !snapshot.is_uv_editor && mode == ImageEditorMode::Mask {
        paint_mask(painter, inputs);
    }

    if let Some(line) = settings.sample_line {
        paint_sample_line(painter, &inputs.view, line);
    }

    paint_annotations(painter, inputs);
    paint_gestures(painter, inputs);
    if let Some((gizmo, dragged)) = inputs.node_gizmo {
        paint_node_gizmo(painter, &inputs.view, gizmo, dragged);
    }
    if let Some(rect) = picture_rect
        && settings.shows_metadata
        && snapshot.shows_render_result()
    {
        paint_metadata(painter, rect, &snapshot.render_slots.metadata);
    }
    if let Some(pixel) = settings.sample_pixel
        && let Some(sample) = &snapshot.sample
    {
        paint_sample_square(painter, &inputs.view, pixel, settings.sample_size);
        paint_readout(painter, canvas, sample);
    }
    if settings.shows_gizmo && settings.shows_navigate_gizmo && picture_rect.is_some() {
        paint_navigate_gizmo(painter, canvas);
    }

    painter.pop_clip();
}
