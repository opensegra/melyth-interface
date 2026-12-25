use crate::hit_path::hit_list::HitAction;
use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::widget_colours::{InterfaceTheme, WidgetColours};

use crate::layout::layout_colours::emboss_under;
use crate::layout::widget_look::{WidgetFlags, WidgetLook};

pub const BUTTON_HEIGHT_POINTS: f32 = 20.0;
pub const NO_HORIZONTAL_SCALE: f32 = 1.0;

const STITCH_POINTS: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeaderFace {
    #[default]
    Embossed,
    Flat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HeaderGroup {
    pub has_left: bool,
    pub has_right: bool,
}

impl HeaderGroup {
    pub const ALONE: Self = Self { has_left: false, has_right: false };

    pub fn in_row(index: usize, count: usize) -> Self {
        Self { has_left: index > 0, has_right: index + 1 < count }
    }

    pub fn corners(self) -> RoundedCorners {
        let left = if self.has_left { 0 } else { RoundedCorners::TOP_LEFT.0 | RoundedCorners::BOTTOM_LEFT.0 };
        let right = if self.has_right { 0 } else { RoundedCorners::TOP_RIGHT.0 | RoundedCorners::BOTTOM_RIGHT.0 };

        RoundedCorners(left | right)
    }

    pub fn stitched(self, rect: PointRect) -> PointRect {
        if !self.has_left {
            return rect;
        }

        PointRect::new(rect.x - STITCH_POINTS, rect.y, rect.width + STITCH_POINTS, rect.height)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberFace {
    #[default]
    Stepper,
    Slider,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NumberFill {
    pub face: NumberFace,
    pub fraction: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeaderControl {
    pub control_id: String,
    pub label: Option<String>,
    pub tooltip_label: Option<String>,
    pub icon: Option<String>,
    pub tooltip: String,
    pub enabled: bool,
    pub face: HeaderFace,
    pub group: HeaderGroup,
    pub held: bool,
    pub dim: bool,
    pub arrow: bool,
    pub least_width_points: f32,
    pub fixed_width_points: Option<f32>,
    pub scale_x: f32,
    pub region_scale_units: Option<f32>,
    pub number_fill: Option<NumberFill>,
    pub action: Option<HitAction>,
}

impl HeaderControl {
    pub fn new(control_id: &str, tooltip: &str) -> Self {
        Self {
            control_id: control_id.to_owned(),
            label: None,
            tooltip_label: None,
            icon: None,
            tooltip: tooltip.to_owned(),
            enabled: true,
            face: HeaderFace::Embossed,
            group: HeaderGroup::ALONE,
            held: false,
            dim: false,
            arrow: false,
            least_width_points: 0.0,
            fixed_width_points: None,
            scale_x: NO_HORIZONTAL_SCALE,
            region_scale_units: None,
            number_fill: None,
            action: None,
        }
    }

    pub fn editor_type(control_id: &str, tooltip: &str) -> Self {
        Self::new(control_id, tooltip).doing(HitAction::RunOperator {
            operation: crate::hit_path::pressed_operation::PressedOperation::EditorTypeMenu,
        })
    }

    pub fn filled(mut self, fill: NumberFill) -> Self {
        self.number_fill = Some(fill);

        self
    }

    pub fn labelled(mut self, label: &str) -> Self {
        self.label = Some(label.to_owned());

        self
    }

    pub fn with_icon(mut self, icon: &str) -> Self {
        self.icon = Some(icon.to_owned());

        self
    }

    pub fn with_arrow(mut self) -> Self {
        self.arrow = true;

        self
    }

    pub fn dimmed(mut self) -> Self {
        self.dim = true;

        self
    }

    pub fn sized(mut self, width_points: f32) -> Self {
        self.fixed_width_points = Some(width_points);

        self
    }

    pub fn scaled_x(mut self, scale_x: f32) -> Self {
        self.scale_x = scale_x;

        self
    }

    pub fn region_scaled(mut self, content_units: f32) -> Self {
        self.region_scale_units = Some(content_units);

        self
    }

    pub fn flat(mut self) -> Self {
        self.face = HeaderFace::Flat;

        self
    }

    pub fn placed(mut self, group: HeaderGroup) -> Self {
        self.group = group;

        self
    }

    pub fn wide(mut self, least_width_points: f32) -> Self {
        self.least_width_points = least_width_points;

        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;

        self
    }

    pub fn enabled_when(mut self, enabled: bool) -> Self {
        self.enabled = enabled;

        self
    }

    pub fn doing(mut self, action: HitAction) -> Self {
        self.action = Some(action);

        self
    }

    pub fn shows_arrow(&self) -> bool {
        self.arrow
    }

    pub fn paints_box_when_idle(&self) -> bool {
        self.face != HeaderFace::Flat || self.arrow
    }

    pub fn draws_widget_box(&self, flags: WidgetFlags) -> bool {
        self.paints_box_when_idle() || flags.hovered || flags.selected
    }
}

pub fn widget_box_of(
    rect: PointRect,
    group: HeaderGroup,
    look: &WidgetLook,
    theme: &InterfaceTheme,
    roundness: f32,
) -> RoundBox {
    RoundBox {
        rect: group.stitched(rect),
        radius_points: roundness * theme.widget_unit_points,
        corners: group.corners(),
        fill_top: look.fill_top(),
        fill_bottom: look.fill_bottom(),
        outline: look.outline,
        emboss: emboss_under(false, look.outline),
    }
}

pub fn number_colours_of<'theme>(control: &HeaderControl, theme: &'theme InterfaceTheme) -> &'theme WidgetColours {
    match control.number_fill {
        Some(NumberFill { face: NumberFace::Slider, .. }) => &theme.slider,
        _ => &theme.number,
    }
}
