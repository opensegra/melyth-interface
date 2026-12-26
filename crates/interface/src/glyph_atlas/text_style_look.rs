use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use melyth_foundation::interface_theme::drawn_values::DrawnNumber;
use melyth_interface_draw::draw_list::TextStyle;

pub const PLAIN_WEIGHT: u16 = 400;

const LARGEST_SMALL_BLUR: f32 = 4.0;
const LARGE_BLUR: f32 = 5.0;

struct DrawnTextStyle {
    points: DrawnNumber,
    weight: DrawnNumber,
    shadow_kind: DrawnNumber,
    shadow_right: DrawnNumber,
    shadow_up: DrawnNumber,
    shadow_alpha: DrawnNumber,
    shadow_brightness: DrawnNumber,
}

static WIDGET: DrawnTextStyle = DrawnTextStyle {
    points: DrawnNumber::new("style.widget.points", 11.0),
    weight: DrawnNumber::new("style.widget.character_weight", 400.0),
    shadow_kind: DrawnNumber::new("style.widget.shadow", 1.0),
    shadow_right: DrawnNumber::new("style.widget.shadow_offset_x", 0.0),
    shadow_up: DrawnNumber::new("style.widget.shadow_offset_y", -1.0),
    shadow_alpha: DrawnNumber::new("style.widget.shadow_alpha", 0.5),
    shadow_brightness: DrawnNumber::new("style.widget.shadow_value", 0.0),
};

static PANEL_TITLE: DrawnTextStyle = DrawnTextStyle {
    points: DrawnNumber::new("style.panel_title.points", 11.0),
    weight: DrawnNumber::new("style.panel_title.character_weight", 400.0),
    shadow_kind: DrawnNumber::new("style.panel_title.shadow", 3.0),
    shadow_right: DrawnNumber::new("style.panel_title.shadow_offset_x", 0.0),
    shadow_up: DrawnNumber::new("style.panel_title.shadow_offset_y", -1.0),
    shadow_alpha: DrawnNumber::new("style.panel_title.shadow_alpha", 0.5),
    shadow_brightness: DrawnNumber::new("style.panel_title.shadow_value", 0.0),
};

static TOOLTIP: DrawnTextStyle = DrawnTextStyle {
    points: DrawnNumber::new("style.tooltip.points", 11.0),
    weight: DrawnNumber::new("style.tooltip.character_weight", 400.0),
    shadow_kind: DrawnNumber::new("style.tooltip.shadow", 1.0),
    shadow_right: DrawnNumber::new("style.tooltip.shadow_offset_x", 0.0),
    shadow_up: DrawnNumber::new("style.tooltip.shadow_offset_y", -1.0),
    shadow_alpha: DrawnNumber::new("style.tooltip.shadow_alpha", 0.5),
    shadow_brightness: DrawnNumber::new("style.tooltip.shadow_value", 0.0),
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextShadow {
    pub kind: f32,
    pub reach_pixels: f32,
    pub offset_pixels: [f32; 2],
    pub colour: Rgba,
}

fn drawn_style(style: TextStyle) -> Option<&'static DrawnTextStyle> {
    match style {
        TextStyle::Widget => Some(&WIDGET),
        TextStyle::PanelTitle => Some(&PANEL_TITLE),
        TextStyle::Tooltip => Some(&TOOLTIP),
        TextStyle::Plain => None,
    }
}

fn blur_reach_pixels(kind: f32) -> f32 {
    if kind > LARGEST_SMALL_BLUR && kind <= LARGE_BLUR { 2.0 } else { 1.0 }
}

pub fn widget_text_points() -> f32 {
    drawn_theme().text_size_points
}

pub fn text_style_points(style: TextStyle) -> f32 {
    drawn_style(style).map_or_else(widget_text_points, |drawn| drawn.points.drawn())
}

pub fn text_style_weight(style: TextStyle) -> u16 {
    drawn_style(style).map_or(PLAIN_WEIGHT, |drawn| drawn.weight.drawn().round() as u16)
}

pub fn text_style_shadow(style: TextStyle) -> Option<TextShadow> {
    let drawn = drawn_style(style)?;
    let (kind, alpha) = (drawn.shadow_kind.drawn(), drawn.shadow_alpha.drawn());

    if kind < 1.0 || alpha <= 0.0 {
        return None;
    }

    let offset_pixels = [drawn.shadow_right.drawn(), -drawn.shadow_up.drawn()];
    let farthest_offset = offset_pixels[0].abs().max(offset_pixels[1].abs());

    Some(TextShadow {
        kind,
        reach_pixels: blur_reach_pixels(kind) + farthest_offset,
        offset_pixels,
        colour: Rgba { alpha, ..Rgba::grey(drawn.shadow_brightness.drawn()) },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_styles_cast_the_reference_s_shadows() {
        let widget = text_style_shadow(TextStyle::Widget).unwrap_or_else(|| panic!("widget text has a shadow"));

        assert_eq!((widget.kind, widget.reach_pixels), (1.0, 2.0));
        assert_eq!(widget.offset_pixels, [0.0, 1.0], "one pixel below the text");
        assert_eq!(widget.colour, Rgba::new(0.0, 0.0, 0.0, 0.5));
        assert_eq!(text_style_shadow(TextStyle::PanelTitle).map(|shadow| shadow.kind), Some(3.0));
        assert_eq!(text_style_shadow(TextStyle::Plain), None);
        assert_eq!(text_style_weight(TextStyle::Tooltip), PLAIN_WEIGHT);
    }

    #[test]
    fn only_the_wide_blur_reaches_two_pixels() {
        assert_eq!([1.0, 3.0, 4.0, 5.0, 6.0].map(blur_reach_pixels), [1.0, 1.0, 1.0, 2.0, 1.0]);
    }
}
