use std::collections::HashMap;

use melyth_interface_draw::draw_list::DrawList;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_interface::hit_path::hit_list::WidgetStates;
use melyth_interface::layout::panel_reordering::PanelReordering;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::tree::kept_region::RegionInputs;
use melyth_interface_draw::point_rect::PointRect;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

use crate::engine_properties::prepared_properties;
use crate::engine_start::connected_melyth_engine;
use melyth_interface::app_windows::app_window_snapshot::AppWindowSnapshot;
use melyth_interface::app_windows::form_table::form_of_table;
use crate::interface_component::{ComponentLayout, ComponentPlace, ComponentState, InterfaceComponent, PaintContext};
use crate::region_properties::RegionProperties;

pub const REGION_CONTROL: &str = "region.body";

const REGION_CONTROLS_FORM: &str = include_str!("region_screen_controls.tsv");
const PREPARED_WIDTH_POINTS: f32 = 300.0;
const PREPARED_HEIGHT_POINTS: f32 = 420.0;
const PREPARED_PIXELS_PER_POINT: f32 = 2.0;

pub struct RegionScreen;

impl InterfaceComponent for RegionScreen {
    type Properties = RegionProperties;

    const COMPONENT: &'static str = "region";

    fn laid_out(_properties: &Self::Properties, inside: PointRect, _context: &mut PaintContext) -> ComponentLayout {
        ComponentLayout {
            frame: inside,
            places: vec![ComponentPlace { control_id: REGION_CONTROL.to_owned(), frame: inside }].into(),
        }
    }

    fn painted(
        properties: &Self::Properties,
        layout: &ComponentLayout,
        context: &mut PaintContext,
        into: &mut DrawList,
    ) {
        let Some(frame) = layout.place(REGION_CONTROL) else {
            return;
        };

        let view = RegionView {
            width_points: frame.width,
            height_points: frame.height,
            scroll_y_points: properties.scroll_y_points,
        };
        let mut kept = properties.kept.borrow_mut();

        let laid = kept.laid_out(
            RegionInputs {
                layout: &properties.layout,
                values: &properties.values,
                states: &properties.states,
                theme: context.theme,
                view: &view,
                reordering: PanelReordering::default(),
            },
            context.atlas,
        );

        into.background = laid.draw.background.or(Some(context.theme.region_background));
        into.items.extend_from_slice(&laid.draw.items);
    }

    fn states() -> Vec<ComponentState<Self::Properties>> {
        vec![
            ComponentState {
                state: "every control",
                shade: ThemeShade::Dark,
                width_points: 300.0,
                height_points: 420.0,
                properties: every_control(),
            },
            ComponentState {
                state: "every control, light",
                shade: ThemeShade::Light,
                width_points: 300.0,
                height_points: 420.0,
                properties: every_control(),
            },
            ComponentState {
                state: "object tab, from the engine",
                shade: ThemeShade::Dark,
                width_points: 300.0,
                height_points: 420.0,
                properties: from_the_engine("object"),
            },
            ComponentState {
                state: "render tab, from the engine",
                shade: ThemeShade::Dark,
                width_points: 300.0,
                height_points: 420.0,
                properties: from_the_engine("render"),
            },
            ComponentState {
                state: "narrow",
                shade: ThemeShade::Dark,
                width_points: 180.0,
                height_points: 420.0,
                properties: every_control(),
            },
        ]
    }
}

fn from_the_engine(tab: &str) -> RegionProperties {
    let Ok(mut melyth) = connected_melyth_engine() else {
        return RegionProperties::default();
    };
    let Ok(mut atlas) = GlyphAtlas::new(INTERFACE_FONT_BYTES, PREPARED_PIXELS_PER_POINT) else {
        return RegionProperties::default();
    };

    prepared_properties(&mut melyth, tab, PREPARED_WIDTH_POINTS, PREPARED_HEIGHT_POINTS, &mut atlas).unwrap_or_default()
}

fn every_control() -> RegionProperties {
    let mut values = HashMap::new();

    values.insert("shown.toggle".to_owned(), ShownValue::Flag(true));
    values.insert("shown.number".to_owned(), ShownValue::Whole(128));
    values.insert("shown.slider".to_owned(), ShownValue::Real(0.35));
    values.insert("shown.choice".to_owned(), ShownValue::Choice("smooth".to_owned()));
    values.insert("shown.expanded".to_owned(), ShownValue::Choice("smooth".to_owned()));
    values.insert("shown.colour".to_owned(), ShownValue::Reals(vec![0.8, 0.45, 0.2, 1.0]));
    values.insert("shown.vector".to_owned(), ShownValue::Reals(vec![0.0, 1.25, -3.5]));
    values.insert("shown.text".to_owned(), ShownValue::Text("Cube".to_owned()));

    RegionProperties {
        layout: form_of_table(REGION_CONTROLS_FORM, &AppWindowSnapshot::default()),
        values,
        states: WidgetStates::default(),
        scroll_y_points: 0.0,
        kept: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use melyth_foundation::interface_theme::reference_themes::reference_theme;

    use super::*;

    #[test]
    fn the_engine_fills_the_object_tab_with_panels_and_values() {
        let shown = from_the_engine("object");

        assert!(!shown.layout.panels.is_empty());
        assert!(!shown.values.is_empty());
    }

    #[test]
    fn every_control_kind_is_shown_once() {
        let shown = every_control();
        let body = &shown.layout.panels[0].body;

        assert_eq!(body.len(), 11);
        assert_eq!(shown.values.len(), 8);
    }

    #[test]
    fn every_control_row_comes_from_the_controls_table_in_its_order() {
        let shown = every_control();
        let paths: Vec<&str> = shown.layout.panels[0].body.iter().filter_map(|row| row.property_path()).collect();
        let tabled: Vec<&str> = REGION_CONTROLS_FORM
            .lines()
            .filter_map(|line| line.split('\t').nth(5))
            .filter(|path| path.starts_with("shown."))
            .collect();

        assert_eq!(paths, tabled);
        assert_eq!(shown.layout.panels[0].title, "Surface");
    }

    #[test]
    fn the_region_fills_the_frame_it_is_given() {
        let frame = PointRect::new(0.0, 0.0, 300.0, 420.0);
        let theme = reference_theme(ThemeShade::Dark);
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let mut context = PaintContext { theme: &theme, atlas: &mut atlas, pixels_per_point: 2.0 };
        let laid = RegionScreen::laid_out(&every_control(), frame, &mut context);

        assert_eq!(laid.place(REGION_CONTROL), Some(frame));
    }

    #[test]
    fn painting_a_region_writes_the_panel_and_its_rows() {
        let frame = PointRect::new(0.0, 0.0, 300.0, 420.0);
        let theme = reference_theme(ThemeShade::Dark);
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let mut context = PaintContext { theme: &theme, atlas: &mut atlas, pixels_per_point: 2.0 };
        let shown = every_control();
        let laid = RegionScreen::laid_out(&shown, frame, &mut context);
        let mut list = DrawList::default();

        RegionScreen::painted(&shown, &laid, &mut context, &mut list);

        assert_eq!(list.background, Some(theme.region_background));
        assert!(list.items.len() > shown.values.len());
    }
}
