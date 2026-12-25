use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::region::draw_translation::moved_event;
use crate::region::interface_region::InterfaceRegion;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::image_area_settings::SidebarTab;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::image_editor::sidebar_layout::{shown_sidebar_tab, sidebar_body};
use crate::image_editor::tool_panels::{event_point, moved_command};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

impl ImageEditorRegion {
    pub fn shows_tool_panels(&self) -> bool {
        let settings = &self.settings;

        !self.is_uv_editor
            && settings.shows_sidebar
            && shown_sidebar_tab(&self.snapshot, settings) == SidebarTab::Tool
            && settings.mode(self.snapshot.in_texture_paint) == ImageEditorMode::Paint
    }

    pub fn tool_panels_mut(&mut self) -> Option<&mut InterfaceRegion> {
        if !self.shows_tool_panels() {
            return None;
        }

        self.forget_layout();

        Some(&mut self.tool_panels)
    }

    pub fn tool_panels_rect(&self) -> Option<PointRect> {
        let sidebar = self.geometry().sidebar?;

        self.shows_tool_panels().then(|| sidebar_body(sidebar))
    }

    fn owns_control(&self, control_id: &str) -> bool {
        self.tool_panels.targets().iter().any(|target| target.control_id == control_id)
    }

    pub fn respond_in_tool_panels(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let rect = self.tool_panels_rect()?;
        let routed = match event {
            RegionEvent::MenuChosen { control_id, .. }
            | RegionEvent::MenuDismissed { control_id }
            | RegionEvent::ColourChosen { control_id, .. } => self.owns_control(control_id),
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } => self.tool_panels_focused,
            RegionEvent::PointerPressed { point, .. } => {
                self.tool_panels_focused = rect.contains(*point);
                self.tool_panels_focused
            }
            RegionEvent::PointerReleased { .. } => self.tool_panels_focused,
            _ => event_point(event).is_some_and(|point| rect.contains(point)),
        };
        if !routed {
            return None;
        }

        let to_local = RegionPoint { x: -rect.x, y: -rect.y };
        let to_region = RegionPoint { x: rect.x, y: rect.y };
        let mut reply = self.tool_panels.respond(&moved_event(event, to_local));

        reply.commands = reply.commands.into_iter().map(|command| moved_command(command, to_region)).collect();
        if reply.redraw || self.tool_panels.needs_paint() {
            self.forget_layout();
            reply.redraw = true;
        }

        Some(reply)
    }
}
