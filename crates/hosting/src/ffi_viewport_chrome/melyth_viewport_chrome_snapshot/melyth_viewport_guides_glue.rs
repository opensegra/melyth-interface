use crate::ffi_host::melyth_engine::MelythEngine;
use glam::Vec2;
use melyth_action_values::document::running_work_ids::JobId;
use melyth_actions::render_gpu_core::{AxisView, OrbitMethod, OrbitSettings, ZoomSettings};
use melyth_actions::render_viewport_tools::zoom_method_choice::ZoomMethodChoice;
use melyth_engine_session::l16_tool_reads::ViewTurnProgress;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::viewport_chrome::chrome_command::{GesturePhase, NavigationCommand};
use melyth_interface::viewport_chrome::chrome_readings::chrome_mode_of;
use melyth_interface::viewport_chrome::cursor_guide::{cursor_facts, hides_cursor};
use melyth_interface::viewport_chrome::melyth_viewport_guides_glue::{
    BEHIND_MARGIN_FPS, FRACTION_STEPS, axes_of, camera_frame_of, first_person_of, helpline_of, ndof_of,
};
use melyth_interface::viewport_chrome::viewport_guides_snapshot::{
    AxesStyle, CursorFacts, PlaybackRateFacts, QuadFacts, ViewGuidesFacts,
};
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface_orchestrator::ffi_view::view::chrome_preferences::MiniAxesKind;
use melyth_interface_orchestrator::ffi_view::view::orbit_pivot::OrbitPivot;
use melyth_interface_orchestrator::ffi_view::view::view_core::View;

fn playback_rate_of(snapshot: &dyn SnapshotReads, shown: &View) -> Option<PlaybackRateFacts> {
    let preferences = shown.chrome_preferences;
    let average = preferences.playback_fps.filter(|_| preferences.shows_playback_fps)?;
    let target = snapshot
        .scene_timing()
        .map_or(24.0, |timing| f64::from(timing.fps) / f64::from(timing.fps_base.max(f32::EPSILON)));
    let fractional = target.round() != (target * FRACTION_STEPS).round() / FRACTION_STEPS;
    let falls_behind = average + BEHIND_MARGIN_FPS < target;
    let text = if fractional || falls_behind {
        format!("fps: {average:.2}")
    } else {
        format!("fps: {}", (average + 0.5) as i64)
    };

    Some(PlaybackRateFacts { text, falls_behind })
}

fn cursor_of(snapshot: &dyn SnapshotReads, shown: &View, pixels_per_point: f32) -> Option<CursorFacts> {
    let overlays = &shown.scene_options.overlays;

    if !overlays.shown || !overlays.cursor || hides_cursor(chrome_mode_of(snapshot)) {
        return None;
    }

    cursor_facts(&snapshot.cursor(), &shown.view_projection(), pixels_per_point)
}

pub fn guides_of(melyth: &mut MelythEngine, view: u32) -> ViewGuidesFacts {
    let Some(shown) = melyth.views.get(&view) else { return ViewGuidesFacts::default() };

    let session = melyth.engine.session();
    let helpline = shown.transform_helpline(session);
    let pointer_pixel = shown.transform_pointer_pixel(session);
    let proportional_circle = shown.transform_proportional_circle(session);

    let pixels_per_point = shown.pixels_per_point.max(1.0);
    let preferences = shown.chrome_preferences;
    let axes_style = match preferences.axes {
        MiniAxesKind::Interactive => AxesStyle::Interactive,
        MiniAxesKind::Simple => AxesStyle::Simple {
            length_points: preferences.simple_axes_points,
            brightness: preferences.simple_axes_brightness,
        },
        MiniAxesKind::Hidden => AxesStyle::Hidden,
    };
    let quad =
        Some(shown.quad_view).filter(|quad| quad.is_on && shown.quad_links.owner.is_none()).map(|quad| QuadFacts {
            width_share: quad.width_share as f32,
            height_share_from_bottom: quad.height_share_from_bottom as f32,
        });

    let snapshot = melyth.engine.published_snapshot();

    ViewGuidesFacts {
        camera_frame: camera_frame_of(shown, pixels_per_point),
        cursor: cursor_of(&*snapshot, shown, pixels_per_point),
        helpline: helpline_of(helpline, pointer_pixel, pixels_per_point),
        first_person: shown
            .first_person_status(&melyth.walk_memory)
            .and_then(|status| first_person_of(&status, pixels_per_point)),
        ndof: ndof_of(shown, pixels_per_point),
        axes: axes_of(shown),
        axes_style,
        axes_size_points: Some(preferences.gizmo_points),
        quad,
        playback_rate: playback_rate_of(&*snapshot, shown),
        proportional_circle: proportional_circle.map(|(centre, radius)| {
            (RegionPoint { x: centre.x / pixels_per_point, y: centre.y / pixels_per_point }, radius / pixels_per_point)
        }),
        pixels_per_point,
    }
}

pub fn shows_navigation_controls(melyth: &MelythEngine, view: u32) -> bool {
    melyth.views.get(&view).is_none_or(|shown| {
        shown.chrome_preferences.shows_controls && shown.chrome_preferences.axes == MiniAxesKind::Interactive
    })
}

pub fn apply_orbit(melyth: &mut MelythEngine, view: u32, phase: GesturePhase, point: RegionPoint) -> bool {
    let MelythEngine { engine, views, .. } = melyth;
    let Some(shown) = views.get_mut(&view) else { return false };

    let preferences = shown.chrome_preferences;
    let size = shown.size_pixels();
    let pixel = Vec2::new(point.x, point.y) * shown.pixels_per_point.max(1.0);

    match phase {
        GesturePhase::Begin => {
            let settings = OrbitSettings {
                method: if preferences.trackball { OrbitMethod::Trackball } else { OrbitMethod::Turntable },
                turntable_radians_per_point: preferences.turntable_degrees_per_point.to_radians(),
                trackball_sensitivity: preferences.trackball_sensitivity,
            };
            let pivot =
                OrbitPivot { around_selection: preferences.around_selection, auto_depth: preferences.auto_depth };

            shown.begin_orbit(engine.session(), size * 0.5, settings, pivot);
            shown.navigation_anchor = Some(pixel);
        }
        GesturePhase::Move => {
            let Some(anchor) = shown.navigation_anchor else { return false };

            shown.orbit_to(size * 0.5 + (pixel - anchor), preferences.auto_perspective);
        }
        GesturePhase::End => {
            shown.navigation_anchor = None;
            shown.end_navigation();
        }
    }

    true
}

pub fn apply_navigation_drag(
    melyth: &mut MelythEngine,
    view: u32,
    navigation: NavigationCommand,
    phase: GesturePhase,
    point: RegionPoint,
) -> bool {
    let Some(shown) = melyth.views.get_mut(&view) else { return false };

    let pixels_per_point = shown.pixels_per_point.max(1.0);
    let pixel = Vec2::new(point.x, point.y) * pixels_per_point;

    match (navigation, phase) {
        (_, GesturePhase::End) => {
            shown.navigation_anchor = None;
            shown.end_navigation();
        }
        (NavigationCommand::Zoom, GesturePhase::Begin) => {
            let settings = ZoomSettings {
                method: ZoomMethodChoice::stored(None).zoom_method(),
                horizontal: false,
                inverted: false,
                toward_pointer: false,
            };

            shown.begin_zoom(pixel, settings);
        }
        (NavigationCommand::Zoom, GesturePhase::Move) => shown.zoom_to(pixel),
        (NavigationCommand::Pan, GesturePhase::Begin) => {
            shown.begin_pan();
            shown.navigation_anchor = Some(pixel);
        }
        (NavigationCommand::Pan, GesturePhase::Move) => {
            let Some(anchor) = shown.navigation_anchor else { return false };

            let size = shown.size_points();

            shown.pan((pixel - anchor) / pixels_per_point, (size.x, size.y));
            shown.navigation_anchor = Some(pixel);
        }
        _ => return false,
    }

    true
}

pub fn apply_look_along(melyth: &mut MelythEngine, view: u32, axis_index: usize, positive: bool) -> bool {
    let Some(shown) = melyth.views.get_mut(&view) else { return false };

    let axis = match (axis_index, positive) {
        (0, true) => AxisView::Right,
        (0, false) => AxisView::Left,
        (1, true) => AxisView::Back,
        (1, false) => AxisView::Front,
        (2, true) => AxisView::Top,
        (_, _) => AxisView::Bottom,
    };
    let auto_perspective = shown.chrome_preferences.auto_perspective;

    shown.look_from(axis, true, auto_perspective, false);

    true
}

pub fn started_readable_view_turn(melyth: &mut MelythEngine) -> Option<JobId> {
    let part = melyth.engine.published_snapshot().active_part()?;

    Some(melyth.engine.start_readable_view_turn(part))
}

pub fn applied_finished_view_turn(melyth: &mut MelythEngine, pending: &mut Option<JobId>, view: u32) -> bool {
    let Some(id) = *pending else { return false };

    let rotation = match melyth.engine.view_turn_progress(id) {
        ViewTurnProgress::Running => return false,
        ViewTurnProgress::Gone | ViewTurnProgress::Failed => {
            *pending = None;

            return false;
        }
        ViewTurnProgress::Turned(rotation) => rotation,
    };

    *pending = None;

    let Some(shown) = melyth.views.get_mut(&view) else { return false };

    let auto_perspective = shown.chrome_preferences.auto_perspective;

    shown.turn_to(rotation, auto_perspective, true);

    true
}
