use std::collections::HashMap;

use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::panels::properties_content::PropertiesContent;
use crate::region::interface_region::InterfaceRegion;
use crate::region::live_property::LiveProperty;
use crate::tree::widget_reads::WidgetReads;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::media_painter::MediaPainter;

fn moved_point(point: RegionPoint, by: RegionPoint) -> RegionPoint {
    RegionPoint { x: point.x + by.x, y: point.y + by.y }
}

fn moved_target(target: &HitTarget, by: RegionPoint) -> HitTarget {
    let rect = PointRect::new(target.rect.x + by.x, target.rect.y + by.y, target.rect.width, target.rect.height);

    HitTarget { rect, ..target.clone() }
}

fn moved_event(event: &RegionEvent, by: RegionPoint) -> RegionEvent {
    let mut moved = event.clone();

    match &mut moved {
        RegionEvent::PointerMoved { point, .. }
        | RegionEvent::PointerPressed { point, .. }
        | RegionEvent::PointerReleased { point, .. }
        | RegionEvent::Scrolled { point, .. }
        | RegionEvent::ModifiedScroll { point, .. }
        | RegionEvent::Magnified { point, .. } => *point = moved_point(*point, by),
        RegionEvent::PointerLeft
        | RegionEvent::ColourChosen { .. }
        | RegionEvent::KeyPressed { .. }
        | RegionEvent::TextTyped { .. }
        | RegionEvent::Resized { .. }
        | RegionEvent::MenuChosen { .. }
        | RegionEvent::MenuDismissed { .. } => {}
    }

    moved
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PanelSide {
    #[default]
    Sidebar,
    Toolbar,
}

#[derive(Clone)]
pub struct SidebarPanels {
    panels: InterfaceRegion,
    rect: PointRect,
    tab: String,
}

impl SidebarPanels {
    pub fn new() -> Self {
        Self { panels: InterfaceRegion::new(0.0, 0.0), rect: PointRect::default(), tab: String::new() }
    }

    pub fn tab(&self) -> &str {
        &self.tab
    }

    pub fn show_tab(&mut self, tab: &str) -> bool {
        if self.tab == tab {
            return false;
        }

        self.tab = tab.to_owned();

        self.panels.show_tab(tab)
    }

    pub fn place(&mut self, rect: PointRect) {
        if rect == self.rect {
            return;
        }

        self.rect = rect;
        self.panels.resize(rect.width, rect.height);
    }

    pub fn adopt_content(&mut self, content: &PropertiesContent) -> bool {
        self.panels.adopt_content(content)
    }

    pub fn property_paths(&self) -> &[String] {
        self.panels.property_paths()
    }

    pub fn needs_values(&self, revision: u64) -> bool {
        self.panels.needs_values(revision)
    }

    pub fn adopt_values(&mut self, revision: u64, live: HashMap<String, LiveProperty>) {
        self.panels.adopt_values(revision, live);
    }

    pub fn edits_a_field(&self) -> bool {
        self.panels.edits_a_field()
    }

    pub fn needs_paint(&self) -> bool {
        self.panels.needs_paint()
    }

    pub(crate) fn widget_reads(&self) -> impl Iterator<Item = &WidgetReads> {
        self.panels.kept_region().widget_reads().iter()
    }

    pub fn contains(&self, point: RegionPoint) -> bool {
        self.rect.contains(point)
    }

    fn origin(&self) -> RegionPoint {
        RegionPoint { x: self.rect.x, y: self.rect.y }
    }

    pub fn append_into(&mut self, painter: &mut MediaPainter<'_>) {
        if self.rect.width <= 0.0 || self.rect.height <= 0.0 {
            return;
        }

        let origin = self.origin();
        let laid = self.panels.laid_out(painter.atlas);
        let background = laid.draw.background;
        let items: Vec<_> = laid.draw.items.iter().map(|drawn| drawn.moved_by(origin)).collect();
        let targets: Vec<_> = laid.hits.targets.iter().map(|target| moved_target(target, origin)).collect();

        if let Some(background) = background {
            painter.push_flat_box(self.rect, background);
        }

        painter.push_clip(self.rect);
        for draw_item in items {
            painter.push_item(draw_item);
        }

        for target in targets {
            painter.push_hit(target);
        }

        painter.pop_clip();
        self.panels.note_painted();
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let origin = self.origin();
        let local = moved_event(event, RegionPoint { x: -origin.x, y: -origin.y });

        self.panels.respond(&local)
    }
}
