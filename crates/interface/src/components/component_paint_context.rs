use std::collections::HashMap;

use crate::glyph_atlas::GlyphAtlas;
use crate::hit_path::hit_list::WidgetStates;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

pub struct ComponentPaintContext {
    pub values: HashMap<String, ShownValue>,
    pub states: WidgetStates,
    pub theme: InterfaceTheme,
    pub atlas: GlyphAtlas,
    pub property_split: bool,
}
