use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::TextEditing;
use std::collections::HashMap;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::bar_items::bar_items_of;
use crate::layout::header_strip::HeaderItem;
use crate::panels::header_bars::{BarField, BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

pub use crate::layout::header_strip::HEADER_HEIGHT_POINTS;

pub const SEARCH_CONTROL_ID: &str = "properties.header.search";
pub const EDITOR_TYPE_CONTROL_ID: &str = "menu.editor_type";
pub const OPTIONS_CONTROL_ID: &str = "popover.PROPERTIES_PT_options";

const OPTIONS_PANEL: &str = "PROPERTIES_PT_options";

const OPTIONS_ARRIVAL: &str = "#653";
const SEARCH_DUMMY_TEXT: &str = "non-empty text";
const SEARCH_TEXT_PAD_FACTOR: f32 = 1.5;
const SEARCH_ICON_PAD_FACTOR: f32 = 0.25;
const EDITOR_ICON: &str = "PROPERTIES";
const SEARCH_PLACEHOLDER: &str = "Search";
const SEARCH_TOOLTIP: &str = "Display Filter: live search filtering string";
const RECORDED_SEARCH_PATH: &str = "SpaceProperties.search_filter";
const PROPERTIES_SPACE: &str = "properties";
const HEADER_REGION: &str = "header";

pub fn search_width_points(theme: &InterfaceTheme, atlas: &mut TextMeasure) -> f32 {
    let dummy_text_points = atlas.measure_width_points(SEARCH_DUMMY_TEXT, theme.text_size_points);
    let pad_points = (theme.widget_unit_points * (SEARCH_TEXT_PAD_FACTOR + SEARCH_ICON_PAD_FACTOR)).ceil();

    dummy_text_points + pad_points
}

pub fn header_rows(query: &str, search_points: f32) -> (Vec<PanelRow>, HashMap<String, ShownValue>) {
    let search = BarField {
        label: Some(SEARCH_PLACEHOLDER.to_owned()),
        tooltip: Some(SEARCH_TOOLTIP.to_owned()),
        look: Some(RowLook::points(search_points)),
        ..BarField::bound(SEARCH_CONTROL_ID)
    };
    let options = BarOperation::Pressed {
        operation: PressedOperation::Popover { panel: OPTIONS_PANEL.to_owned() },
        icon: None,
        tooltip: format!("Options: Sync with Outliner arrives in {OPTIONS_ARRIVAL}"),
        look: None,
        label: None,
        enabled: false,
    };
    let fields = HashMap::from([(RECORDED_SEARCH_PATH.to_owned(), search)]);
    let operations = HashMap::from([(OPTIONS_CONTROL_ID.to_owned(), options)]);
    let read = HashMap::new();
    let states = PanelStateContext::default();
    let data_blocks = HashMap::new();
    let values = BarValues {
        editor_icon: EDITOR_ICON,
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };
    let shown = HashMap::from([(SEARCH_CONTROL_ID.to_owned(), ShownValue::Text(query.to_owned()))]);

    (header_bar_rows(PROPERTIES_SPACE, HEADER_REGION, &values), shown)
}

pub fn header_items(
    query: &str,
    editing: Option<&TextEditing>,
    theme: &InterfaceTheme,
    atlas: &mut TextMeasure,
) -> Vec<HeaderItem> {
    let search_points = search_width_points(theme, atlas);
    let (rows, shown) = header_rows(query, search_points);
    let mut items = bar_items_of(&rows, &shown, theme, atlas);

    for header_item in &mut items {
        if let HeaderItem::Field { editing: field_editing, .. } = header_item {
            *field_editing = editing.cloned();
        }
    }

    items
}

#[cfg(test)]
mod tests {
    use crate::glyph_atlas::GlyphAtlas;
    use crate::layout::default_theme::default_theme;
    use crate::layout::header_strip::{
        EDGE_INSET_POINTS, HeaderShown, ITEM_GAP_POINTS, LaidOutHeader, lay_out_header, region_scale_of,
    };
    use melyth_foundation::interface_theme::space_colours::SpaceKind;
    use melyth_interface_draw::point_rect::PointRect;

    use super::*;
    use melyth_interface_draw::draw_list::DrawItem;

    const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
    const DUMMY_CONTENT_UNITS: f32 = 8.0;
    const SPACER_UNITS: f32 = 0.3;

    fn system_atlas() -> GlyphAtlas {
        let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

        GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
    }

    fn laid(width_points: f32, atlas: &mut GlyphAtlas) -> LaidOutHeader {
        let theme = default_theme();
        let bar = PointRect::new(0.0, 0.0, width_points, HEADER_HEIGHT_POINTS);
        let items = header_items("", None, &theme, atlas);

        lay_out_header(bar, &items, HeaderShown::in_space(SpaceKind::Properties), &theme, atlas)
    }

    fn search_rect(header: &LaidOutHeader) -> PointRect {
        header
            .targets
            .iter()
            .find(|target| target.control_id == SEARCH_CONTROL_ID)
            .map(|target| target.rect)
            .unwrap_or_default()
    }

    #[test]
    fn the_editor_type_leads_and_the_options_menu_sits_at_the_end() {
        let mut atlas = system_atlas();
        let header = laid(300.0, &mut atlas);
        let ids: Vec<&str> = header.targets.iter().map(|target| target.control_id.as_str()).collect();

        assert_eq!(ids, [EDITOR_TYPE_CONTROL_ID, SEARCH_CONTROL_ID, OPTIONS_CONTROL_ID]);
        assert!(header.targets[2].rect.x > header.targets[1].rect.max_x());
        assert!(!header.scrolls());
    }

    #[test]
    fn a_narrow_header_reports_what_it_hides() {
        let mut atlas = system_atlas();
        let header = laid(90.0, &mut atlas);

        assert!(header.scrolls());
        assert!(header.hidden_points() > 0.0);
    }

    #[test]
    fn the_search_field_and_its_blank_float_where_the_reference_s_two_spacers_put_them() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let header = laid(600.0, &mut atlas);
        let field = search_rect(&header);
        let unit = theme.widget_unit_points;
        let blank_points = region_scale_of(600.0, DUMMY_CONTENT_UNITS, unit) * unit;
        let group_centre = 300.0 - SPACER_UNITS * unit / 2.0 - EDGE_INSET_POINTS;
        let field_centre = group_centre + (blank_points + ITEM_GAP_POINTS) / 2.0;

        assert_eq!(blank_points, unit);
        assert!(((field.x + field.max_x()) / 2.0 - field_centre).abs() < 1.0, "{field:?}, centre {field_centre}");
        assert!(!header.scrolls());
    }

    #[test]
    fn a_narrow_header_leaves_the_search_field_beside_the_editor_menu() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let header = laid(150.0, &mut atlas);
        let editor_type = header
            .targets
            .iter()
            .find(|target| target.control_id == EDITOR_TYPE_CONTROL_ID)
            .map(|target| target.rect)
            .unwrap_or_default();

        assert_eq!(region_scale_of(150.0, DUMMY_CONTENT_UNITS, 20.0), 0.0);

        let spacer_and_gaps = SPACER_UNITS * theme.widget_unit_points + 2.0 * ITEM_GAP_POINTS;

        assert!((search_rect(&header).x - editor_type.max_x() - spacer_and_gaps).abs() < 0.01);
    }

    #[test]
    fn the_search_field_is_the_reference_s_dummy_string_plus_one_and_three_quarter_units() {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let dummy_text_points = atlas.measure_width_points(SEARCH_DUMMY_TEXT, theme.text_size_points);
        let header = laid(600.0, &mut atlas);

        assert_eq!(theme.widget_unit_points, 20.0);
        assert_eq!(search_width_points(&theme, &mut atlas), dummy_text_points + 35.0);
        assert_eq!(search_rect(&header).width, dummy_text_points + 35.0);
    }

    #[test]
    fn the_empty_search_field_shows_the_search_placeholder() {
        let mut atlas = system_atlas();
        let header = laid(600.0, &mut atlas);
        let texts: Vec<String> = header
            .draw
            .items
            .iter()
            .filter_map(|drawn| match drawn {
                DrawItem::Text(run) => Some(run.text.clone()),
                _ => None,
            })
            .collect();

        assert!(
            texts.iter().any(|text| text == SEARCH_PLACEHOLDER),
            "the reference's empty field shows Search: {texts:?}"
        );
    }

    #[test]
    fn only_the_options_menu_waits_for_its_issue() {
        let mut atlas = system_atlas();
        let header = laid(300.0, &mut atlas);
        let waiting: Vec<&str> =
            header.targets.iter().filter(|target| !target.enabled).map(|target| target.control_id.as_str()).collect();

        assert_eq!(waiting, [OPTIONS_CONTROL_ID]);
    }

    #[test]
    fn the_header_rows_come_from_the_recorded_properties_header_in_its_order() {
        let (rows, _) = header_rows("", 120.0);
        let Some(PanelRow::Bar { children }) = rows.first() else { panic!("the header is one bar") };

        let text = format!("{children:?}");
        let editor = text.find("EditorTypeMenu").unwrap_or(usize::MAX);
        let search = text.find(SEARCH_CONTROL_ID).unwrap_or(usize::MAX);
        let options = text.find(OPTIONS_PANEL).unwrap_or(usize::MAX);
        let dummy = text.find("BLANK1").unwrap_or(usize::MAX);

        assert!(editor < search && search < options, "{text}");
        assert!(text.contains("region_scale_units: Some(8.0)") && dummy < search, "{text}");
        assert!(children.iter().filter(|row| matches!(row, PanelRow::FlexibleSpace)).count() == 2, "{text}");
    }

    #[test]
    fn the_header_is_one_bar_whose_search_field_reads_the_query() {
        let (rows, shown) = header_rows("cube", 120.0);

        assert!(matches!(rows.as_slice(), [PanelRow::Bar { .. }]));
        assert_eq!(shown.get(SEARCH_CONTROL_ID), Some(&ShownValue::Text("cube".to_owned())));
    }
}
