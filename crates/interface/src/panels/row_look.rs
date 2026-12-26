#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BarWidth {
    Units(f32),
    Points(f32),
    LabelFit { pad_units: f32, value_units: f32 },
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowLook {
    pub width: Option<BarWidth>,
    pub least_width: Option<BarWidth>,
    pub scale_x: Option<f32>,
    pub region_scale_units: Option<f32>,
    pub flat: Option<bool>,
    pub arrow: Option<bool>,
    pub opens_menu: bool,
    pub pressed: Option<bool>,
    pub dimmed: bool,
    pub alert: bool,
    pub default_action: bool,
    pub tab: bool,
    pub text_quarter_turns: u8,
    pub text_left: bool,
    pub toolbar_item: bool,
    pub typed_icon: bool,
    pub clears_text: bool,
}

impl RowLook {
    pub const PLAIN: RowLook = RowLook {
        width: None,
        least_width: None,
        scale_x: None,
        region_scale_units: None,
        flat: None,
        arrow: None,
        opens_menu: false,
        pressed: None,
        dimmed: false,
        alert: false,
        default_action: false,
        tab: false,
        text_quarter_turns: 0,
        text_left: false,
        toolbar_item: false,
        typed_icon: false,
        clears_text: false,
    };

    pub const fn units(units: f32) -> RowLook {
        RowLook { width: Some(BarWidth::Units(units)), ..RowLook::PLAIN }
    }

    pub const fn points(points: f32) -> RowLook {
        RowLook { width: Some(BarWidth::Points(points)), ..RowLook::PLAIN }
    }

    pub const fn sized(self, width: BarWidth) -> RowLook {
        RowLook { width: Some(width), ..self }
    }

    pub const fn least(self, least_width: BarWidth) -> RowLook {
        RowLook { least_width: Some(least_width), ..self }
    }

    pub const fn scaled_x(self, scale_x: f32) -> RowLook {
        RowLook { scale_x: Some(scale_x), ..self }
    }

    pub const fn region_scaled(self, content_units: f32) -> RowLook {
        RowLook { region_scale_units: Some(content_units), ..self }
    }

    pub const fn flat(self) -> RowLook {
        RowLook { flat: Some(true), ..self }
    }

    pub const fn embossed(self) -> RowLook {
        RowLook { flat: Some(false), ..self }
    }

    pub const fn with_arrow(self) -> RowLook {
        RowLook { arrow: Some(true), ..self }
    }

    pub const fn without_arrow(self) -> RowLook {
        RowLook { arrow: Some(false), ..self }
    }

    pub const fn menu(self) -> RowLook {
        RowLook { opens_menu: true, ..self }
    }

    pub const fn pressed(self, on: bool) -> RowLook {
        RowLook { pressed: Some(on), ..self }
    }

    pub const fn dimmed(self) -> RowLook {
        RowLook { dimmed: true, ..self }
    }

    pub const fn alert(self, alerting: bool) -> RowLook {
        RowLook { alert: alerting, ..self }
    }

    pub const fn default_action(self) -> RowLook {
        RowLook { default_action: true, ..self }
    }

    pub const fn tab(self) -> RowLook {
        RowLook { tab: true, ..self }
    }

    pub const fn toolbar_item(self) -> RowLook {
        RowLook { toolbar_item: true, ..self }
    }

    pub const fn typed_icon(self) -> RowLook {
        RowLook { typed_icon: true, ..self }
    }

    pub const fn clearing_text(self) -> RowLook {
        RowLook { clears_text: true, ..self }
    }

    pub const fn text_left(self) -> RowLook {
        RowLook { text_left: true, ..self }
    }

    pub const fn text_turned(self, quarter_turns: u8) -> RowLook {
        RowLook { text_quarter_turns: quarter_turns, ..self }
    }

    pub fn within(self, outer: RowLook) -> RowLook {
        RowLook {
            width: self.width.or(outer.width),
            least_width: self.least_width.or(outer.least_width),
            scale_x: self.scale_x.or(outer.scale_x),
            region_scale_units: self.region_scale_units.or(outer.region_scale_units),
            flat: self.flat.or(outer.flat),
            arrow: self.arrow.or(outer.arrow),
            opens_menu: self.opens_menu || outer.opens_menu,
            pressed: self.pressed.or(outer.pressed),
            dimmed: self.dimmed || outer.dimmed,
            alert: self.alert || outer.alert,
            default_action: self.default_action || outer.default_action,
            tab: self.tab || outer.tab,
            text_left: self.text_left || outer.text_left,
            toolbar_item: self.toolbar_item || outer.toolbar_item,
            typed_icon: self.typed_icon || outer.typed_icon,
            clears_text: self.clears_text || outer.clears_text,
            text_quarter_turns: if self.text_quarter_turns != 0 {
                self.text_quarter_turns
            } else {
                outer.text_quarter_turns
            },
        }
    }
}
