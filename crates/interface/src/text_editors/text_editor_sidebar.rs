use std::collections::HashMap;

use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::panels::properties_content::PropertiesContent;
use crate::region::draw_translation::{moved_event, moved_item, moved_target};
use crate::region::interface_region::InterfaceRegion;
use crate::region::live_property::LiveProperty;
use crate::tree::widget_reads::WidgetReads;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::text_editors::editor_painter::EditorPainter;

pub const TEXT_SIDEBAR_TAB: &str = "sidebar.text.text";

fn text_sidebar_content() -> PropertiesContent {
    PropertiesContent {
        owner_roots: vec![
            ("SpaceTextEditor".to_owned(), "SpaceTextEditor".to_owned()),
            ("Text".to_owned(), "Text".to_owned()),
        ],
        ..PropertiesContent::default()
    }
}

#[derive(Clone)]
pub struct TextSidebar {
    panels: InterfaceRegion,
    rect: PointRect,
    editing_text: bool,
    read_revision: Option<u64>,
    asked_field: Option<String>,
}

impl TextSidebar {
    pub fn new() -> Self {
        let mut panels = InterfaceRegion::new(0.0, 0.0);

        panels.adopt_content(&text_sidebar_content());
        panels.show_tab(TEXT_SIDEBAR_TAB);

        Self { panels, rect: PointRect::default(), editing_text: false, read_revision: None, asked_field: None }
    }

    pub fn place(&mut self, rect: PointRect) {
        if rect == self.rect {
            return;
        }

        self.rect = rect;
        self.panels.resize(rect.width, rect.height);
    }

    pub fn property_paths(&self) -> &[String] {
        self.panels.property_paths()
    }

    pub fn needs_values(&self, revision: u64) -> bool {
        self.panels.needs_values(revision)
    }

    pub fn adopt_values(&mut self, revision: u64, live: HashMap<String, LiveProperty>) {
        self.read_revision = Some(revision);
        self.panels.adopt_values(revision, live);
    }

    pub fn adopt_view_rows(&mut self, rows: HashMap<String, LiveProperty>) {
        let Some(revision) = self.read_revision else { return };

        self.panels.adopt_changed_values(revision, rows);
    }

    pub fn ask_to_edit(&mut self, panel: &str, path: &str) {
        self.panels.open_panel(panel);
        self.asked_field = Some(path.to_owned());
        self.editing_text = true;
    }

    fn start_asked_field(&mut self, painter: &mut EditorPainter<'_>) {
        let Some(path) = self.asked_field.take() else { return };

        self.panels.laid_out(painter.atlas);

        let reply = self.panels.edit_field_at(&path);

        self.editing_text = !reply.commands.is_empty();
    }

    pub(super) fn widget_reads(&self) -> impl Iterator<Item = &WidgetReads> {
        self.panels.kept_region().widget_reads().iter()
    }

    pub fn needs_paint(&self) -> bool {
        self.panels.needs_paint()
    }

    pub fn contains(&self, point: RegionPoint) -> bool {
        self.rect.contains(point)
    }

    pub fn is_editing_text(&self) -> bool {
        self.editing_text
    }

    pub fn panel_titles(&self) -> Vec<&str> {
        self.panels.panel_titles()
    }

    fn origin(&self) -> RegionPoint {
        RegionPoint { x: self.rect.x, y: self.rect.y }
    }

    pub fn append_into(&mut self, painter: &mut EditorPainter<'_>) {
        if self.rect.width <= 0.0 || self.rect.height <= 0.0 {
            return;
        }

        self.start_asked_field(painter);

        let origin = self.origin();
        let laid = self.panels.laid_out(painter.atlas);
        let background = laid.draw.background;
        let items: Vec<_> = laid.draw.items.iter().map(|drawn| moved_item(drawn, origin)).collect();
        let targets: Vec<_> = laid.hits.targets.iter().map(|target| moved_target(target, origin)).collect();

        if let Some(background) = background {
            painter.push_fill(self.rect, background);
        }

        painter.push_clip(self.rect);
        for drawn in items {
            painter.push_item(drawn);
        }

        painter.pop_clip();
        for target in targets {
            painter.push_embedded_target(target);
        }

        self.panels.note_painted();
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let origin = self.origin();
        let local = moved_event(event, RegionPoint { x: -origin.x, y: -origin.y });
        let reply = self.panels.respond(&local);

        for command in &reply.commands {
            match command {
                RegionCommand::StartTextEditing { .. } => self.editing_text = true,
                RegionCommand::EndTextEditing => self.editing_text = false,
                _ => {}
            }
        }

        reply
    }
}

impl Default for TextSidebar {
    fn default() -> Self {
        Self::new()
    }
}
