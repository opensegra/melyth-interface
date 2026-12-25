use super::*;
use crate::host_events::ScrollDirection;
use crate::host_viewport::{MiddleEmulation, area_under, navigation_started, pixel_in_area, viewport_scroll};
use melyth_actions::render_gpu_core_shading_pipelines::{ShadingKind, ViewShading};
use melyth_engine_session::view_session_ids::ViewId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_viewport_chrome::l16_tool_commands::{
    angle_pick_started_by_trackpad, angle_picked_view, glided_view_by_trackpad, moved_objects_by_trackpad,
    turned_objects_by_trackpad,
};
use melyth_hosting::operator_connector::forget_closed_views;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton};
use melyth_interface::screen::editor_part::EditorPart;
use melyth_interface_draw::point_rect;
use melyth_screen_values::workspace::Workspace;
use std::num::NonZeroU32;

const EMULATES_THREE_BUTTONS_PATH: &str = "PreferencesInput.use_mouse_emulate_3_button";
const EMULATION_MODIFIER_PATH: &str = "PreferencesInput.mouse_emulate_3_button_modifier";
const OPTION_MODIFIER: &str = "ALT";

impl InterfaceSession {
    pub(super) fn advanced_views(&mut self) -> bool {
        let MelythEngine { engine, views, walk_memory, .. } = &mut self.melyth;
        let mut any_moved = false;
        let mut any_animating = false;

        for view in views.values_mut() {
            let flying = view.advance_flight();
            let (walk_moved, keeps_moving) = view.advance_first_person(engine.session(), walk_memory);

            if flying || walk_moved {
                view.tagged_redraw = true;
                any_moved = true;
            }

            if flying || keeps_moving {
                any_animating = true;
            }
        }

        self.views_animating = any_animating;

        any_moved
    }

    pub fn viewport_camera(&self, area_id: i64) -> Option<(glam::Quat, f32, glam::Vec3)> {
        let view_id =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)?;
        let view = self.melyth.views.get(&view_id)?;

        Some((view.camera.rotation, view.camera.distance, view.camera.target))
    }

    pub fn viewport_bound(&self, area_id: i64) -> bool {
        self.entry.screen.every_shown_area().any(|area| area.id == area_id && area.bound_view.is_some())
    }

    pub fn viewport_areas(&self) -> Vec<(i64, point_rect::PointRect)> {
        self.entry
            .screen
            .every_shown_area()
            .filter(|area| area.part() == EditorPart::Viewport)
            .map(|area| (area.id, area.content))
            .collect()
    }

    pub fn viewport_area_content(&self, area_id: i64) -> Option<point_rect::PointRect> {
        self.entry
            .screen
            .shown_area(area_id)
            .filter(|area| area.part() == EditorPart::Viewport)
            .map(|area| area.content)
    }

    pub fn bind_viewport(&mut self, area_id: i64, window: WindowSurface, gpu: Gpu) -> bool {
        let id = self.melyth.next_view;
        let Some(view_id) = NonZeroU32::new(id).map(ViewId) else {
            return false;
        };
        let Some(mut view) = View::new(window, gpu, view_id) else {
            return false;
        };

        view.set_pixels_per_point(self.pixels_per_point);

        if let Some(workspace) = self.entry.screen.shown_workspace() {
            let kind = Workspace::start_shading_for_area(workspace, area_id);
            if kind != ShadingKind::Solid {
                view.set_shading(ViewShading { kind, ..ViewShading::default() });
            }
        }

        self.melyth.next_view += 1;
        self.melyth.views.insert(id, view);

        let bound = self.entry.screen.bind_view(area_id, id);
        let referenced = self.entry.screen.bound_views();

        self.melyth.views.retain(|held, _| referenced.contains(held));
        forget_closed_views(&mut self.melyth);

        bound
    }

    pub fn resize_surface(&mut self, width_points: f32, height_points: f32, pixels_per_point: f32) {
        if !self.entry.surface.resize(width_points, height_points, pixels_per_point) {
            self.entry.screen.forget_painting();
        }

        self.pixels_per_point = pixels_per_point;

        for view in self.melyth.views.values_mut() {
            view.set_pixels_per_point(pixels_per_point);
        }
    }

    pub fn resize_viewport(&mut self, area_id: i64, width_pixels: u32, height_pixels: u32) {
        let Some(view_id) =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)
        else {
            return;
        };
        let Some(view) = self.melyth.views.get_mut(&view_id) else {
            return;
        };

        view.resize(width_pixels, height_pixels);
    }

    pub fn begin_navigation(&mut self, area_id: i64, drag: NavigationDrag, pixel: (f32, f32)) {
        let Some(view_id) =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)
        else {
            return;
        };

        let engine = &mut self.melyth.engine;
        let Some(view) = self.melyth.views.get_mut(&view_id) else {
            return;
        };

        let at = Vec2::new(pixel.0, pixel.1);

        match drag {
            NavigationDrag::Orbit => {
                view.begin_orbit(engine.session(), at, OrbitSettings::default(), OrbitPivot::default())
            }
            NavigationDrag::Pan => view.begin_pan(),
            NavigationDrag::Zoom => view.begin_zoom(at, ZoomSettings::default()),
            NavigationDrag::Dolly => view.begin_dolly(at, ZoomSettings::default()),
            _ => {}
        }
    }

    pub fn drag_navigation(
        &mut self,
        area_id: i64,
        drag: NavigationDrag,
        pixel: (f32, f32),
        moved: (f32, f32),
        view_size: (f32, f32),
    ) {
        let Some(view_id) =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)
        else {
            return;
        };
        let Some(view) = self.melyth.views.get_mut(&view_id) else {
            return;
        };

        let at = Vec2::new(pixel.0, pixel.1);

        match drag {
            NavigationDrag::Orbit => view.orbit_to(at, false),
            NavigationDrag::Pan => view.pan(Vec2::new(moved.0, moved.1), view_size),
            NavigationDrag::Zoom => view.zoom_to(at),
            NavigationDrag::Dolly => view.dolly_to(at),
            _ => {}
        }
    }

    fn middle_emulation(&self) -> MiddleEmulation {
        if self.shown_preference(EMULATES_THREE_BUTTONS_PATH) != ShownValue::Flag(true) {
            return MiddleEmulation::Off;
        }

        match self.shown_preference(EMULATION_MODIFIER_PATH) {
            ShownValue::Choice(named) | ShownValue::Text(named) if named != OPTION_MODIFIER => MiddleEmulation::Command,
            _ => MiddleEmulation::Option,
        }
    }

    pub fn is_navigating(&self) -> bool {
        self.viewport_navigation.is_some()
    }

    pub fn navigated(&mut self, region: &RegionEvent) -> bool {
        if self.angle_picked(region) {
            return true;
        }

        if let Some(started) = navigation_started(region, &self.viewport_areas(), self.middle_emulation()) {
            if let Some(content) = self.viewport_area_content(started.area_id) {
                let pixel = pixel_in_area(started.from, content, self.pixels_per_point);

                self.begin_navigation(started.area_id, started.drag, pixel);
            }

            self.viewport_navigation = Some((started, started.from));

            return true;
        }

        let Some((started, last)) = self.viewport_navigation else { return false };

        match region {
            RegionEvent::PointerMoved { point, .. } => {
                if let Some(content) = self.viewport_area_content(started.area_id) {
                    self.drag_navigation(
                        started.area_id,
                        started.drag,
                        pixel_in_area(*point, content, self.pixels_per_point),
                        (point.x - last.x, point.y - last.y),
                        (content.width, content.height),
                    );
                }

                self.viewport_navigation = Some((started, *point));

                true
            }
            RegionEvent::PointerReleased { .. } => {
                self.end_navigation(started.area_id);
                self.viewport_navigation = None;

                true
            }
            _ => false,
        }
    }

    pub fn navigated_by_scroll(
        &mut self,
        point: RegionPoint,
        modifiers: KeyModifiers,
        (delta_x_points, delta_y_points): (f32, f32),
        direction: &ScrollDirection,
    ) -> Option<i64> {
        if self.popups_open() || !self.passes_through_at(point) {
            return None;
        }

        let (area_id, content) = area_under(point, &self.viewport_areas())?;

        if direction.precise
            && self.driven_by_trackpad_scroll(area_id, content, modifiers, (delta_x_points, delta_y_points), direction)
        {
            return Some(area_id);
        }

        let moved = viewport_scroll(modifiers, delta_x_points, delta_y_points, direction.precise, direction.inverted)?;
        let pixel = pixel_in_area(point, content, self.pixels_per_point);

        self.scroll_viewport(area_id, moved, pixel, (content.width, content.height));

        Some(area_id)
    }

    fn driven_by_trackpad_scroll(
        &mut self,
        area_id: i64,
        content: PointRect,
        modifiers: KeyModifiers,
        (delta_x_points, delta_y_points): (f32, f32),
        direction: &ScrollDirection,
    ) -> bool {
        let sign = if direction.inverted { 1.0 } else { -1.0 };
        let (finger_x, finger_y) = (delta_x_points * sign, delta_y_points * sign);
        let key = (self.entry.screen.shown_workspace().map(str::to_owned).unwrap_or_default(), area_id);
        let bound_view =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view);

        if let Some(view_id) = bound_view
            && glided_view_by_trackpad(
                &mut self.melyth,
                &self.entry.hosts,
                &key,
                view_id,
                [finger_x, finger_y],
                (content.width, content.height),
            )
        {
            return true;
        }

        let moved = moved_objects_by_trackpad(
            &mut self.melyth,
            &self.entry.hosts,
            &key,
            modifiers.option,
            [finger_x, -finger_y],
        );

        if moved {
            self.tag_views_changed_by(None);
        }

        moved
    }

    pub fn turned_objects_by_twist(&mut self, point: RegionPoint, anticlockwise_degrees: f32) -> Option<i64> {
        if self.popups_open() || !self.passes_through_at(point) {
            return None;
        }

        let (area_id, _) = area_under(point, &self.viewport_areas())?;
        let key = (self.entry.screen.shown_workspace().map(str::to_owned).unwrap_or_default(), area_id);

        if !turned_objects_by_trackpad(&mut self.melyth, &self.entry.hosts, &key, anticlockwise_degrees) {
            return None;
        }

        self.tag_views_changed_by(None);

        Some(area_id)
    }

    pub fn scroll_viewport(
        &mut self,
        area_id: i64,
        scrolled: ViewportScroll,
        pixel: (f32, f32),
        view_size: (f32, f32),
    ) {
        let Some(view_id) =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)
        else {
            return;
        };

        let engine = &mut self.melyth.engine;
        let Some(view) = self.melyth.views.get_mut(&view_id) else {
            return;
        };

        let at = Vec2::new(pixel.0, pixel.1);

        match scrolled {
            ViewportScroll::Orbit { by_x, by_y } => {
                view.begin_orbit(engine.session(), at, OrbitSettings::default(), OrbitPivot::default());
                view.orbit_to(
                    Vec2::new(at.x + by_x * self.pixels_per_point, at.y + by_y * self.pixels_per_point),
                    false,
                );
                view.end_navigation();
            }
            ViewportScroll::Pan { by_x, by_y } => view.pan(Vec2::new(by_x, by_y), view_size),
            ViewportScroll::PanStep { by_x_pixels, by_y_pixels } => {
                view.pan(Vec2::new(by_x_pixels, by_y_pixels) / self.pixels_per_point.max(1.0), view_size);
            }
            ViewportScroll::Zoom { factor } => {
                let grid_scale = view.grid_scale();

                view.camera.zoom(factor, grid_scale);
            }
            ViewportScroll::ZoomStep { steps_in } => view.zoom_step(steps_in, Some(at)),
        }
    }

    pub fn end_navigation(&mut self, area_id: i64) {
        let Some(view_id) =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)
        else {
            return;
        };

        if let Some(view) = self.melyth.views.get_mut(&view_id) {
            view.end_navigation();
        }
    }

    pub fn tag_view_redraw(&mut self, area_id: i64) {
        let Some(view_id) =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)
        else {
            return;
        };

        if let Some(view) = self.melyth.views.get_mut(&view_id) {
            view.tag_redraw();
        }
    }

    pub fn tag_views_changed_by(&mut self, acting_view: Option<u32>) {
        let before = self.melyth.shown_changes.latest();

        self.melyth.delivered_published_keys();

        let changed = self.melyth.shown_changes.keys_since(before).unwrap_or_default();

        for (view_id, view) in &mut self.melyth.views {
            if Some(*view_id) == acting_view || changed.iter().any(|key| view.reads_key(key.key)) {
                view.tag_redraw();
            }
        }
    }

    pub fn view_census(&self) -> (usize, Vec<u32>, Vec<i64>) {
        let shown: Vec<u32> = self.entry.screen.every_shown_area().filter_map(|area| area.bound_view).collect();
        let areas: Vec<i64> =
            self.entry.screen.every_shown_area().filter(|area| area.bound_view.is_some()).map(|area| area.id).collect();

        (self.melyth.views.len(), shown, areas)
    }

    pub fn viewport_redraw_tags(&self) -> u64 {
        self.melyth.views.values().map(|view| view.redraw_tags()).sum()
    }

    pub fn rendered_viewports(&mut self) -> (usize, usize) {
        let shown: std::collections::BTreeSet<u32> =
            self.entry.screen.every_shown_area().filter_map(|area| area.bound_view).collect();
        let tool = self.viewport_tool_gizmo();
        let edit_tool = self.viewport_edit_tool_gizmo();
        let engine = &mut self.melyth.engine;
        let mut rendered = 0;
        let mut asked = 0;

        for (id, view) in self.melyth.views.iter_mut() {
            if !shown.contains(id) {
                continue;
            }

            view.set_gizmo_tool(tool);

            view.set_edit_tool_gizmo_kind(edit_tool);

            if view.tagged_redraw {
                asked += 1;
            }
            if view.render(engine.session()) {
                rendered += 1;
            }
        }

        (asked, rendered)
    }

    pub(super) fn rendered_viewport_pixels(&mut self) -> Vec<ViewportPixels> {
        let bound: Vec<(PointRect, u32)> = self
            .viewport_areas()
            .into_iter()
            .filter_map(|(area_id, content)| {
                let view_id = self
                    .entry
                    .screen
                    .every_shown_area()
                    .find(|area| area.id == area_id)
                    .and_then(|area| area.bound_view)?;

                Some((content, view_id))
            })
            .collect();
        let engine = &mut self.melyth.engine;
        let views = &mut self.melyth.views;
        let mut shown = Vec::new();

        for (content, view_id) in bound {
            let Some(view) = views.get_mut(&view_id) else {
                continue;
            };
            let Ok(frame) = view.capture_frame(engine.session()) else {
                continue;
            };

            shown.push(ViewportPixels {
                content,
                width_pixels: frame.width,
                height_pixels: frame.height,
                rgba: frame.pixels,
            });
        }

        shown
    }
}

impl InterfaceSession {
    pub fn angle_picked(&mut self, region: &RegionEvent) -> bool {
        if let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, .. } = region
            && modifiers.command
            && self.control_at(*point).is_none()
        {
            self.angle_pick = self.angle_pick_started_at(*point);

            return self.angle_pick.is_some();
        }

        let Some((view_id, pick, from)) = self.angle_pick else { return false };

        match region {
            RegionEvent::PointerMoved { point, .. } => {
                angle_picked_view(&mut self.melyth, view_id, &pick, [point.x - from.x, point.y - from.y]);

                true
            }
            RegionEvent::PointerReleased { .. } => {
                self.angle_pick = None;

                true
            }
            _ => false,
        }
    }

    fn angle_pick_started_at(&mut self, point: RegionPoint) -> Option<(u32, AnglePick, RegionPoint)> {
        let (area_id, content) = area_under(point, &self.viewport_areas())?;
        let view_id =
            self.entry.screen.every_shown_area().find(|area| area.id == area_id).and_then(|area| area.bound_view)?;
        let key = (self.entry.screen.shown_workspace().map(str::to_owned).unwrap_or_default(), area_id);
        let pick = angle_pick_started_by_trackpad(
            &mut self.melyth,
            &self.entry.hosts,
            &key,
            view_id,
            [point.x - content.x, point.y - content.y],
            (content.width, content.height),
        )?;

        Some((view_id, pick, point))
    }
}
