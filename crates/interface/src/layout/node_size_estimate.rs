use melyth_interface_draw::layout_tree::PropertyControl;

use crate::components::column_heading::headed_children;
use crate::layout::colour_wheel_painting::COLOUR_WHEEL_UNITS;
use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::template_widget_placement::{CURVE_HEIGHT_UNITS, RAMP_HEIGHT_UNITS};
use crate::panels::panel_row::PanelRow;

pub const ICON_VIEW_UNITS: f32 = 3.6;

pub fn row_space(aligned: bool, metrics: &InterfaceMetrics) -> f32 {
    if aligned { 0.0 } else { metrics.button_space_x }
}

pub fn column_space(aligned: bool, metrics: &InterfaceMetrics) -> f32 {
    if aligned { 0.0 } else { metrics.button_space_y }
}

pub fn estimate_height(node: &PanelRow, split_here: bool, property_split: bool, metrics: &InterfaceMetrics) -> f32 {
    match node {
        PanelRow::Property { label, control, .. } => estimate_property_height(label, control, split_here, metrics),
        PanelRow::Operator { .. }
        | PanelRow::Label { .. }
        | PanelRow::StyledLabel { .. }
        | PanelRow::Progress { .. } => metrics.unit,
        PanelRow::Separator => metrics.separator,
        PanelRow::Picture { height_points, .. } | PanelRow::Scope { height_points, .. } => *height_points,
        PanelRow::ColourRamp { .. } => RAMP_HEIGHT_UNITS * metrics.unit,
        PanelRow::CurveMapping { .. } => CURVE_HEIGHT_UNITS * metrics.unit,
        PanelRow::Row { children, .. } => {
            let splitting = children.iter().position(splits_in_row).filter(|_| property_split);

            children
                .iter()
                .enumerate()
                .map(|(index, child)| estimate_height(child, splitting == Some(index), property_split, metrics))
                .fold(0.0, f32::max)
        }
        PanelRow::Column { children, aligned, heading } => {
            let space = column_space(*aligned, metrics);

            match heading {
                Some(heading) => {
                    let headed = headed_children(children, heading, property_split);

                    estimate_stacked_height(&headed.children, space, property_split, metrics)
                }
                None => estimate_stacked_height(children, space, property_split, metrics),
            }
        }
        PanelRow::Bar { children } => {
            children.iter().map(|child| estimate_height(child, false, property_split, metrics)).fold(0.0, f32::max)
        }
        PanelRow::FlexibleSpace => 0.0,
        PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Pulldown { children }
        | PanelRow::Presented { children, .. }
        | PanelRow::Indented { children, .. } => {
            estimate_stacked_height(children, column_space(false, metrics), property_split, metrics)
        }
        PanelRow::Split { children, .. } => {
            children.iter().map(|child| estimate_height(child, false, false, metrics)).fold(0.0, f32::max)
        }
        PanelRow::Boxed { children } => {
            estimate_stacked_height(children, metrics.column_space, property_split, metrics) + 2.0 * metrics.box_space
        }
    }
}

pub fn estimate_stacked_height(
    children: &[PanelRow],
    space: f32,
    property_split: bool,
    metrics: &InterfaceMetrics,
) -> f32 {
    if children.is_empty() {
        return 0.0;
    }

    let children_height: f32 =
        children.iter().map(|child| estimate_height(child, property_split, property_split, metrics)).sum();

    children_height + space * (children.len() - 1) as f32
}

fn estimate_property_height(
    label: &str,
    control: &PropertyControl,
    split_here: bool,
    metrics: &InterfaceMetrics,
) -> f32 {
    if matches!(control, PropertyControl::IconView { .. }) {
        return ICON_VIEW_UNITS * metrics.unit;
    }
    if matches!(control, PropertyControl::ColourWheel) {
        return COLOUR_WHEEL_UNITS * metrics.unit;
    }
    if let PropertyControl::ChoiceGrid { options, columns } = control {
        return grid_row_count(options.len(), *columns) as f32 * metrics.unit;
    }

    let PropertyControl::Vector { length, .. } = control else { return metrics.unit };

    let element_rows = f32::from(*length);

    if split_here || label.is_empty() { element_rows * metrics.unit } else { (element_rows + 1.0) * metrics.unit }
}

pub fn grid_row_count(option_count: usize, columns: u8) -> usize {
    option_count.div_ceil(usize::from(columns).max(1)).max(1)
}

pub fn estimate_width(node: &PanelRow, metrics: &InterfaceMetrics) -> f32 {
    match node {
        PanelRow::Separator => metrics.separator,
        PanelRow::Row { children, aligned } => estimate_row_width(children, row_space(*aligned, metrics), metrics),
        PanelRow::Bar { children } => estimate_row_width(children, row_space(false, metrics), metrics),
        PanelRow::FlexibleSpace => 0.0,
        PanelRow::Split { children, .. } => estimate_row_width(children, metrics.column_space, metrics),
        PanelRow::Column { children, .. }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Presented { children, .. }
        | PanelRow::Pulldown { children } => {
            children.iter().map(|child| estimate_width(child, metrics)).fold(0.0, f32::max)
        }
        PanelRow::Indented { levels, children } => {
            children.iter().map(|child| estimate_width(child, metrics)).fold(0.0, f32::max)
                + f32::from(*levels) * metrics.sub_panel_indent
        }
        PanelRow::Boxed { children } => {
            children.iter().map(|child| estimate_width(child, metrics)).fold(0.0, f32::max) + 2.0 * metrics.box_space
        }
        PanelRow::Property { .. }
        | PanelRow::Operator { .. }
        | PanelRow::Label { .. }
        | PanelRow::StyledLabel { .. }
        | PanelRow::Picture { .. }
        | PanelRow::Scope { .. }
        | PanelRow::Progress { .. }
        | PanelRow::ColourRamp { .. }
        | PanelRow::CurveMapping { .. } => metrics.fixed_button_width,
    }
}

pub fn fixed_width(node: &PanelRow, metrics: &InterfaceMetrics) -> Option<f32> {
    match node {
        PanelRow::Operator { label, .. } if label.is_empty() => Some(metrics.unit),
        PanelRow::Label { text, icon: Some(_) } if text.is_empty() => Some(metrics.unit),
        PanelRow::Picture { height_points, .. } => Some(*height_points),
        PanelRow::Property {
            label,
            control: PropertyControl::Choice { expanded: false, .. } | PropertyControl::Toggle,
            icon: Some(_),
            ..
        } if label.is_empty() => Some(metrics.unit),
        PanelRow::Column { children, .. }
        | PanelRow::Shown { children, .. }
        | PanelRow::Tooltip { children, .. }
        | PanelRow::ActiveWhen { children, .. }
        | PanelRow::EnabledWhen { children, .. }
        | PanelRow::Inactive { children }
        | PanelRow::Pulldown { children } => stacked_fixed_width(children, metrics),
        _ => None,
    }
}

fn stacked_fixed_width(children: &[PanelRow], metrics: &InterfaceMetrics) -> Option<f32> {
    let mut widest: Option<f32> = None;

    for child in children.iter().filter(|child| !matches!(child, PanelRow::Separator)) {
        let width = fixed_width(child, metrics)?;

        widest = Some(widest.map_or(width, |found| found.max(width)));
    }

    widest
}

fn estimate_row_width(children: &[PanelRow], space: f32, metrics: &InterfaceMetrics) -> f32 {
    if children.is_empty() {
        return 0.0;
    }

    let children_width: f32 = children.iter().map(|child| estimate_width(child, metrics)).sum();

    children_width + space * (children.len() - 1) as f32
}

pub struct RowSlicer {
    available: f32,
    total: f32,
    position: f32,
    carried_fraction: f32,
}

impl RowSlicer {
    pub fn new(available: f32, total: f32) -> Self {
        Self { available, total, position: 0.0, carried_fraction: 0.0 }
    }

    pub fn next_width(&mut self, estimated: f32, is_last: bool) -> f32 {
        if self.total <= 0.0 || self.available <= 0.0 {
            return estimated;
        }

        let width = if is_last {
            self.available - self.position
        } else {
            let exact = self.carried_fraction + estimated * self.available / self.total;

            self.carried_fraction = exact - exact.floor();

            exact.floor()
        };

        self.position += width;

        width
    }
}

pub fn splits_in_row(node: &PanelRow) -> bool {
    match node {
        PanelRow::Property { label, control, icon, .. } => {
            let is_icon_only = label.is_empty() && icon.is_some();

            !is_icon_only && (matches!(control, PropertyControl::Toggle) || !label.is_empty())
        }
        PanelRow::Tooltip { children, .. } => matches!(children.as_slice(), [only] if splits_in_row(only)),
        _ => false,
    }
}
