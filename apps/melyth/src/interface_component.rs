use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_interface::glyph_atlas::GlyphAtlas;

#[derive(Clone, Debug, PartialEq)]
pub struct ComponentPlace {
    pub control_id: String,
    pub frame: PointRect,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComponentLayout {
    pub frame: PointRect,
    pub places: Store<ComponentPlace>,
}

impl ComponentLayout {
    pub fn place(&self, control_id: &str) -> Option<PointRect> {
        self.places.by_id(control_id.to_owned()).map(|place| place.frame)
    }
}

pub struct PaintContext<'paint> {
    pub theme: &'paint InterfaceTheme,
    pub atlas: &'paint mut GlyphAtlas,
    pub pixels_per_point: f32,
}

pub struct ComponentState<Properties> {
    pub state: &'static str,
    pub shade: ThemeShade,
    pub width_points: f32,
    pub height_points: f32,
    pub properties: Properties,
}

pub trait InterfaceComponent {
    type Properties;

    const COMPONENT: &'static str;

    fn laid_out(properties: &Self::Properties, inside: PointRect, context: &mut PaintContext) -> ComponentLayout;

    fn painted(
        properties: &Self::Properties,
        layout: &ComponentLayout,
        context: &mut PaintContext,
        into: &mut DrawList,
    );

    fn states() -> Vec<ComponentState<Self::Properties>>;
}

impl StoredBlock for ComponentPlace {
    type Key = String;

    fn store_key(&self) -> String {
        self.control_id.clone()
    }
}
