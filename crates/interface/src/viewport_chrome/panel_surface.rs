use crate::fields::panel_field::PanelField;
use std::collections::{HashMap, HashSet};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetStates};
use crate::hit_path::property_standing::PropertyStanding;
use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::standings_by_widget;
use crate::panel_column_drag::sorted_panels::sort_panels;
use crate::panel_column_drag::{PanelColumnDrag, PanelDragAnswer};
use crate::tree::kept_region::{KeptRegion, RegionInputs};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::panels::panel_row::{PanelLayout, RegionLayout};
use crate::viewport_chrome::setting_path::{SettingChange, SettingOwner};

pub const LIST_EXCLUSIVE_CHOICE: &str = "exclusive";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelSurface {
    behaviour: WidgetBehaviour,
    toggled_panels: HashSet<String>,
    scroll_y_points: f32,
    rect: PointRect,
    hits: HitList,
    content_height_points: f32,
    extends_lists: bool,
    placed_by_hand: bool,
    reordering: PanelReordering,
    panels_drag: PanelColumnDrag,
    kept: KeptRegion,
    measured: std::cell::RefCell<KeptRegion>,
}

impl PanelSurface {
    pub fn kept_region(&self) -> &crate::tree::kept_region::KeptRegion {
        &self.kept
    }

    pub fn new() -> Self {
        Self::default()
    }

    pub fn reordered_by_grip() -> Self {
        Self { reordering: PanelReordering::ByGrip, ..Self::default() }
    }

    pub fn rect(&self) -> PointRect {
        self.rect
    }

    pub fn hits(&self) -> &HitList {
        &self.hits
    }

    pub fn states(&self) -> &WidgetStates {
        self.behaviour.states()
    }

    pub fn adopt_standings(&mut self, standings: &HashMap<String, PropertyStanding>) {
        self.behaviour.adopt_standings(standings_by_widget(standings));
    }

    pub fn edit_named_field(&mut self, control_id: &str) -> RegionReply {
        self.behaviour.edit_named_field(control_id, &self.hits)
    }

    pub fn content_height_points(&self) -> f32 {
        self.content_height_points
    }

    pub fn hide(&mut self) {
        self.rect = PointRect::default();
        self.hits.targets.clear();
    }

    pub fn contains(&self, point: RegionPoint) -> bool {
        if self.placed_by_hand {
            return self.hits.targets.iter().any(|target| target.rect.contains(point));
        }

        self.rect.contains(point)
    }

    fn drag_panel(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let Self { hits, panels_drag, .. } = self;
        let answer = panels_drag.respond(event, hits)?;

        Some(RegionReply {
            redraw: answer != PanelDragAnswer::Hovering,
            cursor: PanelColumnDrag::cursor(answer),
            ..RegionReply::default()
        })
    }

    pub fn panel_order(&self) -> &[String] {
        self.panels_drag.order()
    }

    pub fn restore_panel_order(&mut self, order: Vec<String>) {
        self.panels_drag.restore(order);
    }

    pub fn ordered_panels(&self, layout: &RegionLayout) -> RegionLayout {
        let mut sorted = layout.clone();

        sort_panels(&mut sorted, &self.panels_drag);

        sorted
    }

    pub fn adopt_targets(&mut self, targets: Vec<HitTarget>) {
        self.rect = targets.iter().map(|target| target.rect).reduce(bounding_rect).unwrap_or_default();
        self.hits = HitList { targets: targets.into() };
        self.placed_by_hand = true;
    }

    pub fn is_capturing(&self) -> bool {
        let states = self.behaviour.states();

        states.pressed.is_some() || states.dragging.is_some() || states.editing.widget.is_some()
    }

    pub fn is_panel_closed(&self, panel: &PanelLayout) -> bool {
        panel.closed != self.toggled_panels.contains(&panel.id)
    }

    pub fn measure_height_at(
        &self,
        layout: &RegionLayout,
        width_points: f32,
        theme: &InterfaceTheme,
        atlas: &mut TextMeasure,
    ) -> f32 {
        let shown = self.with_toggled_panels(layout);
        let view = RegionView { width_points: width_points.max(1.0), height_points: 0.0, scroll_y_points: 0.0 };
        let empty = HashMap::new();
        let states = WidgetStates::default();
        let inputs = RegionInputs {
            layout: &shown,
            values: &empty,
            states: &states,
            theme,
            view: &view,
            reordering: self.reordering,
        };

        let mut measured = self.measured.borrow_mut();

        measured.laid_out(inputs, atlas).content_height_points
    }

    pub fn lay_out_into(&mut self, placement: SurfacePlacement<'_>, atlas: &mut TextMeasure, draw: &mut DrawList) {
        let shown = self.with_toggled_panels(placement.layout);
        let rect = placement.rect;
        let view =
            RegionView { width_points: rect.width, height_points: rect.height, scroll_y_points: self.scroll_y_points };
        let inputs = RegionInputs {
            layout: &shown,
            values: placement.values,
            states: self.behaviour.states(),
            theme: placement.theme,
            view: &view,
            reordering: self.reordering,
        };
        let laid_out = self.kept.laid_out(inputs, atlas);
        let by = RegionPoint { x: rect.x, y: rect.y };
        let content_height_points = laid_out.content_height_points;
        let mut hits = laid_out.hits.clone();

        draw.items.extend(laid_out.draw.items.iter().map(|drawn| drawn.moved_by(by)));
        self.rect = rect;
        self.placed_by_hand = false;
        self.content_height_points = content_height_points;
        self.clamp_scroll();

        for target in &mut hits.targets {
            target.rect = moved_rect(target.rect, rect.x, rect.y);
        }

        self.hits = hits;
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(reply) = self.drag_panel(event) {
            return reply;
        }
        if let RegionEvent::PointerPressed { modifiers, .. } = event {
            self.extends_lists = modifiers.shift;
        }

        let mut reply = self.behaviour.respond(event, &self.hits);
        let scrolled = self.behaviour.take_scroll();

        if scrolled != 0.0 {
            self.scroll_y_points -= scrolled;
            self.clamp_scroll();
        }

        let commands = std::mem::take(&mut reply.commands);

        for command in commands {
            match command {
                RegionCommand::TogglePanel { id } => {
                    if !self.toggled_panels.remove(&id) {
                        self.toggled_panels.insert(id);
                    }

                    reply.redraw = true;
                }
                RegionCommand::SetProperty { field: path, value: shown_value, gesture } => {
                    reply.commands.push(self.routed_property(path, shown_value, gesture));
                }
                RegionCommand::RunOperator { operation } => reply.commands.push(self.routed_operator(operation)),
                other => reply.commands.push(other),
            }
        }

        reply
    }

    fn routed_operator(&self, operation: crate::hit_path::pressed_operation::PressedOperation) -> RegionCommand {
        let parsed = match &operation {
            crate::hit_path::pressed_operation::PressedOperation::Setting(change)
            | crate::hit_path::pressed_operation::PressedOperation::Chrome(
                crate::viewport_chrome::chrome_command::ChromeCommand::ChangeSetting { change },
            ) => Some(change.clone()),
            _ => None,
        };

        match parsed {
            Some(change) if change.value == ShownValue::Flag(true) => {
                self.routed_property(PanelField::of(change.path), change.value, change.gesture)
            }
            _ => RegionCommand::RunOperator { operation },
        }
    }

    fn routed_property(&self, field: PanelField, shown_value: ShownValue, gesture: Option<u64>) -> RegionCommand {
        if !SettingOwner::parse(field.path()).is_chrome_owned() {
            return RegionCommand::SetProperty { field, value: shown_value, gesture };
        }

        let path = field.into_path();
        let is_member = path.contains(crate::viewport_chrome::setting_path::LIST_MEMBER_SEPARATOR);
        let routed_value = match shown_value {
            ShownValue::Flag(true) if is_member && !self.extends_lists => {
                ShownValue::Choice(LIST_EXCLUSIVE_CHOICE.to_owned())
            }
            other => other,
        };

        RegionCommand::RunOperator { operation: (SettingChange { path, value: routed_value, gesture }).into() }
    }

    fn clamp_scroll(&mut self) {
        let most = (self.content_height_points - self.rect.height).max(0.0);

        self.scroll_y_points = self.scroll_y_points.clamp(0.0, most);
    }

    fn with_toggled_panels(&self, layout: &RegionLayout) -> RegionLayout {
        let mut shown = layout.clone();

        for panel in &mut shown.panels {
            self.apply_toggles(panel);
        }

        shown
    }

    fn apply_toggles(&self, panel: &mut PanelLayout) {
        panel.closed = self.is_panel_closed(panel);
        for child in &mut panel.children {
            self.apply_toggles(child);
        }
    }
}

pub struct SurfacePlacement<'inputs> {
    pub layout: &'inputs RegionLayout,
    pub values: &'inputs HashMap<String, ShownValue>,
    pub theme: &'inputs InterfaceTheme,
    pub rect: PointRect,
}

fn bounding_rect(first: PointRect, second: PointRect) -> PointRect {
    let x = first.x.min(second.x);
    let y = first.y.min(second.y);

    PointRect::new(x, y, first.max_x().max(second.max_x()) - x, first.max_y().max(second.max_y()) - y)
}

pub fn moved_rect(rect: PointRect, by_x: f32, by_y: f32) -> PointRect {
    PointRect::new(rect.x + by_x, rect.y + by_y, rect.width, rect.height)
}
