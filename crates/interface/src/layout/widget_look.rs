use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::WidgetColours;
use melyth_foundation::interface_theme::drawn_values::{DrawnColour, DrawnNumber};

use crate::hit_path::property_standing::PropertyStanding;

pub const DISABLED_ALPHA_FACTOR: f32 = 0.5;
const OFF_STATE_ICON_ALPHA_FACTOR: f32 = 0.75;
const HOVER_OUTLINE_BLEND: f32 = 0.5;
const ACTIVE_SATURATION_FACTOR: f32 = 1.15;
const ACTIVE_INNER_LIGHT_FACTOR: f32 = 1.2;
const ACTIVE_INNER_DARK_FACTOR: f32 = 1.1;
const ACTIVE_OUTLINE_SELECTED_FACTOR: f32 = 1.15;
const ACTIVE_TEXT_LIGHT_FACTOR: f32 = 1.25;
const ACTIVE_TEXT_DARK_FACTOR: f32 = 0.8;
const SLIDER_LEAST_CONTRAST: f32 = 30.0 / 255.0;

static CHANGED: DrawnColour = DrawnColour::new("user_interface.wcol_state.inner_changed_sel");
static KEYED: DrawnColour = DrawnColour::new("user_interface.wcol_state.inner_key_sel");
static ANIMATED: DrawnColour = DrawnColour::new("user_interface.wcol_state.inner_anim_sel");
static DRIVEN: DrawnColour = DrawnColour::new("user_interface.wcol_state.inner_driven_sel");
static OVERRIDDEN: DrawnColour = DrawnColour::new("user_interface.wcol_state.inner_overridden_sel");
static STATE_BLEND: DrawnNumber = DrawnNumber::new("user_interface.wcol_state.blend", 0.5);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WidgetFlags {
    pub hovered: bool,
    pub selected: bool,
    pub disabled: bool,
    pub standing: Option<PropertyStanding>,
}

pub fn standing_colour(standing: PropertyStanding) -> Rgba {
    match standing {
        PropertyStanding::Changed => CHANGED.rgba(),
        PropertyStanding::Keyed => KEYED.rgba(),
        PropertyStanding::Animated => ANIMATED.rgba(),
        PropertyStanding::Driven => DRIVEN.rgba(),
        PropertyStanding::Overridden => OVERRIDDEN.rgba(),
    }
}

fn tinted_by(colour: Rgba, tint: Rgba) -> Rgba {
    Rgba { alpha: colour.alpha, ..blend_rgba(colour, tint, STATE_BLEND.drawn()) }
}

fn standing_colours(colours: &WidgetColours, standing: PropertyStanding) -> WidgetColours {
    let tint = standing_colour(standing);

    WidgetColours {
        inner: tinted_by(colours.inner, tint),
        inner_selected: tinted_by(colours.inner_selected, tint),
        ..*colours
    }
}

fn with_least_contrast(colour: Rgba, against: Rgba) -> Rgba {
    let apart = grey_level_of(colour) - grey_level_of(against);
    let direction = if apart >= 0.0 { 1.0 } else { -1.0 };
    let missing = (SLIDER_LEAST_CONTRAST - apart.abs()).max(0.0);

    shift_rgb(colour, direction * missing)
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WidgetLook {
    pub inner: Rgba,
    pub outline: Rgba,
    pub mark: Rgba,
    pub text: Rgba,
    pub shade_top: f32,
    pub shade_bottom: f32,
}

impl WidgetLook {
    pub fn resolve(colours: &WidgetColours, flags: WidgetFlags) -> Self {
        let dimmed = if flags.disabled { dimmed_colours(colours) } else { *colours };
        let stood = flags.standing.map_or(dimmed, |standing| standing_colours(&dimmed, standing));
        let active = if flags.hovered { active_colours(&stood) } else { stood };

        let mut look = Self {
            inner: active.inner,
            outline: active.outline,
            mark: active.item,
            text: active.text,
            shade_top: active.shade_top,
            shade_bottom: active.shade_bottom,
        };

        if flags.selected {
            look.inner = active.inner_selected;
            look.outline = active.outline_selected;
            look.text = Rgba { alpha: active.text.alpha, ..active.text_selected };
            std::mem::swap(&mut look.shade_top, &mut look.shade_bottom);
        }

        look
    }

    pub fn mark_fills(&self) -> (Rgba, Rgba) {
        (shift_rgb(self.mark, self.shade_bottom), shift_rgb(self.mark, self.shade_top))
    }

    pub fn slider_fills(&self, standing: Option<PropertyStanding>) -> (Rgba, Rgba) {
        let Some(standing) = standing else { return self.mark_fills() };
        let grey = grey_level_of(self.mark);
        let tinted = tinted_by(Rgba::new(grey, grey, grey, self.mark.alpha), standing_colour(standing));

        Self { mark: with_least_contrast(tinted, self.inner), ..*self }.mark_fills()
    }

    pub fn fill_top(&self) -> Rgba {
        shift_rgb(self.inner, self.shade_top)
    }

    pub fn fill_at(&self, share_down: f32) -> Rgba {
        blend_rgba(self.fill_top(), self.fill_bottom(), share_down)
    }

    pub fn fill_bottom(&self) -> Rgba {
        shift_rgb(self.inner, self.shade_bottom)
    }
}

fn active_colours(colours: &WidgetColours) -> WidgetColours {
    let text_is_lighter = grey_level_of(colours.text) > grey_level_of(colours.inner);

    WidgetColours {
        inner: scale_saturation_lightness(
            colours.inner,
            ACTIVE_SATURATION_FACTOR,
            if text_is_lighter { ACTIVE_INNER_LIGHT_FACTOR } else { ACTIVE_INNER_DARK_FACTOR },
        ),
        outline: blend_rgba(colours.outline, colours.outline_selected, HOVER_OUTLINE_BLEND),
        outline_selected: scale_saturation_lightness(
            colours.outline_selected,
            ACTIVE_SATURATION_FACTOR,
            ACTIVE_OUTLINE_SELECTED_FACTOR,
        ),
        text: scale_saturation_lightness(
            colours.text,
            ACTIVE_SATURATION_FACTOR,
            if text_is_lighter { ACTIVE_TEXT_LIGHT_FACTOR } else { ACTIVE_TEXT_DARK_FACTOR },
        ),
        ..*colours
    }
}

fn dimmed_colours(colours: &WidgetColours) -> WidgetColours {
    let dimmed = |colour: Rgba| Rgba { alpha: colour.alpha * DISABLED_ALPHA_FACTOR, ..colour };

    WidgetColours {
        outline: dimmed(colours.outline),
        outline_selected: dimmed(colours.outline_selected),
        inner: dimmed(colours.inner),
        inner_selected: dimmed(colours.inner_selected),
        item: dimmed(colours.item),
        text: dimmed(colours.text),
        text_selected: dimmed(colours.text_selected),
        ..*colours
    }
}

pub fn off_state_icon_tint(look: &WidgetLook, flags: WidgetFlags) -> Rgba {
    if flags.selected || flags.hovered {
        return look.text;
    }

    Rgba { alpha: look.text.alpha * OFF_STATE_ICON_ALPHA_FACTOR, ..look.text }
}

fn blend_rgba(from: Rgba, towards: Rgba, share: f32) -> Rgba {
    let mixed = |start: f32, end: f32| start + (end - start) * share;

    Rgba::new(
        mixed(from.red, towards.red),
        mixed(from.green, towards.green),
        mixed(from.blue, towards.blue),
        mixed(from.alpha, towards.alpha),
    )
}

fn shift_rgb(colour: Rgba, offset: f32) -> Rgba {
    Rgba::new(
        (colour.red + offset).clamp(0.0, 1.0),
        (colour.green + offset).clamp(0.0, 1.0),
        (colour.blue + offset).clamp(0.0, 1.0),
        colour.alpha,
    )
}

fn grey_level_of(colour: Rgba) -> f32 {
    0.2126 * colour.red + 0.7152 * colour.green + 0.0722 * colour.blue
}

fn scale_saturation_lightness(colour: Rgba, saturation_factor: f32, lightness_factor: f32) -> Rgba {
    let (hue, saturation, lightness) = hsl_of(colour);
    let (red, green, blue) =
        rgb_of_hsl(hue, (saturation * saturation_factor).min(1.0), (lightness * lightness_factor).min(1.0));

    Rgba::new(red, green, blue, colour.alpha)
}

fn hsl_of(colour: Rgba) -> (f32, f32, f32) {
    let largest = colour.red.max(colour.green).max(colour.blue);
    let smallest = colour.red.min(colour.green).min(colour.blue);
    let lightness = (largest + smallest) * 0.5;
    let spread = largest - smallest;
    if spread <= f32::EPSILON {
        return (0.0, 0.0, lightness);
    }

    let saturation = if lightness > 0.5 { spread / (2.0 - largest - smallest) } else { spread / (largest + smallest) };
    let hue_sixths = if largest == colour.red {
        (colour.green - colour.blue) / spread + if colour.green < colour.blue { 6.0 } else { 0.0 }
    } else if largest == colour.green {
        (colour.blue - colour.red) / spread + 2.0
    } else {
        (colour.red - colour.green) / spread + 4.0
    };

    (hue_sixths / 6.0, saturation, lightness)
}

fn rgb_of_hsl(hue: f32, saturation: f32, lightness: f32) -> (f32, f32, f32) {
    if saturation <= f32::EPSILON {
        return (lightness, lightness, lightness);
    }

    let upper =
        if lightness < 0.5 { lightness * (1.0 + saturation) } else { lightness + saturation - lightness * saturation };
    let lower = 2.0 * lightness - upper;

    (
        channel_of_hue(lower, upper, hue + 1.0 / 3.0),
        channel_of_hue(lower, upper, hue),
        channel_of_hue(lower, upper, hue - 1.0 / 3.0),
    )
}

fn channel_of_hue(lower: f32, upper: f32, hue: f32) -> f32 {
    let wrapped_hue = hue.rem_euclid(1.0);

    if wrapped_hue < 1.0 / 6.0 {
        lower + (upper - lower) * 6.0 * wrapped_hue
    } else if wrapped_hue < 0.5 {
        upper
    } else if wrapped_hue < 2.0 / 3.0 {
        lower + (upper - lower) * (2.0 / 3.0 - wrapped_hue) * 6.0
    } else {
        lower
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::default_theme::default_theme;

    #[test]
    fn a_property_state_tints_the_body_and_keeps_its_alpha_and_outline() {
        let colours = default_theme().number;
        let plain = WidgetLook::resolve(&colours, WidgetFlags::default());
        let standings = [
            PropertyStanding::Changed,
            PropertyStanding::Keyed,
            PropertyStanding::Animated,
            PropertyStanding::Driven,
            PropertyStanding::Overridden,
        ];

        for standing in standings {
            let tinted =
                WidgetLook::resolve(&colours, WidgetFlags { standing: Some(standing), ..WidgetFlags::default() });

            assert_ne!(tinted.inner, plain.inner, "{standing:?} is not shown");
            assert_eq!(tinted.inner.alpha, plain.inner.alpha);
            assert_eq!(tinted.outline, plain.outline);
        }
    }

    #[test]
    fn a_keyed_slider_s_filled_part_stands_out_from_its_body() {
        let colours = default_theme().slider;
        let keyed = WidgetFlags { standing: Some(PropertyStanding::Keyed), ..WidgetFlags::default() };
        let look = WidgetLook::resolve(&colours, keyed);
        let flat = WidgetLook { mark: look.inner, ..look };
        let apart = grey_level_of(with_least_contrast(flat.mark, flat.inner)) - grey_level_of(flat.inner);

        assert!(apart.abs() >= SLIDER_LEAST_CONTRAST - 1.0e-3, "only {apart} apart");
        assert_ne!(look.slider_fills(Some(PropertyStanding::Keyed)), look.slider_fills(None));
    }

    #[test]
    fn a_disabled_widget_halves_every_channel_the_theme_block_carries_in_every_state() {
        let theme = default_theme();
        let colours = theme.toggle;
        let states = [
            WidgetFlags { hovered: false, selected: false, disabled: true, standing: None },
            WidgetFlags { hovered: true, selected: false, disabled: true, standing: None },
            WidgetFlags { hovered: false, selected: true, disabled: true, standing: None },
        ];

        for flags in states {
            let dimmed = WidgetLook::resolve(&colours, flags);
            let plain = WidgetLook::resolve(&colours, WidgetFlags { disabled: false, ..flags });

            assert_eq!(dimmed.inner.alpha, plain.inner.alpha * DISABLED_ALPHA_FACTOR, "{flags:?}");
            assert_eq!(dimmed.outline.alpha, plain.outline.alpha * DISABLED_ALPHA_FACTOR, "{flags:?}");
            assert_eq!(dimmed.mark.alpha, plain.mark.alpha * DISABLED_ALPHA_FACTOR, "{flags:?}");
            assert_eq!(dimmed.text.alpha, plain.text.alpha * DISABLED_ALPHA_FACTOR, "{flags:?}");
        }
    }

    #[test]
    fn an_off_state_icon_keeps_three_quarters_of_the_text_alpha_and_a_lit_one_keeps_all_of_it() {
        let theme = default_theme();
        let plain = WidgetFlags::default();
        let look = WidgetLook::resolve(&theme.toggle, plain);
        let off = off_state_icon_tint(&look, plain);
        let selected = WidgetFlags { hovered: false, selected: true, disabled: false, standing: None };
        let lit_look = WidgetLook::resolve(&theme.toggle, selected);

        assert_eq!(off.alpha, look.text.alpha * OFF_STATE_ICON_ALPHA_FACTOR);
        assert_eq!(off_state_icon_tint(&look, WidgetFlags { hovered: true, ..plain }).alpha, look.text.alpha);
        assert_eq!(off_state_icon_tint(&lit_look, selected), lit_look.text);
    }

    #[test]
    fn a_filled_bar_takes_the_mark_colour_with_the_shade_pair_swapped() {
        let theme = default_theme();
        let look = WidgetLook::resolve(&theme.slider, WidgetFlags::default());
        let (fill_top, fill_bottom) = look.mark_fills();

        assert_eq!(fill_top, shift_rgb(look.mark, look.shade_bottom));
        assert_eq!(fill_bottom, shift_rgb(look.mark, look.shade_top));
    }

    #[test]
    fn a_hovered_widget_blends_its_outline_halfway_to_the_selected_one_and_a_selected_one_takes_it_whole() {
        let theme = default_theme();
        let colours = theme.list_item;
        let hovered = WidgetLook::resolve(
            &colours,
            WidgetFlags { hovered: true, selected: false, disabled: false, standing: None },
        );
        let selected = WidgetLook::resolve(
            &colours,
            WidgetFlags { hovered: false, selected: true, disabled: false, standing: None },
        );

        assert_ne!(colours.outline, colours.outline_selected, "the list-item block's two outlines differ");
        assert_eq!(hovered.outline, blend_rgba(colours.outline, colours.outline_selected, HOVER_OUTLINE_BLEND));
        assert_eq!(selected.outline, colours.outline_selected);
    }

    #[test]
    fn a_widget_both_selected_and_hovered_takes_a_brightened_selected_outline() {
        let theme = default_theme();
        let colours = theme.list_item;
        let both = WidgetLook::resolve(
            &colours,
            WidgetFlags { hovered: true, selected: true, disabled: false, standing: None },
        );
        let selected_only = WidgetLook::resolve(
            &colours,
            WidgetFlags { hovered: false, selected: true, disabled: false, standing: None },
        );
        let brightened = scale_saturation_lightness(
            colours.outline_selected,
            ACTIVE_SATURATION_FACTOR,
            ACTIVE_OUTLINE_SELECTED_FACTOR,
        );

        assert_eq!(
            both.outline, brightened,
            "widget_active_color scales wcol->outline_sel by (1, 1.15, 1.15) before the selected state reads it, \
             so a selected hovered widget shows the brightened selected outline \
             (source/melyth/editors/interface/interface_widgets.cc:3060-3067, :5831-5836)"
        );
        assert_ne!(both.outline, selected_only.outline, "and it is not the unbrightened selected outline");
        assert_eq!(selected_only.outline, colours.outline_selected, "while an unhovered selected widget is unchanged");
    }
}
