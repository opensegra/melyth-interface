use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_interface_draw::draw_list::{DrawItem, DrawList};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::screen::draw_list_translation::{append_translated, pointer_point_of, translated_targets};
use crate::viewport_chrome::operation_surface::{OperationSurfacePlace, lay_out_operation_surface};
use crate::viewport_chrome::panel_surface::PanelSurface;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

pub struct AreaOperationPanel {
    snapshot: ViewportChromeSnapshot,
    revision: u64,
    surface: PanelSurface,
    theme: DrawnTheme,
    translated: Option<Vec<DrawItem>>,
    targets: Store<HitTarget>,
}

impl AreaOperationPanel {
    pub fn new(panels: ViewportPanelsSnapshot, revision: u64) -> Self {
        let mut theme = default_theme();

        theme.follow_drawn();

        Self {
            snapshot: ViewportChromeSnapshot { panels, ..ViewportChromeSnapshot::default() },
            revision,
            surface: PanelSurface::new(),
            theme,
            translated: None,
            targets: Store::new(),
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn adopt(&mut self, panels: ViewportPanelsSnapshot, revision: u64) -> bool {
        self.revision = revision;
        if self.snapshot.panels == panels {
            return false;
        }

        self.snapshot.panels = panels;
        self.translated = None;

        true
    }

    pub fn takes(&self, event: &RegionEvent) -> bool {
        if self.surface.is_capturing() {
            return true;
        }

        match event {
            RegionEvent::ColourChosen { control_id, .. }
            | RegionEvent::MenuChosen { control_id, .. }
            | RegionEvent::MenuDismissed { control_id } => self.target_with_control(control_id).is_some(),
            _ => pointer_point_of(event).is_some_and(|point| self.surface.contains(point)),
        }
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut answered = self.surface.respond(event);

        if answered.redraw || !answered.commands.is_empty() {
            self.translated = None;
            answered.redraw = true;
        }

        answered
    }

    pub fn forget_pointer(&mut self) -> bool {
        if self.surface.states().hovered.is_none() {
            return false;
        }

        self.surface.respond(&RegionEvent::PointerLeft);
        self.translated = None;

        true
    }

    pub fn contains(&self, point: RegionPoint) -> bool {
        self.surface.contains(point)
    }

    pub fn forget_layout(&mut self) {
        self.translated = None;
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.translated = None;
    }

    pub fn needs_paint(&self) -> bool {
        self.translated.is_none()
    }

    pub fn append_items(
        &mut self,
        content: PointRect,
        area: PointRect,
        target: &mut Vec<DrawItem>,
        atlas: &mut TextMeasure,
    ) {
        if self.translated.is_none() {
            let mut draw = DrawList { background: None, items: Vec::new() };
            let mut items = Vec::new();
            let place = OperationSurfacePlace { snapshot: &self.snapshot, area, theme: &self.theme };

            lay_out_operation_surface(&mut self.surface, &place, atlas, &mut draw);
            append_translated(&mut items, &draw, content);
            self.targets = translated_targets(&self.surface.hits().targets, content).into();
            self.translated = Some(items);
        }

        if let Some(items) = &self.translated {
            target.extend_from_slice(items);
        }
    }

    pub fn targets(&self) -> &[HitTarget] {
        &self.targets
    }

    pub fn target_with_control(&self, control_id: &str) -> Option<&HitTarget> {
        self.targets.by_name(control_id)
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.surface.states().hovered?;

        self.targets.iter().find(|target| target.widget == hovered)?.tooltip.as_deref()
    }
}
