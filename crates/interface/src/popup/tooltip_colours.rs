use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

const VALUE_BACKGROUND_SHARE: f32 = 0.2;
const DIMMED_BACKGROUND_SHARE: f32 = 0.5;
const ACTIVE_TEXT_SHARE: f32 = 0.3;
const ALERT_TEXT_SHARE: f32 = 0.3;
const ACTIVE_BLUE: Rgba = Rgba::new(0.4, 0.55, 0.75, 1.0);

#[derive(
    Clone,
    Copy,
    Debug,
    Default,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    JsonSchema,
    melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum TooltipColourId {
    #[default]
    Main,
    Value,
    Active,
    Normal,
    Dimmed,
    Alert,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipColours {
    pub inner: Rgba,
    pub outline: Rgba,
    pub roundness: f32,
    pub main: Rgba,
    pub value: Rgba,
    pub active: Rgba,
    pub normal: Rgba,
    pub dimmed: Rgba,
    pub alert: Rgba,
}

pub fn blended(towards: Rgba, from: Rgba, share: f32) -> Rgba {
    Rgba::new(
        (1.0 - share) * from.red + share * towards.red,
        (1.0 - share) * from.green + share * towards.green,
        (1.0 - share) * from.blue + share * towards.blue,
        from.alpha,
    )
}

impl TooltipColours {
    pub fn of_drawn_theme() -> Self {
        let theme = drawn_theme();
        let tooltip = theme.tooltip;
        let main = tooltip.text;

        Self {
            inner: tooltip.inner,
            outline: tooltip.outline,
            roundness: tooltip.roundness,
            main,
            value: blended(tooltip.inner, main, VALUE_BACKGROUND_SHARE),
            active: blended(main, ACTIVE_BLUE, ACTIVE_TEXT_SHARE),
            normal: main,
            dimmed: blended(tooltip.inner, main, DIMMED_BACKGROUND_SHARE),
            alert: blended(main, theme.report_error, ALERT_TEXT_SHARE),
        }
    }

    pub fn of_id(&self, colour_id: TooltipColourId) -> Rgba {
        match colour_id {
            TooltipColourId::Main => self.main,
            TooltipColourId::Value => self.value,
            TooltipColourId::Active => self.active,
            TooltipColourId::Normal => self.normal,
            TooltipColourId::Dimmed => self.dimmed,
            TooltipColourId::Alert => self.alert,
        }
    }
}
