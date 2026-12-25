use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::screen::paint_tally::PaintTally;
use melyth_screen::input::interaction_timings::{
    InteractionKind, InteractionPercentiles, InteractionRecord, InteractionRing,
};

use crate::host_viewport_layers::LayerChanges;

const WORKSPACE_CONTROL: &str = "workspace.";
const PROPERTIES_TAB_CONTROL: &str = ".tab.";
const MENU_CONTROL: &str = ".menu.";
const POPOVER_CONTROL: &str = "popover.";

pub fn interaction_kind_of(event: &RegionEvent, control: Option<&str>) -> Option<InteractionKind> {
    if matches!(event, RegionEvent::KeyPressed { .. }) {
        return Some(InteractionKind::Key);
    }
    if !matches!(event, RegionEvent::PointerPressed { .. }) {
        return None;
    }

    let Some(control) = control else { return Some(InteractionKind::Select) };

    if control.contains(WORKSPACE_CONTROL) {
        return Some(InteractionKind::Workspace);
    }
    if control.contains(PROPERTIES_TAB_CONTROL) {
        return Some(InteractionKind::PropertiesTab);
    }
    if control.contains(MENU_CONTROL) || control.contains(POPOVER_CONTROL) {
        return Some(InteractionKind::MenuOpen);
    }

    Some(InteractionKind::Select)
}

struct StartedInteraction {
    kind: InteractionKind,
    at: Instant,
    worked: Duration,
    tally: PaintTally,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct InteractionBlast {
    pub composes: u64,
    pub areas_relaid: u64,
    pub relaid_square_points: f64,
}

impl InteractionBlast {
    fn between(started: PaintTally, finished: PaintTally) -> Self {
        Self {
            composes: finished.composes.saturating_sub(started.composes),
            areas_relaid: finished.areas_relaid.saturating_sub(started.areas_relaid),
            relaid_square_points: (finished.relaid_square_points - started.relaid_square_points).max(0.0),
        }
    }
}

#[derive(Default)]
pub struct HostInteractionTimings {
    rings: BTreeMap<InteractionKind, InteractionRing>,
    blasts: BTreeMap<InteractionKind, Vec<InteractionBlast>>,
    paint_milliseconds: Vec<f64>,
    started: Option<StartedInteraction>,
    tally: PaintTally,
    layers: LayerChanges,
    viewport_renders: u64,
    viewport_redraws_asked: u64,
    redraw_tags_at_reset: Option<u64>,
    redraw_tags_now: u64,
    turns: u64,
}

impl HostInteractionTimings {
    pub fn began(&mut self, kind: InteractionKind, tally: PaintTally) {
        self.started = Some(StartedInteraction { kind, at: Instant::now(), worked: Duration::ZERO, tally });
    }

    pub fn worked(&mut self, took: Duration) {
        if let Some(started) = self.started.as_mut() {
            started.worked += took;
        }
    }

    pub fn finished(&mut self, engine: Duration, paint: Duration, tally: PaintTally) {
        self.paint_milliseconds.push(paint.as_secs_f64() * 1000.0);
        self.tally = tally;

        let Some(started) = self.started.take() else { return };

        let latency = started.at.elapsed().as_secs_f64() * 1000.0;
        let worked = (started.worked + paint).as_secs_f64() * 1000.0;
        let record = InteractionRecord::new(None, latency, worked, engine.as_secs_f64() * 1000.0);
        let blast = InteractionBlast::between(started.tally, tally);

        self.blasts.entry(started.kind).or_default().push(blast);
        self.rings.entry(started.kind).or_default().add(record);
    }

    pub fn waiting(&self) -> bool {
        self.started.is_some()
    }

    pub fn tally(&self) -> PaintTally {
        self.tally
    }

    pub fn noted_layers(&mut self, layers: LayerChanges) {
        self.layers = layers;
    }

    pub fn layer_changes(&self) -> LayerChanges {
        self.layers
    }

    pub fn noted_turn(&mut self, asked: usize, viewport_renders: usize, redraw_tags: u64) {
        self.turns += 1;
        self.viewport_redraws_asked += asked as u64;
        self.viewport_renders += viewport_renders as u64;
        self.redraw_tags_now = redraw_tags;
        self.redraw_tags_at_reset.get_or_insert(redraw_tags);
    }

    pub fn redraw_tags(&self) -> u64 {
        self.redraw_tags_now.saturating_sub(self.redraw_tags_at_reset.unwrap_or(self.redraw_tags_now))
    }

    pub fn viewport_redraws_asked(&self) -> u64 {
        self.viewport_redraws_asked
    }

    pub fn viewport_renders(&self) -> u64 {
        self.viewport_renders
    }

    pub fn turns(&self) -> u64 {
        self.turns
    }

    pub fn paint_percentiles(&self) -> Option<InteractionPercentiles> {
        InteractionPercentiles::of_samples(&self.paint_milliseconds)
    }

    pub fn blasts_of(&self, kind: InteractionKind) -> Vec<InteractionBlast> {
        self.blasts.get(&kind).cloned().unwrap_or_default()
    }

    pub fn kinds(&self) -> Vec<(InteractionKind, InteractionRing)> {
        self.rings.iter().map(|(kind, ring)| (*kind, ring.clone())).collect()
    }

    pub fn forgotten(&mut self) {
        self.rings.clear();
        self.blasts.clear();
        self.paint_milliseconds.clear();
        self.tally = PaintTally::default();
        self.layers = LayerChanges::default();
        self.viewport_renders = 0;
        self.viewport_redraws_asked = 0;
        self.redraw_tags_at_reset = Some(self.redraw_tags_now);
        self.turns = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface_draw::point_rect::RegionPoint;
    use melyth_interface::hit_path::region_event::KeyModifiers;
    use melyth_interface::hit_path::region_event::LogicalPointerButton;

    fn pressed() -> RegionEvent {
        RegionEvent::PointerPressed {
            point: RegionPoint { x: 0.0, y: 0.0 },
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
            clicks: 1,
        }
    }

    #[test]
    fn a_press_is_named_by_the_control_it_lands_on() {
        assert_eq!(
            interaction_kind_of(&pressed(), Some("top_bar.-1.workspace.layout")),
            Some(InteractionKind::Workspace)
        );
        assert_eq!(
            interaction_kind_of(&pressed(), Some("properties.-4.tab.render")),
            Some(InteractionKind::PropertiesTab)
        );
        assert_eq!(
            interaction_kind_of(&pressed(), Some("viewport.1.header.menu.VIEW3D_MT_view")),
            Some(InteractionKind::MenuOpen)
        );
        assert_eq!(interaction_kind_of(&pressed(), None), Some(InteractionKind::Select));
    }

    #[test]
    fn a_key_is_its_own_kind_and_a_move_is_no_interaction() {
        let typed = RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: KeyModifiers::default() };
        let moved =
            RegionEvent::PointerMoved { point: RegionPoint { x: 0.0, y: 0.0 }, modifiers: KeyModifiers::default() };

        assert_eq!(interaction_kind_of(&typed, None), Some(InteractionKind::Key));
        assert_eq!(interaction_kind_of(&moved, None), None);
    }

    #[test]
    fn a_finished_interaction_keeps_its_latency_and_its_engine_share() {
        let mut timings = HostInteractionTimings::default();

        timings.began(InteractionKind::Key, PaintTally::default());
        timings.worked(Duration::from_micros(400));
        timings.finished(Duration::from_micros(100), Duration::from_micros(200), PaintTally::default());

        let kinds = timings.kinds();
        let (kind, ring) = kinds.first().expect("one kind was recorded");

        assert_eq!(*kind, InteractionKind::Key);
        assert_eq!(ring.records.len(), 1);
        assert!(ring.records[0].work_milliseconds >= 0.6, "{:?}", ring.records[0]);
        assert!(!timings.waiting());
    }
}
