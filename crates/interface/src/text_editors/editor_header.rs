use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

use crate::hit_path::hit_list::{HitAction, HitList, TextEditing, WidgetId, WidgetStates};
use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::hit_path::region_event::{RegionCommand, RegionReply};
use crate::layout::bar_items::bar_items_of;
use crate::layout::header_strip::{EDGE_INSET_POINTS, HeaderStrip, apply_widget_states};
use crate::panels::header_bars::{BarField, BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::text_editors::editor_painter::EditorPainter;
use crate::text_editors::header_press::HeaderPress;
use crate::text_editors::text_operator_ids::TextOperator;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;

const HEADER_REGION: &str = "header";
const SHOW_MENUS_PATH: &str = "Area.show_menus";

pub struct HeaderSpec {
    pub space: SpaceKind,
    pub bar_space: &'static str,
    pub editor_icon: &'static str,
    pub shows_menus: bool,
    pub read: HashMap<String, ShownValue>,
    pub fields: HashMap<String, BarField>,
    pub operations: HashMap<String, BarOperation>,
}

impl HeaderSpec {
    pub fn plain(
        space: SpaceKind,
        bar_space: &'static str,
        editor_icon: &'static str,
        shows_menus: bool,
    ) -> HeaderSpec {
        HeaderSpec {
            space,
            bar_space,
            editor_icon,
            shows_menus,
            read: HashMap::new(),
            fields: HashMap::new(),
            operations: HashMap::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeaderStates {
    pub hovered: Option<WidgetId>,
    pub pressed: Option<WidgetId>,
    pub menu_opener: Option<WidgetId>,
}

fn press_of(action: &HitAction) -> Option<HeaderPress> {
    let HitAction::RunOperator { operation } = action else { return None };

    let press = match operation {
        PressedOperation::EditorTypeMenu => HeaderPress::EditorTypeMenu,
        PressedOperation::TextView(flag) => HeaderPress::FlipView(*flag),
        PressedOperation::Menu { menu } => HeaderPress::OpenMenu(menu.clone()),
        PressedOperation::Text(TextOperator::Browse) => HeaderPress::BrowseTexts,
        other => HeaderPress::Run(other.clone()),
    };

    Some(press)
}

pub fn header_rows(spec: &HeaderSpec) -> Vec<PanelRow> {
    let mut read = spec.read.clone();
    let data_blocks = HashMap::new();
    let states = PanelStateContext::default();

    read.insert(SHOW_MENUS_PATH.to_owned(), ShownValue::Flag(spec.shows_menus));

    let values = BarValues {
        editor_icon: spec.editor_icon,
        read: &read,
        states: &states,
        fields: &spec.fields,
        operations: &spec.operations,
        data_blocks: &data_blocks,
    };

    header_bar_rows(spec.bar_space, HEADER_REGION, &values)
}

fn states_of(states: HeaderStates) -> WidgetStates {
    WidgetStates {
        hovered: states.hovered.or(states.menu_opener),
        pressed: states.pressed,
        dragging: None,
        landing: None,
        editing: TextEditing::default(),
    }
}

pub fn lay_out_header(
    painter: &mut EditorPainter<'_>,
    bar: PointRect,
    spec: &HeaderSpec,
    states: HeaderStates,
    strip: &mut HeaderStrip,
) {
    let width_points = bar.width;

    if width_points <= 0.0 || bar.height <= 0.0 {
        return;
    }

    let mut items = bar_items_of(&header_rows(spec), &HashMap::new(), painter.theme, painter.atlas);
    let hovered = apply_widget_states(&mut items, &states_of(states));
    let laid = strip.laid_out(bar, &items, hovered.as_deref(), spec.space, painter.theme, painter.atlas);

    strip.adopt_measured(laid.content_width_points + 2.0 * EDGE_INSET_POINTS, width_points);

    painter.draw.items.extend(laid.draw.items);

    for target in laid.targets {
        let Some(press) = press_of(&target.action) else { continue };

        painter.push_target(target, press);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum HeaderRelease {
    Nothing,
    Perform(HeaderPress),
}

impl HeaderStates {
    pub fn hover(&mut self, point: RegionPoint, hits: &HitList) -> bool {
        if self.pressed.is_some() {
            return false;
        }

        let hovered = hits.target_at(point).map(|target| target.widget);
        let changed = hovered != self.hovered;

        self.hovered = hovered;

        changed
    }

    pub fn leave(&mut self) -> bool {
        let changed = self.hovered.is_some();

        self.hovered = None;

        changed
    }

    pub fn press(
        &mut self,
        point: RegionPoint,
        hits: &HitList,
        presses: &[HeaderPress],
        browsed: &[OperationChoice],
        reply: &mut RegionReply,
    ) -> bool {
        let Some(index) = hits.targets.iter().rposition(|target| target.rect.contains(point)) else { return false };
        let (Some(target), Some(press)) = (hits.targets.get(index), presses.get(index)) else { return false };

        self.hovered = Some(target.widget);
        reply.redraw = true;
        if !target.enabled {
            return true;
        }

        match press {
            HeaderPress::OpenMenu(menu) => {
                reply.commands.push(RegionCommand::OpenRecordedMenu { menu: menu.clone(), below: target.rect });
                self.menu_opener = Some(target.widget);
            }
            HeaderPress::EditorTypeMenu => {
                reply.commands.push(RegionCommand::RunOperator { operation: PressedOperation::EditorTypeMenu });
                self.menu_opener = Some(target.widget);
            }
            HeaderPress::BrowseTexts => {
                reply.commands.push(RegionCommand::OpenOperationMenu {
                    control_id: TextOperator::Browse.operator_id(),
                    choices: browsed.to_vec(),
                    below: target.rect,
                });
                self.menu_opener = Some(target.widget);
            }
            HeaderPress::Run(_) | HeaderPress::FlipView(_) => self.pressed = Some(target.widget),
        }

        true
    }

    pub fn release(&mut self, point: RegionPoint, hits: &HitList, presses: &[HeaderPress]) -> Option<HeaderRelease> {
        let pressed = self.pressed.take()?;
        let Some(index) =
            hits.targets.iter().rposition(|target| target.rect.contains(point) && target.widget == pressed)
        else {
            self.hovered = hits.target_at(point).map(|target| target.widget);
            return Some(HeaderRelease::Nothing);
        };

        Some(presses.get(index).cloned().map_or(HeaderRelease::Nothing, HeaderRelease::Perform))
    }

    pub fn close_menu(&mut self) -> bool {
        self.menu_opener.take().is_some()
    }

    pub fn tooltip(&self, hits: &HitList) -> Option<String> {
        if self.pressed.is_some() {
            return None;
        }

        let hovered = self.hovered?;

        hits.targets.iter().find(|target| target.widget == hovered)?.tooltip.clone()
    }
}
