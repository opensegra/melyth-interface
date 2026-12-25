const ICON_ONLY_UNITS: f32 = 1.0;
const MENU_TEXT_UNITS: f32 = 0.75;
const COMPACT_TEXT_UNITS: f32 = 1.25;
const MENU_ICON_UNITS: f32 = 0.35;
const FORCED_MENU_TEXT_UNITS: f32 = 1.85;
const FORCED_MENU_ICON_ONLY_UNITS: f32 = 0.6;
const OPERATOR_TEXT_UNITS: f32 = 1.5;
const OPERATOR_ICON_UNITS: f32 = 0.25;
const LABEL_TEXT_UNITS: f32 = 0.25;
const LABEL_ICON_UNITS: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextIconPad {
    pub text_units: f32,
    pub icon_units: f32,
    pub icon_only_units: f32,
}

pub const OPERATOR_PAD: TextIconPad =
    TextIconPad { text_units: OPERATOR_TEXT_UNITS, icon_units: OPERATOR_ICON_UNITS, icon_only_units: 0.0 };
pub const MENU_PAD: TextIconPad =
    TextIconPad { text_units: MENU_TEXT_UNITS, icon_units: MENU_ICON_UNITS, icon_only_units: 0.0 };
pub const POPOVER_PAD: TextIconPad =
    TextIconPad { text_units: COMPACT_TEXT_UNITS, icon_units: MENU_ICON_UNITS, icon_only_units: 0.0 };
pub const ICON_MENU_PAD: TextIconPad = TextIconPad {
    text_units: FORCED_MENU_TEXT_UNITS,
    icon_units: MENU_ICON_UNITS,
    icon_only_units: FORCED_MENU_ICON_ONLY_UNITS,
};
pub const LABEL_PAD: TextIconPad =
    TextIconPad { text_units: LABEL_TEXT_UNITS, icon_units: LABEL_ICON_UNITS, icon_only_units: 0.0 };

impl TextIconPad {
    pub fn padded_width_points(self, unit_points: f32, named: bool, has_icon: bool, text_points: f32) -> f32 {
        if !named {
            let icon_only_units = if has_icon { self.icon_only_units } else { 0.0 };

            return unit_points * (ICON_ONLY_UNITS + icon_only_units);
        }

        let icon_units = if has_icon { self.icon_units } else { 0.0 };

        text_points.trunc() + (unit_points * (self.text_units + icon_units)).ceil()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_label_s_measured_width_is_truncated_as_the_reference_s_blf_width_is() {
        assert_eq!(
            OPERATOR_PAD.padded_width_points(20.0, true, false, 40.9),
            70.0,
            "text_icon_width_ex adds fontstyle_string_width_with_block_aspect, which truncates BLF_width, to \
             ceilf(unit_x * margin) (blender/source/blender/editors/interface/interface_layout.cc:452-454, \
             blender/source/blender/editors/interface/interface_style.cc:459-467)"
        );
        assert_eq!(OPERATOR_PAD.padded_width_points(20.0, true, false, 41.0), 71.0);
    }

    #[test]
    fn each_family_pads_by_the_reference_s_own_factors() {
        assert_eq!(OPERATOR_PAD.padded_width_points(20.0, true, false, 40.0), 70.0);
        assert_eq!(OPERATOR_PAD.padded_width_points(20.0, true, true, 40.0), 75.0);
        assert_eq!(MENU_PAD.padded_width_points(20.0, true, false, 40.0), 55.0);
        assert_eq!(
            POPOVER_PAD.padded_width_points(20.0, true, false, 40.0),
            65.0,
            "text_pad_compact is {{1.25, 0.35}} and a header popover with no icon keeps it, so 40 + ceil(1.25 * 20) \
             (blender/source/blender/editors/interface/interface_layout.cc:415, :2965-2976)"
        );
        assert_eq!(ICON_MENU_PAD.padded_width_points(20.0, true, true, 40.0), 84.0);
        assert_eq!(LABEL_PAD.padded_width_points(20.0, true, false, 40.0), 45.0);
    }

    #[test]
    fn an_item_with_no_label_is_one_unit_wide_unless_it_is_a_forced_menu_with_an_icon() {
        assert_eq!(OPERATOR_PAD.padded_width_points(20.0, false, true, 0.0), 20.0);
        assert_eq!(ICON_MENU_PAD.padded_width_points(20.0, false, true, 0.0), 32.0);
        assert_eq!(ICON_MENU_PAD.padded_width_points(20.0, false, false, 0.0), 20.0);
    }
}
