use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, WidgetStates};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::bar_items::bar_items_of;
use crate::layout::header_strip::{
    HeaderItem, HeaderShown, HeaderStrip, LaidOutHeader, apply_widget_states, control_in, place_measured_items,
    spread_of,
};
use crate::panels::panel_row::PanelRow;
use melyth_foundation::interface_theme::space_colours::SpaceKind;

pub fn header_shape_of<Shape: Hash>(shape: &Shape) -> u64 {
    let mut hasher = DefaultHasher::new();

    shape.hash(&mut hasher);

    hasher.finish()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeptHeader {
    items: Vec<HeaderItem>,
    widths: Vec<f32>,
    gaps: Vec<f32>,
    measured_text_size_points: f32,
    shape: Option<u64>,
    rows: Vec<PanelRow>,
    values: HashMap<String, ShownValue>,
}

impl KeptHeader {
    pub fn holds_shape(&self, shape: u64) -> bool {
        self.shape == Some(shape)
    }

    pub fn hold(&mut self, shape: u64, items: Vec<HeaderItem>) {
        self.items = items;
        self.widths.clear();
        self.gaps.clear();
        self.shape = Some(shape);
        self.rows.clear();
        self.values.clear();
    }

    pub fn hold_rows(
        &mut self,
        rows: Vec<PanelRow>,
        values: HashMap<String, ShownValue>,
        theme: &InterfaceTheme,
        atlas: &mut TextMeasure,
    ) -> bool {
        if self.shape.is_none() && !self.items.is_empty() && self.rows == rows && self.values == values {
            return false;
        }

        self.items = bar_items_of(&rows, &values, theme, atlas);
        self.widths.clear();
        self.gaps.clear();
        self.shape = None;
        self.rows = rows;
        self.values = values;

        true
    }

    pub fn rows(&self) -> &[PanelRow] {
        &self.rows
    }

    pub fn items(&self) -> &[HeaderItem] {
        &self.items
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn measured_widths(&self) -> &[f32] {
        &self.widths
    }

    pub fn show_number(&mut self, control_id: &str, shown: &ShownValue, shown_text: &str) {
        for placed in &mut self.items {
            let HeaderItem::Number { control, value_text, .. } = placed else { continue };

            if control.control_id != control_id {
                continue;
            }

            if let Some(HitAction::SetProperty { current, .. }) = control.action.as_mut() {
                *current = shown.clone();
            }
            if value_text == shown_text {
                continue;
            }

            *value_text = shown_text.to_owned();
        }
    }

    pub fn show_states(&mut self, states: &WidgetStates) -> Option<String> {
        for placed in &mut self.items {
            match placed {
                HeaderItem::Choice { hovered_option, .. } => *hovered_option = None,
                HeaderItem::Field { editing, .. } | HeaderItem::Number { editing, .. } => *editing = None,
                _ => {}
            }

            if let Some(control) = control_in(placed) {
                control.held = false;
            }
        }

        apply_widget_states(&mut self.items, states)
    }

    fn measured(&mut self, theme: &InterfaceTheme, atlas: &mut TextMeasure) {
        if self.widths.len() == self.items.len() && self.measured_text_size_points == theme.text_size_points {
            return;
        }

        let (widths, gaps) = spread_of(&self.items, theme, atlas);

        self.widths = widths;
        self.gaps = gaps;
        self.measured_text_size_points = theme.text_size_points;
    }
}

impl HeaderStrip {
    pub fn laid_out_kept(
        &mut self,
        bar: PointRect,
        kept: &mut KeptHeader,
        hovered: Option<&str>,
        space: SpaceKind,
        theme: &InterfaceTheme,
        atlas: &mut TextMeasure,
    ) -> LaidOutHeader {
        let shown = HeaderShown { scrolled_points: self.offset_points(), hovered, space };
        let laid = lay_out_kept_header(bar, kept, shown, theme, atlas);

        self.adopt_laid(&laid);

        laid
    }
}

pub fn lay_out_kept_header(
    bar: PointRect,
    kept: &mut KeptHeader,
    shown: HeaderShown<'_>,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) -> LaidOutHeader {
    kept.measured(theme, atlas);

    place_measured_items(bar, &kept.items, (&kept.widths, &kept.gaps), shown, theme, atlas)
}

#[cfg(test)]
mod tests {
    use crate::glyph_atlas::GlyphAtlas;
    use crate::hit_path::hit_list::{TextEditing, WidgetStates};
    use melyth_foundation::interface_theme::space_colours::SpaceKind;

    use super::*;
    use crate::layout::default_theme::default_theme;
    use crate::layout::header_strip::HEADER_HEIGHT_POINTS;
    use crate::layout::header_widget::HeaderControl;
    use crate::layout::widget_identity::widget_id_of;

    const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

    fn system_atlas() -> GlyphAtlas {
        let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

        GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
    }

    fn two_items() -> Vec<HeaderItem> {
        vec![
            HeaderItem::Menu(HeaderControl::new("view", "View").labelled("View").with_arrow()),
            HeaderItem::Toggle { control: HeaderControl::new("pin", "Pin").with_icon("PINNED"), on: false },
        ]
    }

    fn pressing(control_id: &str) -> WidgetStates {
        WidgetStates {
            hovered: None,
            pressed: Some(widget_id_of(control_id)),
            dragging: None,
            landing: None,
            editing: TextEditing::default(),
        }
    }

    #[test]
    fn a_kept_header_keeps_its_items_while_its_shape_holds() {
        let shape = header_shape_of(&("spreadsheet", true, 3_usize));
        let mut kept = KeptHeader::default();

        assert!(!kept.holds_shape(shape));

        kept.hold(shape, two_items());

        assert!(kept.holds_shape(shape));
        assert!(!kept.holds_shape(header_shape_of(&("spreadsheet", false, 3_usize))));
        assert_eq!(kept.items().len(), 2);
    }

    #[test]
    fn a_kept_header_measures_once_and_places_the_same_way_as_a_fresh_one() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
        let items = two_items();
        let fresh = crate::layout::header_strip::lay_out_header(
            bar,
            &items,
            HeaderShown::in_space(SpaceKind::View3d),
            &theme,
            &mut atlas,
        );
        let mut kept = KeptHeader::default();

        kept.hold(header_shape_of(&"spreadsheet"), items);

        let first = lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
        let again = lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

        assert_eq!(first, fresh);
        assert_eq!(again, fresh);
    }

    #[test]
    fn a_kept_header_measures_no_text_again_while_its_shape_holds() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
        let mut kept = KeptHeader::default();

        kept.hold(header_shape_of(&"spreadsheet"), two_items());
        lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

        let measured = kept.measured_widths().as_ptr();
        let held = kept.items().as_ptr();

        kept.show_states(&pressing("pin"));
        lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

        assert_eq!(kept.measured_widths().as_ptr(), measured, "the widths were measured again");
        assert_eq!(kept.items().as_ptr(), held, "the items were built again");

        kept.hold(header_shape_of(&"spreadsheet with a filter"), two_items());
        lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

        assert_eq!(kept.measured_widths().len(), 2);
    }

    #[test]
    fn a_kept_header_shows_a_new_number_without_measuring_a_fixed_width_field_again() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
        let mut kept = KeptHeader::default();
        let frame_field = |value_text: &str| {
            vec![HeaderItem::Number {
                control: HeaderControl::new("scene.frame_current", "Current Frame").sized(60.0),
                value_text: value_text.to_owned(),
                editing: None,
            }]
        };

        kept.hold(header_shape_of(&"timeline"), frame_field("24"));
        lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

        let measured = kept.measured_widths().as_ptr();
        let held = kept.items().as_ptr();

        kept.show_number("scene.frame_current", &ShownValue::Whole(97), "97");

        let laid = lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
        let fresh = crate::layout::header_strip::lay_out_header(
            bar,
            &frame_field("97"),
            HeaderShown::in_space(SpaceKind::View3d),
            &theme,
            &mut atlas,
        );

        assert_eq!(kept.measured_widths().as_ptr(), measured, "the widths were measured again");
        assert_eq!(kept.items().as_ptr(), held, "the items were built again");
        assert_eq!(laid, fresh);
    }

    #[test]
    fn a_self_sizing_number_field_measures_the_strip_no_second_time_for_a_new_value() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let bar = PointRect::new(0.0, 0.0, 300.0, HEADER_HEIGHT_POINTS);
        let frame_field = |value_text: &str| {
            vec![HeaderItem::Number {
                control: HeaderControl::new("scene.frame_current", "Current Frame").labelled("Frame"),
                value_text: value_text.to_owned(),
                editing: None,
            }]
        };
        let mut kept = KeptHeader::default();

        kept.hold(header_shape_of(&"timeline"), frame_field("24"));
        lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);

        let measured = kept.measured_widths().as_ptr();
        let name_width = kept.measured_widths().first().copied().unwrap_or_default();

        kept.show_number("scene.frame_current", &ShownValue::Whole(1_048_574), "1048574");

        let laid = lay_out_kept_header(bar, &mut kept, HeaderShown::in_space(SpaceKind::View3d), &theme, &mut atlas);
        let shown_items = frame_field("1048574");
        let fresh = crate::layout::header_strip::lay_out_header(
            bar,
            &shown_items,
            HeaderShown::in_space(SpaceKind::View3d),
            &theme,
            &mut atlas,
        );

        assert_eq!(
            kept.measured_widths().as_ptr(),
            measured,
            "a number property measures its name alone (interface_layout.cc:1819, :413), so a new value cannot move \
             the width and must not clear the strip's measure"
        );
        assert_eq!(kept.measured_widths().first().copied().unwrap_or_default(), name_width);
        assert_eq!(laid, fresh);
    }

    #[test]
    fn a_kept_header_forgets_the_press_of_the_draw_before() {
        let mut kept = KeptHeader::default();

        kept.hold(header_shape_of(&"spreadsheet"), two_items());

        let held_id = kept.show_states(&pressing("pin"));
        let held = kept.items().iter().filter_map(|placed| match placed {
            HeaderItem::Toggle { control, .. } => Some(control.held),
            _ => None,
        });

        assert_eq!(held_id, None);
        assert_eq!(held.collect::<Vec<bool>>(), [true]);

        kept.show_states(&WidgetStates::default());

        let still_held = kept.items().iter().filter_map(|placed| match placed {
            HeaderItem::Toggle { control, .. } => Some(control.held),
            _ => None,
        });

        assert_eq!(still_held.collect::<Vec<bool>>(), [false]);
    }
}
