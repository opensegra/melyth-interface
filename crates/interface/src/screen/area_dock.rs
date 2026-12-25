use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::popup::asset_shelf_dock_region::AssetShelfDockRegion;
use crate::popup::asset_shelf_region::snapped_dock_height_points;
use crate::popup::asset_shelf_spec::AssetShelfSpec;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_draw::region_blend::RegionBlend;

use crate::screen::draw_list_translation::{append_translated, command_in_screen, moved_event, translated_targets};
use melyth_foundation::data_block_store::Store;

pub const DOCK_DEFAULT_HEIGHT_POINTS: f32 = 120.0;
pub const DOCK_KEEPS_AREA_POINTS: f32 = 64.0;

pub struct AreaDock {
    region: AssetShelfDockRegion,
    revision: u64,
    pub height_points: f32,
    pressed: bool,
    translated: Option<Vec<DrawItem>>,
    targets: Store<HitTarget>,
    blend: Option<RegionBlend>,
    hides: bool,
}

impl AreaDock {
    pub fn new(spec: AssetShelfSpec, revision: u64, height_points: f32) -> Self {
        let height_points = snapped_dock_height_points(&spec, height_points);

        Self {
            region: AssetShelfDockRegion::new(spec),
            revision,
            height_points,
            pressed: false,
            translated: None,
            targets: Store::new(),
            blend: Some(RegionBlend::starting(false)),
            hides: false,
        }
    }

    pub fn start_hiding(&mut self) {
        self.blend = Some(RegionBlend::starting(true));
        self.hides = true;
    }

    pub fn is_blending(&self) -> bool {
        self.blend.is_some()
    }

    pub fn is_hiding(&self) -> bool {
        self.hides
    }

    pub fn step_blend(&mut self) -> bool {
        let Some(blend) = self.blend else { return false };

        self.blend = blend.stepped();

        true
    }

    pub fn snapped_height_points(&self, requested_points: f32) -> f32 {
        snapped_dock_height_points(self.region.shelf().spec(), requested_points)
    }

    pub fn shelf_id(&self) -> Option<&str> {
        self.region.shelf().spec().shelf.as_deref()
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn adopt(&mut self, spec: AssetShelfSpec, revision: u64, rect: PointRect) {
        self.region.adopt(spec, rect.width, rect.height);
        self.revision = revision;
        self.translated = None;

        if self.hides {
            self.blend = Some(RegionBlend::starting(false));
            self.hides = false;
        }
    }

    pub fn resize_to(&mut self, rect: PointRect, pixels_per_point: f32) {
        self.region.respond(&RegionEvent::Resized {
            width_points: rect.width,
            height_points: rect.height,
            pixels_per_point,
        });
        self.translated = None;
    }

    pub fn takes(&self, rect: PointRect, event: &RegionEvent) -> bool {
        self.pressed || event_point(event).is_some_and(|point| rect.contains(point))
    }

    pub fn respond(&mut self, rect: PointRect, event: &RegionEvent) -> RegionReply {
        match event {
            RegionEvent::PointerPressed { .. } => self.pressed = true,
            RegionEvent::PointerReleased { .. } => self.pressed = false,
            _ => {}
        }

        let mut answered = self.region.respond(&moved_event(event, RegionPoint { x: -rect.x, y: -rect.y }));

        answered.commands = answered.commands.into_iter().map(|command| command_in_screen(command, rect)).collect();
        if answered.redraw {
            self.translated = None;
        }

        answered
    }

    pub fn forget_painting(&mut self) {
        self.region.forget_painting();
        self.translated = None;
    }

    pub fn needs_paint(&self) -> bool {
        self.translated.is_none() || self.region.needs_paint()
    }

    pub fn note_painted(&mut self) {
        self.region.note_painted();
    }

    pub fn append_items(&mut self, rect: PointRect, target: &mut Vec<DrawItem>, atlas: &mut TextMeasure) {
        if self.needs_paint() {
            let mut items = Vec::new();
            let (draw, hits) = self.region.laid_out(atlas);

            append_translated(&mut items, draw, rect);
            self.targets = translated_targets(&hits.targets, rect).into();
            self.translated = Some(items);
        }

        let Some(items) = &self.translated else { return };

        match self.blend {
            Some(blend) => target.extend(items.iter().map(|drawn| drawn.faded_by(blend.alpha()))),
            None => target.extend_from_slice(items),
        }
    }

    pub fn targets(&self) -> &[HitTarget] {
        &self.targets
    }

    pub fn target_with_control(&self, control_id: &str) -> Option<&HitTarget> {
        self.targets.by_name(control_id)
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.region.hovered_tooltip()
    }
}

pub fn resized_height(commands: &[RegionCommand]) -> Option<f32> {
    commands.iter().rev().find_map(|command| match command {
        RegionCommand::ResizeRegion { height_points } => Some(*height_points),
        _ => None,
    })
}

fn event_point(event: &RegionEvent) -> Option<RegionPoint> {
    match event {
        RegionEvent::PointerMoved { point, .. }
        | RegionEvent::PointerPressed { point, .. }
        | RegionEvent::PointerReleased { point, .. }
        | RegionEvent::Scrolled { point, .. }
        | RegionEvent::ModifiedScroll { point, .. }
        | RegionEvent::Magnified { point, .. } => Some(*point),
        _ => None,
    }
}
