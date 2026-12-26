use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WidgetEmboss {
    On,
    Off,
}

pub struct LabelWithIcon<'paint> {
    pub label: &'paint str,
    pub icon: Option<&'paint str>,
    pub rect: PointRect,
    pub alignment: TextAlignment,
    pub text_colour: Rgba,
    pub icon_tint: Rgba,
    pub emboss: WidgetEmboss,
}

impl<'paint> LabelWithIcon<'paint> {
    pub fn embossed(
        label: &'paint str,
        icon: Option<&'paint str>,
        rect: PointRect,
        alignment: TextAlignment,
        colour: Rgba,
    ) -> Self {
        Self { label, icon, rect, alignment, text_colour: colour, icon_tint: colour, emboss: WidgetEmboss::On }
    }

    pub fn embossless(
        label: &'paint str,
        icon: Option<&'paint str>,
        rect: PointRect,
        alignment: TextAlignment,
        colour: Rgba,
    ) -> Self {
        Self { label, icon, rect, alignment, text_colour: colour, icon_tint: colour, emboss: WidgetEmboss::Off }
    }

    pub fn tinted(mut self, icon_tint: Rgba) -> Self {
        self.icon_tint = icon_tint;

        self
    }
}
