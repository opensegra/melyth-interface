use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

const PLAIN_ICON_ONLY_PAD_FACTOR: f32 = 0.0;
const MENU_ICON_ONLY_PAD_FACTOR: f32 = 0.6;
const BARE_POPOVER_ICON_ONLY_PAD_FACTOR: f32 = 0.0;
const SWATCH_UNIT_FACTOR: f32 = 2.0;
const NUMBER_TEXT_PAD_FACTOR: f32 = 1.5;

fn widget_unit_points() -> f32 {
    reference_scale_roots().widget_unit_points()
}

pub fn icon_toggle_width_points() -> f32 {
    widget_unit_points() * (1.0 + PLAIN_ICON_ONLY_PAD_FACTOR)
}

pub fn icon_menu_width_points() -> f32 {
    widget_unit_points() * (1.0 + MENU_ICON_ONLY_PAD_FACTOR)
}

pub fn joined_arrow_width_points() -> f32 {
    widget_unit_points() * (1.0 + BARE_POPOVER_ICON_ONLY_PAD_FACTOR)
}

pub fn swatch_width_points() -> f32 {
    widget_unit_points() * SWATCH_UNIT_FACTOR
}

pub fn number_text_pad_points() -> f32 {
    (widget_unit_points() * NUMBER_TEXT_PAD_FACTOR).ceil()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_header_button_width_is_the_reference_s_own_multiple_of_the_widget_unit() {
        assert_eq!(widget_unit_points(), 20.0);
        assert_eq!(icon_toggle_width_points(), 20.0);
        assert_eq!(icon_menu_width_points(), 32.0);
        assert_eq!(
            joined_arrow_width_points(),
            20.0,
            "a header popover with neither icon nor text keeps text_pad_compact, whose icon_only factor is 0, so \
             text_icon_width_ex returns unit_x * (1 + 0) = one widget unit \
             (blender/source/blender/editors/interface/interface_layout.cc:415, :2965-2976, :428-441)"
        );
        assert_eq!(swatch_width_points(), 40.0);
        assert_eq!(number_text_pad_points(), 30.0);
    }
}
