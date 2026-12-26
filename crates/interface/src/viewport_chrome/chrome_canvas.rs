use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind, WidgetStates};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::layout::widget_identity::widget_id_of;
use crate::panels::panel_row::PanelRow;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, IconMark, RoundBox, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::viewport_chrome::chrome_colours::TRANSPARENT;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::{ChromeButton, buttons_panel};
use crate::viewport_chrome::chrome_press::ChromeWidgetStates;

pub const ICON_POINTS: f32 = 16.0;

pub struct ButtonSpec {
    pub rect: PointRect,
    pub control_id: String,
    pub kind: WidgetKind,
    pub tooltip: Option<String>,
    pub operation: PressedOperation,
}

pub struct ChromeCanvas<'pass> {
    pub draw: DrawList,
    pub hits: HitList,
    pub states: ChromeWidgetStates,
    pub theme: &'pass InterfaceTheme,
    pub atlas: &'pass mut TextMeasure,
    pub ascent_points: f32,
    pub descent_points: f32,
}

impl<'pass> ChromeCanvas<'pass> {
    pub fn new(states: ChromeWidgetStates, theme: &'pass InterfaceTheme, atlas: &'pass mut TextMeasure) -> Self {
        let metrics = atlas.line_metrics(theme.text_size_points);

        Self {
            draw: DrawList { background: None, items: Vec::new() },
            hits: HitList::default(),
            states,
            theme,
            atlas,
            ascent_points: metrics.ascent_points,
            descent_points: metrics.descent_points.abs(),
        }
    }

    pub fn measure_text(&mut self, text: &str) -> f32 {
        self.atlas.measure_width_points(text, self.theme.text_size_points)
    }

    pub fn push_fill(&mut self, rect: PointRect, radius_points: f32, corners: RoundedCorners, fill: Rgba) {
        self.draw.push(filled_box(rect, radius_points, corners, fill));
    }

    pub fn push_icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_centred_icon(&mut self, area: PointRect, size_points: f32, icon: &str, tint: Rgba) {
        let rect = PointRect::new(
            (area.x + 0.5 * (area.width - size_points)).round(),
            (area.y + 0.5 * (area.height - size_points)).round(),
            size_points,
            size_points,
        );

        self.push_icon(rect, icon, tint);
    }

    pub fn push_text(&mut self, text: &str, x: f32, area: PointRect, colour: Rgba) {
        let text_height = self.ascent_points + self.descent_points;
        let baseline_y = (area.y + 0.5 * (area.height - text_height) + self.ascent_points).round();

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x, y: baseline_y },
            text: text.to_owned(),
            size_points: self.theme.text_size_points,
            colour,
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    pub fn place_button(&mut self, button: ChromeButton, rect: PointRect, neighbours: LeafNeighbours) {
        for row in &buttons_panel(&[button]).body {
            self.place_row(row, rect, neighbours);
        }
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, neighbours: LeafNeighbours) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let states =
            WidgetStates { hovered: self.states.hovered, pressed: self.states.pressed, ..WidgetStates::default() };
        let paint = RowPaint { states: &states, theme: self.theme, atlas: &mut *self.atlas };
        let painted = ShownRowValues::default().painted(row, rect, neighbours, paint);

        self.draw.items.extend(painted.draw.items);
        self.hits.targets.extend(painted.hits.targets.into_iter().map(with_l16_form_tooltip));
    }

    pub fn push_target(&mut self, widget: WidgetId, spec: &ButtonSpec) {
        let action = HitAction::RunOperator { operation: spec.operation.clone() };

        self.hits.targets.push(HitTarget {
            rect: spec.rect,
            widget,
            kind: spec.kind,
            control_id: spec.control_id.clone(),
            tooltip: spec.tooltip.clone(),
            action,
            enabled: true,
            ..HitTarget::default()
        });
    }

    pub fn push_bare_target(&mut self, spec: ButtonSpec) -> WidgetId {
        let widget = widget_id_of(&spec.control_id);

        self.push_target(widget, &spec);

        widget
    }
}

fn filled_box(rect: PointRect, radius_points: f32, corners: RoundedCorners, fill: Rgba) -> DrawItem {
    DrawItem::RoundBox(RoundBox {
        rect,
        radius_points,
        corners,
        fill_top: fill,
        fill_bottom: fill,
        outline: TRANSPARENT,
        emboss: None,
    })
}

fn with_l16_form_tooltip(mut target: HitTarget) -> HitTarget {
    if target.tooltip.is_none()
        && let HitAction::RunOperator { operation: PressedOperation::Chrome(ChromeCommand::RunL16Form { form }) } =
            &target.action
    {
        target.tooltip = Some(form.tooltip().to_owned());
    }

    target
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::viewport_chrome::l16_form_command::L16FormCommand;

    #[test]
    fn a_strip_button_without_its_own_tooltip_says_what_its_command_does() {
        let form = L16FormCommand::BuildFromPhotos;
        let action = HitAction::RunOperator { operation: ChromeCommand::RunL16Form { form: form.clone() }.into() };
        let target = with_l16_form_tooltip(HitTarget { action, ..HitTarget::default() });

        assert_eq!(target.tooltip.as_deref(), Some(form.tooltip()));
    }
}
