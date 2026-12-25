use std::collections::HashMap;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::components::column_heading::headed_children;
use crate::fields::panel_field::PanelField;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::{HeaderItem, choice_shown, flag_held, join_neighbours, text_held};
use crate::layout::header_widget::{HeaderControl, NO_HORIZONTAL_SCALE, NumberFace, NumberFill};
use crate::layout::shown_value_text::{number_of, write_shown_number_text};
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::{BarWidth, RowLook};

const DEFAULT_FIELD_UNITS: f32 = 7.0;
const OPAQUE: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default)]
struct Inherited<'rows> {
    look: RowLook,
    tooltip: Option<&'rows str>,
}

struct PropertyLeaf<'leaf> {
    field: &'leaf PanelField,
    label: &'leaf str,
    control: &'leaf PropertyControl,
    icon: Option<&'leaf str>,
    enabled: bool,
}

struct BarTranslation<'translation> {
    values: &'translation HashMap<String, ShownValue>,
    theme: &'translation InterfaceTheme,
    atlas: &'translation mut TextMeasure,
}

pub fn bar_items_of(
    rows: &[PanelRow],
    values: &HashMap<String, ShownValue>,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) -> Vec<HeaderItem> {
    let mut items = Vec::with_capacity(rows.len());
    let mut translation = BarTranslation { values, theme, atlas };

    translation.push_rows(rows, Inherited::default(), &mut items);

    items
}

impl BarTranslation<'_> {
    fn push_rows<'rows>(&mut self, rows: &'rows [PanelRow], inherited: Inherited<'rows>, items: &mut Vec<HeaderItem>) {
        for row in rows {
            self.push_row(row, inherited, items);
        }
    }

    fn push_rows_owned(&mut self, rows: Vec<PanelRow>, inherited: Inherited<'_>, items: &mut Vec<HeaderItem>) {
        for row in &rows {
            self.push_row(row, Inherited { look: inherited.look, tooltip: inherited.tooltip }, items);
        }
    }

    fn push_row<'rows>(&mut self, row: &'rows PanelRow, inherited: Inherited<'rows>, items: &mut Vec<HeaderItem>) {
        match row {
            PanelRow::Row { children, aligned: true } => {
                let from = items.len();

                self.push_rows(children, inherited, items);
                join_neighbours(&mut items[from..]);
            }
            PanelRow::Column { children, heading: Some(heading), .. } => {
                let headed = headed_children(children, heading, false);

                self.push_rows_owned(headed.children, inherited, items);
            }
            PanelRow::Bar { children }
            | PanelRow::Row { children, aligned: false }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::ActiveWhen { children, .. }
            | PanelRow::EnabledWhen { children, .. }
            | PanelRow::Indented { children, .. } => self.push_rows(children, inherited, items),
            PanelRow::Presented { look, children } if children.is_empty() => {
                let width = self.width_points(look.width, "", *look).unwrap_or_default();

                items.push(HeaderItem::Gap(width));
            }
            PanelRow::Presented { look, children } => {
                self.push_rows(children, Inherited { look: look.within(inherited.look), ..inherited }, items);
            }
            PanelRow::Tooltip { text, children } => {
                self.push_rows(children, Inherited { tooltip: Some(text.as_str()), ..inherited }, items);
            }
            PanelRow::Inactive { children } => {
                self.push_rows(children, Inherited { look: inherited.look.dimmed(), ..inherited }, items);
            }
            PanelRow::Pulldown { children } => {
                self.push_rows(children, Inherited { look: inherited.look.flat(), ..inherited }, items);
            }
            PanelRow::Separator => items.push(HeaderItem::Separator),
            PanelRow::FlexibleSpace => items.push(HeaderItem::Flexible),
            PanelRow::Operator { operation, label, icon, enabled } => {
                items.push(self.operator_item(operation, label, icon.as_deref(), *enabled, inherited));
            }
            PanelRow::Property { field, label, control, icon, enabled } => {
                let leaf = PropertyLeaf { field, label, control, icon: icon.as_deref(), enabled: *enabled };

                items.push(self.property_item(&leaf, inherited));
            }
            PanelRow::Label { text, icon } | PanelRow::StyledLabel { text, icon, .. } => {
                let control_id = icon.as_deref().unwrap_or(text.as_str());
                let control = self.control_of(control_id, text, icon.as_deref(), true, inherited);

                items.push(HeaderItem::Mark(control.flat()));
            }
            PanelRow::Picture { .. }
            | PanelRow::Scope { .. }
            | PanelRow::Progress { .. }
            | PanelRow::ColourRamp { .. }
            | PanelRow::CurveMapping { .. } => {}
        }
    }

    fn width_points(&mut self, width: Option<BarWidth>, label: &str, look: RowLook) -> Option<f32> {
        let unit = self.theme.widget_unit_points;
        let scaled_unit = unit * look.scale_x.unwrap_or(NO_HORIZONTAL_SCALE);

        let points = match width? {
            BarWidth::Units(units) => units * scaled_unit,
            BarWidth::Points(points) => points,
            BarWidth::LabelFit { pad_units, value_units } => {
                let text = self.atlas.measure_width_points(label, self.theme.text_size_points);

                text.trunc() + (scaled_unit * pad_units).ceil() + unit * value_units
            }
        };

        Some(points)
    }

    fn control_of(
        &mut self,
        control_id: &str,
        label: &str,
        icon: Option<&str>,
        enabled: bool,
        inherited: Inherited<'_>,
    ) -> HeaderControl {
        let look = inherited.look;
        let mut control = HeaderControl::new(control_id, inherited.tooltip.unwrap_or(label)).enabled_when(enabled);

        if !label.is_empty() {
            control = control.labelled(label);
        }
        if let Some(icon) = icon {
            control = control.with_icon(icon);
        }
        if look.dimmed {
            control = control.dimmed();
        }
        if look.flat == Some(true) {
            control = control.flat();
        }
        if look.arrow == Some(true) {
            control = control.with_arrow();
        }
        if let Some(width_points) = self.width_points(look.width, label, look) {
            control = control.sized(width_points);
        }
        if let Some(least_points) = self.width_points(look.least_width, label, look) {
            control = control.wide(least_points);
        }
        if let Some(scale_x) = look.scale_x {
            control = control.scaled_x(scale_x);
        }
        if let Some(content_units) = look.region_scale_units {
            control = control.region_scaled(content_units);
        }

        control
    }

    fn operator_item(
        &mut self,
        operation: &PressedOperation,
        label: &str,
        icon: Option<&str>,
        enabled: bool,
        inherited: Inherited<'_>,
    ) -> HeaderItem {
        let look = inherited.look;
        let control = self
            .control_of(&operation.widget_name(), label, icon, enabled, inherited)
            .doing(HitAction::RunOperator { operation: operation.clone() });
        let arrow_or = |control: HeaderControl, shows: bool| {
            if look.arrow.unwrap_or(shows) { control.with_arrow() } else { control }
        };

        match operation {
            PressedOperation::EditorTypeMenu => HeaderItem::Menu(arrow_or(control, true)),
            PressedOperation::Menu { .. } if look.flat.is_none() => HeaderItem::Menu(arrow_or(control, false).flat()),
            PressedOperation::Menu { .. } => HeaderItem::Menu(arrow_or(control, false)),
            PressedOperation::Popover { .. } => HeaderItem::Menu(arrow_or(control, true)),
            _ if look.opens_menu => HeaderItem::Menu(arrow_or(control, true)),
            _ => match look.pressed {
                Some(on) => HeaderItem::Toggle { control, on },
                None => HeaderItem::Button(control),
            },
        }
    }

    fn property_item(&mut self, leaf: &PropertyLeaf<'_>, inherited: Inherited<'_>) -> HeaderItem {
        let path = leaf.field.path();
        let shown = self.values.get(path).cloned().unwrap_or(ShownValue::Missing);
        let shows_label = !matches!(leaf.control, PropertyControl::Text | PropertyControl::Search { .. });
        let label = if shows_label { leaf.label } else { "" };
        let control = self.control_of(path, label, leaf.icon, leaf.enabled, inherited);

        match leaf.control {
            PropertyControl::Toggle => {
                let on = matches!(shown, ShownValue::Flag(true));

                HeaderItem::Toggle {
                    control: control.doing(flag_held(path, on)),
                    on: inherited.look.pressed.unwrap_or(on),
                }
            }
            PropertyControl::Number { precision, unit, .. } => HeaderItem::Number {
                value_text: number_text_of(&shown, *precision, unit.as_deref()),
                control: control.doing(set_property(path, leaf.control, shown)),
                editing: None,
            },
            PropertyControl::Slider { minimum, maximum, precision, unit } => {
                let value_text = number_text_of(&shown, *precision, unit.as_deref());
                let fill = NumberFill {
                    face: NumberFace::Slider,
                    fraction: filled_fraction(number_of(&shown).unwrap_or(*minimum), *minimum, *maximum),
                };

                HeaderItem::Number {
                    value_text,
                    control: control.filled(fill).doing(set_property(path, leaf.control, shown)),
                    editing: None,
                }
            }
            PropertyControl::Choice { options, expanded: true } | PropertyControl::ChoiceGrid { options, .. } => {
                HeaderItem::Choice {
                    control,
                    options: options.clone(),
                    current: chosen_of(&shown),
                    hovered_option: None,
                }
            }
            PropertyControl::Choice { options, expanded: false } => {
                let arrowed = if inherited.look.arrow == Some(false) { control } else { control.with_arrow() };

                HeaderItem::Menu(arrowed.doing(choice_shown(path, options.clone(), shown)))
            }
            PropertyControl::Text => {
                let text = chosen_of(&shown);
                let width_points = self
                    .width_points(inherited.look.width, "", inherited.look)
                    .unwrap_or(DEFAULT_FIELD_UNITS * self.theme.widget_unit_points);

                HeaderItem::Field {
                    control: control.doing(text_held(path, &text)),
                    text,
                    placeholder: leaf.label.to_owned(),
                    width_points,
                    clears: inherited.look.clears_text,
                    editing: None,
                }
            }
            PropertyControl::Colour { .. } => HeaderItem::Swatch {
                colour: colour_of(&shown),
                control: control.doing(set_property(path, leaf.control, shown)),
            },
            PropertyControl::Search { options } => {
                HeaderItem::Menu(control.with_arrow().doing(choice_shown(path, options.clone(), shown)))
            }
            PropertyControl::Vector { .. }
            | PropertyControl::IdPointer { .. }
            | PropertyControl::IconView { .. }
            | PropertyControl::ColourWheel
            | PropertyControl::PaletteSwatch { .. } => HeaderItem::Mark(control),
        }
    }
}

fn set_property(path: &str, control: &PropertyControl, current: ShownValue) -> HitAction {
    HitAction::SetProperty { field: path.to_owned().into(), control: control.clone(), current, element: None }
}

fn number_text_of(shown: &ShownValue, precision: u8, unit: Option<&str>) -> String {
    let mut text = String::new();

    write_shown_number_text(&mut text, shown, precision, unit);

    text
}

fn filled_fraction(number: f64, minimum: f64, maximum: f64) -> f32 {
    let span = maximum - minimum;

    if span <= 0.0 {
        return 0.0;
    }

    (((number - minimum) / span) as f32).clamp(0.0, 1.0)
}

fn chosen_of(shown: &ShownValue) -> String {
    match shown {
        ShownValue::Choice(chosen) | ShownValue::Text(chosen) => chosen.clone(),
        _ => String::new(),
    }
}

fn colour_of(shown: &ShownValue) -> Rgba {
    let channel = |index: usize| match shown {
        ShownValue::Reals(channels) => channels.get(index).copied().unwrap_or(0.0) as f32,
        _ => 0.0,
    };

    Rgba::new(channel(0), channel(1), channel(2), OPAQUE)
}
