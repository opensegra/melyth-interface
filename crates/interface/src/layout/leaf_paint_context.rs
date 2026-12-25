use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetStates;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

pub struct LeafPaintContext<'frame> {
    pub values: &'frame HashMap<String, ShownValue>,
    pub states: &'frame WidgetStates,
    pub theme: &'frame InterfaceTheme,
    pub atlas: &'frame mut TextMeasure,
    pub property_split: bool,
    pub zoom: f32,
}
