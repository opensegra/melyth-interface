use crate::hit_path::hit_list::HitTarget;
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::popup::tooltip_spec::TooltipSpec;
use crate::popup::tooltip_timing::{TooltipPass, TooltipResting, TooltipTiming};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::screen::screen_reply::TooltipPopupRequest;
use crate::screen::silent_control_words::words_of_silent_control;

pub struct HoveredControl {
    pub area: i64,
    pub control: PointRect,
    pub spec: TooltipSpec,
}

pub fn hovered_control_of(area: i64, target: &HitTarget) -> Option<HoveredControl> {
    let said = target.tooltip.as_deref().map(str::trim).filter(|text| !text.is_empty());
    let label = target.label.as_deref().map(str::trim).filter(|text| !text.is_empty());
    let is_silent = said.is_none() && label.is_none();
    let recorded = if is_silent { Some(words_of_silent_control(target)?) } else { None };

    let label = label.or(recorded.as_ref().map(|words| words.label.as_str()));
    let said = said.or(recorded.as_ref().and_then(|words| words.description.as_deref()));

    let spec = TooltipSpec {
        control_id: target.control_id.clone(),
        label: label.map(str::to_owned),
        drawn_text: target.drawn_text.clone(),
        description: said.map(str::to_owned),
        shown_value: target.shown_value(),
        has_quick_tooltip: label.is_some() && target.drawn_text.trim().is_empty(),
        ..TooltipSpec::default()
    };

    Some(HoveredControl { area, control: target.rect, spec })
}

fn resting_of(spec: &TooltipSpec, is_forced: bool) -> TooltipResting<'_> {
    TooltipResting {
        control_id: &spec.control_id,
        has_something_to_say: spec.has_something_to_say(),
        shows_quick_label_first: spec.has_quick_tooltip,
        is_tall_label: spec.is_tall_label,
        is_forced,
    }
}

fn spec_rect_of(rect: PointRect) -> SpecRect {
    SpecRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height }
}

#[derive(Default)]
pub struct ScreenTooltips {
    timing: TooltipTiming,
    resting: Option<HoveredControl>,
    requested: Option<TooltipPass>,
}

impl ScreenTooltips {
    pub fn note_showing_tooltips(&mut self, shows_tooltips: bool) {
        self.timing.note_showing_tooltips(shows_tooltips);
    }

    pub fn note_pressed(&mut self, now_seconds: f64) {
        self.timing.note_dragging(true);
        self.timing.hold_until_movement(now_seconds);

        self.resting = None;
        self.requested = None;
    }

    pub fn note_released(&mut self) {
        self.timing.note_dragging(false);
    }

    pub fn note_hover(
        &mut self,
        hovered: Option<HoveredControl>,
        pointer: RegionPoint,
        is_forced: bool,
        now_seconds: f64,
    ) {
        let moved_away_from_rest = self.timing.note_pointer(pointer, now_seconds);

        let Some(hovered) = hovered else {
            self.leave(now_seconds);

            return;
        };

        let rests_on_it =
            self.resting.as_ref().is_some_and(|resting| resting.spec.control_id == hovered.spec.control_id);

        if rests_on_it {
            if moved_away_from_rest {
                self.requested = None;
            }

            self.resting = Some(hovered);

            return;
        }

        let armed = self.timing.enter(resting_of(&hovered.spec, is_forced), pointer, now_seconds);

        self.requested = None;
        self.resting = armed.then_some(hovered);
    }

    pub fn leave(&mut self, now_seconds: f64) {
        self.timing.leave(now_seconds);

        self.resting = None;
        self.requested = None;
    }

    pub fn is_timing(&self) -> bool {
        self.timing.is_armed() && self.requested != Some(TooltipPass::Full)
    }

    pub fn settled(&mut self, window: PointRect, now_seconds: f64) -> Option<TooltipPopupRequest> {
        let resting = self.resting.as_ref()?;
        let pass = self.timing.settle(now_seconds)?;

        if self.requested == Some(pass) {
            return None;
        }

        let mut tooltip = resting.spec.clone();

        tooltip.label_only = pass == TooltipPass::QuickLabel;
        self.requested = Some(pass);

        Some(TooltipPopupRequest {
            area: resting.area,
            control_id: tooltip.control_id.clone(),
            spec: PopupSpec {
                anchor: spec_rect_of(resting.control),
                confine: spec_rect_of(window),
                placement: PopupPlacement::default(),
                opened_seconds: now_seconds,
                closes_on_leave: false,
                anchor_shows_text: false,
                content: PopupContent::Tooltip(tooltip),
            },
        })
    }
}
