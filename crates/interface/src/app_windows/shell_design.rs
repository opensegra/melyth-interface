use melyth_foundation::interface_theme::drawn_theme::drawn_theme;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

pub const CURSOR_RING_UNITS: f64 = 0.5;
pub const CURSOR_TICK_INNER_UNITS: f64 = 0.25;
pub const CURSOR_TICK_OUTER_UNITS: f64 = 1.0;
pub const CURSOR_RING_SEGMENTS: f64 = 12.0;

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellSpacing {
    pub small: f64,
    pub regular: f64,
    pub roomy: f64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellRadius {
    pub small: f64,
    pub card: f64,
    pub floating: f64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellSizes {
    pub main_window_width: f64,
    pub main_window_height: f64,
    pub main_window_minimum_width: f64,
    pub main_window_minimum_height: f64,
    pub window_step: f64,
    pub image_settings_width: f64,
    pub welcome_column_width: f64,
    pub about_width: f64,
    pub about_icon_side: f64,
    pub spreadsheet_narrow_cell: f64,
    pub toolbar_popup_row: f64,
    pub toolbar_popup_width: f64,
    pub status_bar: f64,
    pub navigation_gizmo: f64,
    pub ndof_settings_width: f64,
    pub settings_width: f64,
    pub compact_inspector_width: f64,
    pub inspector_width: f64,
    pub inspector_outliner_share: f64,
    pub inspector_maximum_width: f64,
    pub icon_rail_width: f64,
    pub keymap_settings_height: f64,
    pub cursor_ring: f64,
    pub cursor_tick_inner: f64,
    pub cursor_tick_outer: f64,
    pub cursor_dash: f64,
    pub statistics_popover_width: f64,
    pub sheet_width: f64,
    pub recovery_list_height: f64,
    pub recovery_panel_width: f64,
    pub rule: f64,
    pub playhead: f64,
    pub command_search_width: f64,
    pub rename_popover_width: f64,
    pub command_search_list: f64,
    pub command_search_offset: f64,
    pub popover_width: f64,
    pub batch_rename_width: f64,
    pub hidden_region_tab: f64,
    pub header_overflow_fade: f64,
    pub list_icon_side: f64,
    pub animation_player_width: f64,
    pub animation_player_height: f64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellCaches {
    pub kept_player_pictures: u32,
    pub player_picture_stride: u64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellTimings {
    pub check_views_poll_milliseconds: u64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellShades {
    pub card: f64,
    pub playhead: f64,
    pub hidden_region_tab: f64,
    pub header_overflow_fade: f64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellColor {
    pub red: f64,
    pub green: f64,
    pub blue: f64,
    pub alpha: f64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct AdaptiveGrey {
    pub dark: f64,
    pub light: f64,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellPalette {
    pub viewport_background: AdaptiveGrey,
    pub render_region: ShellColor,
    pub locked_camera: ShellColor,
    pub ruler_dash: ShellColor,
    pub ruler_text: ShellColor,
    pub ruler_text_back: ShellColor,
    pub paint_curve_selected: ShellColor,
    pub paint_curve_handle: ShellColor,
    pub paint_curve_pivot: ShellColor,
    pub paint_curve_shadow: ShellColor,
    pub paint_curve_line: ShellColor,
    pub paint_curve_unselected: ShellColor,
    pub camera_sensor: ShellColor,
    pub cursor_red: ShellColor,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShellDesignNumbers {
    pub spacing: ShellSpacing,
    pub radius: ShellRadius,
    pub sizes: ShellSizes,
    pub shades: ShellShades,
    pub timings: ShellTimings,
    pub caches: ShellCaches,
    pub palette: ShellPalette,
}

pub fn shell_design_numbers() -> ShellDesignNumbers {
    let widget_unit_points = f64::from(drawn_theme().widget_unit_points);

    ShellDesignNumbers {
        spacing: ShellSpacing { small: 4.0, regular: 8.0, roomy: 12.0 },
        radius: ShellRadius { small: 4.0, card: 10.0, floating: 12.0 },
        sizes: ShellSizes {
            main_window_width: 1320.0,
            main_window_height: 820.0,
            main_window_minimum_width: 900.0,
            main_window_minimum_height: 560.0,
            window_step: 30.0,
            image_settings_width: 360.0,
            welcome_column_width: 220.0,
            about_width: 300.0,
            about_icon_side: 128.0,
            spreadsheet_narrow_cell: 44.0,
            toolbar_popup_row: 22.0,
            toolbar_popup_width: 260.0,
            status_bar: 22.0,
            navigation_gizmo: 80.0,
            ndof_settings_width: 380.0,
            settings_width: 560.0,
            compact_inspector_width: 150.0,
            inspector_width: 340.0,
            inspector_outliner_share: 0.183,
            inspector_maximum_width: 640.0,
            icon_rail_width: 44.0,
            keymap_settings_height: 520.0,
            cursor_ring: CURSOR_RING_UNITS * widget_unit_points,
            cursor_tick_inner: CURSOR_TICK_INNER_UNITS * widget_unit_points,
            cursor_tick_outer: CURSOR_TICK_OUTER_UNITS * widget_unit_points,
            cursor_dash: std::f64::consts::PI * widget_unit_points / CURSOR_RING_SEGMENTS,
            statistics_popover_width: 300.0,
            sheet_width: 520.0,
            recovery_list_height: 280.0,
            recovery_panel_width: 640.0,
            rule: 1.0,
            playhead: 2.0,
            command_search_width: 560.0,
            rename_popover_width: 280.0,
            command_search_list: 320.0,
            command_search_offset: 72.0,
            popover_width: 260.0,
            batch_rename_width: 400.0,
            hidden_region_tab: 20.0,
            header_overflow_fade: 16.0,
            list_icon_side: 12.0,
            animation_player_width: 640.0,
            animation_player_height: 360.0,
        },
        shades: ShellShades { card: 0.5, playhead: 0.6, hidden_region_tab: 0.4, header_overflow_fade: 0.35 },
        timings: ShellTimings { check_views_poll_milliseconds: 250 },
        caches: ShellCaches { kept_player_pictures: 64, player_picture_stride: 4 },
        palette: ShellPalette {
            viewport_background: AdaptiveGrey { dark: 0.24, light: 0.39 },
            render_region: ShellColor { red: 1.0, green: 0.25, blue: 0.25, alpha: 1.0 },
            locked_camera: ShellColor { red: 1.0, green: 0.0, blue: 0.0, alpha: 1.0 },
            ruler_dash: ShellColor { red: 0.67, green: 0.67, blue: 0.67, alpha: 1.0 },
            ruler_text: ShellColor { red: 0.902, green: 0.902, blue: 0.902, alpha: 1.0 },
            ruler_text_back: ShellColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.5 },
            paint_curve_selected: ShellColor { red: 1.0, green: 0.478, blue: 0.0, alpha: 1.0 },
            paint_curve_handle: ShellColor { red: 0.961, green: 0.945, blue: 0.302, alpha: 1.0 },
            paint_curve_pivot: ShellColor { red: 0.388, green: 1.0, blue: 1.0, alpha: 1.0 },
            paint_curve_shadow: ShellColor { red: 0.0, green: 0.0, blue: 0.0, alpha: 0.5 },
            paint_curve_line: ShellColor { red: 0.9, green: 0.9, blue: 1.0, alpha: 0.5 },
            paint_curve_unselected: ShellColor { red: 1.0, green: 1.0, blue: 1.0, alpha: 0.5 },
            camera_sensor: ShellColor { red: 100.0 / 255.0, green: 100.0 / 255.0, blue: 100.0 / 255.0, alpha: 1.0 },
            cursor_red: ShellColor { red: 1.0, green: 0.2, blue: 0.2, alpha: 1.0 },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

    #[test]
    fn the_main_window_opens_at_the_size_the_shell_drew() {
        let numbers = shell_design_numbers();

        assert_eq!(numbers.sizes.main_window_width, 1320.0);
        assert_eq!(numbers.sizes.main_window_height, 820.0);
        assert_eq!(numbers.sizes.main_window_minimum_width, 900.0);
        assert_eq!(numbers.sizes.main_window_minimum_height, 560.0);
        assert_eq!(numbers.spacing.roomy, 12.0);
        assert_eq!(numbers.radius.floating, 12.0);
        assert_eq!(numbers.shades.header_overflow_fade, 0.35);
    }

    #[test]
    fn the_shell_s_window_step_is_a_window_size_and_not_an_area_header_s_height() {
        let numbers = shell_design_numbers();

        assert_eq!(numbers.sizes.window_step, 30.0, "the shell sizes its sheets and host frames in 30-point steps");
        assert_ne!(
            numbers.sizes.window_step,
            f64::from(HEADER_POINTS),
            "the area header strip is 26 points (ED_area_headersize(), \
             blender/source/blender/editors/screen/area.cc:4034); the shell's step is a different measure and must \
             not be read as that height"
        );
    }

    #[test]
    fn the_paint_cursor_keeps_the_colours_the_reference_draws() {
        let painted = shell_design_numbers().palette.paint_curve_selected;

        assert_eq!(painted, ShellColor { red: 1.0, green: 0.478, blue: 0.0, alpha: 1.0 });
    }

    #[test]
    fn the_viewport_background_differs_between_the_two_appearances() {
        let background = shell_design_numbers().palette.viewport_background;

        assert!(background.dark < background.light);
    }
}
