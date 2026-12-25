use melyth_interface_draw::draw_list::{DrawItem, DrawList, TextRun};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;

use crate::interface_component::{ComponentLayout, ComponentPlace, ComponentState, InterfaceComponent, PaintContext};

pub const TITLE_CONTROL: &str = "splash.title";
pub const VERSION_CONTROL: &str = "splash.version";
pub const LINE_CONTROL: &str = "splash.line";

const EDGE_POINTS: f32 = 24.0;
const TITLE_HEIGHT_POINTS: f32 = 40.0;
const VERSION_HEIGHT_POINTS: f32 = 20.0;
const LINE_HEIGHT_POINTS: f32 = 22.0;
const BASELINE_SHARE: f32 = 0.72;

#[derive(Clone, Debug, PartialEq)]
pub struct SplashProperties {
    pub title: String,
    pub version: String,
    pub lines: Vec<String>,
    pub title_size_points: f32,
}

pub struct SplashScreen;

fn splash(lines: usize) -> SplashProperties {
    let every = ["New Project", "Open", "Recent Files"];

    SplashProperties {
        title: "Melyth".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        lines: every.iter().take(lines).map(|line| (*line).to_owned()).collect(),
        title_size_points: 28.0,
    }
}

impl InterfaceComponent for SplashScreen {
    type Properties = SplashProperties;

    const COMPONENT: &'static str = "splash screen";

    fn laid_out(properties: &Self::Properties, inside: PointRect, _context: &mut PaintContext) -> ComponentLayout {
        let width = (inside.width - EDGE_POINTS * 2.0).max(0.0);
        let mut top = inside.y + EDGE_POINTS;
        let mut places = Vec::with_capacity(properties.lines.len() + 2);

        places.push(ComponentPlace {
            control_id: TITLE_CONTROL.to_owned(),
            frame: PointRect::new(inside.x + EDGE_POINTS, top, width, TITLE_HEIGHT_POINTS),
        });
        top += TITLE_HEIGHT_POINTS;
        places.push(ComponentPlace {
            control_id: VERSION_CONTROL.to_owned(),
            frame: PointRect::new(inside.x + EDGE_POINTS, top, width, VERSION_HEIGHT_POINTS),
        });
        top += VERSION_HEIGHT_POINTS + EDGE_POINTS;

        for (at, _) in properties.lines.iter().enumerate() {
            places.push(ComponentPlace {
                control_id: format!("{LINE_CONTROL}.{at}"),
                frame: PointRect::new(inside.x + EDGE_POINTS, top, width, LINE_HEIGHT_POINTS),
            });
            top += LINE_HEIGHT_POINTS;
        }

        ComponentLayout { frame: inside, places: places.into() }
    }

    fn painted(
        properties: &Self::Properties,
        layout: &ComponentLayout,
        context: &mut PaintContext,
        into: &mut DrawList,
    ) {
        let theme = context.theme;

        into.background = Some(theme.region_background);

        let written = |frame: PointRect, text: &str, size_points: f32, colour: Rgba| {
            DrawItem::Text(TextRun {
                baseline_origin: RegionPoint { x: frame.x, y: frame.y + frame.height * BASELINE_SHARE },
                text: text.to_owned(),
                size_points,
                colour,
                clip: Some(frame),
            })
        };

        if let Some(frame) = layout.place(TITLE_CONTROL) {
            into.items.push(written(frame, &properties.title, properties.title_size_points, theme.text));
        }
        if let Some(frame) = layout.place(VERSION_CONTROL) {
            into.items.push(written(frame, &properties.version, theme.text_size_points, theme.text_dimmed));
        }

        for (at, line) in properties.lines.iter().enumerate() {
            if let Some(frame) = layout.place(&format!("{LINE_CONTROL}.{at}")) {
                into.items.push(written(frame, line, theme.text_size_points, theme.text));
            }
        }
    }

    fn states() -> Vec<ComponentState<Self::Properties>> {
        vec![
            ComponentState {
                state: "dark",
                shade: ThemeShade::Dark,
                width_points: 420.0,
                height_points: 300.0,
                properties: splash(3),
            },
            ComponentState {
                state: "light",
                shade: ThemeShade::Light,
                width_points: 420.0,
                height_points: 300.0,
                properties: splash(3),
            },
            ComponentState {
                state: "narrow",
                shade: ThemeShade::Dark,
                width_points: 220.0,
                height_points: 300.0,
                properties: splash(3),
            },
            ComponentState {
                state: "no recent files",
                shade: ThemeShade::Dark,
                width_points: 420.0,
                height_points: 300.0,
                properties: splash(2),
            },
        ]
    }
}

#[cfg(test)]
mod tests {
    use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
    use melyth_foundation::interface_theme::reference_themes::reference_theme;
    use melyth_interface::glyph_atlas::GlyphAtlas;
    use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

    use super::*;

    fn properties() -> SplashProperties {
        splash(3)
    }

    fn context_for<'paint>(theme: &'paint InterfaceTheme, atlas: &'paint mut GlyphAtlas) -> PaintContext<'paint> {
        PaintContext { theme, atlas, pixels_per_point: 2.0 }
    }

    #[test]
    fn every_line_gets_a_place_of_its_own() {
        let theme = reference_theme(ThemeShade::Dark);
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let laid = SplashScreen::laid_out(
            &properties(),
            PointRect::new(0.0, 0.0, 420.0, 300.0),
            &mut context_for(&theme, &mut atlas),
        );

        assert_eq!(laid.places.len(), 5);
        assert_eq!(laid.place(TITLE_CONTROL), Some(PointRect::new(24.0, 24.0, 372.0, 40.0)));
        assert_eq!(laid.place("splash.line.0"), Some(PointRect::new(24.0, 108.0, 372.0, 22.0)));
        assert_eq!(laid.place("splash.line.2"), Some(PointRect::new(24.0, 152.0, 372.0, 22.0)));
    }

    #[test]
    fn painting_writes_one_run_for_every_place() {
        let theme = reference_theme(ThemeShade::Dark);
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let shown = properties();
        let laid = SplashScreen::laid_out(
            &shown,
            PointRect::new(0.0, 0.0, 420.0, 300.0),
            &mut context_for(&theme, &mut atlas),
        );
        let mut list = DrawList::default();

        SplashScreen::painted(&shown, &laid, &mut context_for(&theme, &mut atlas), &mut list);

        assert_eq!(list.background, Some(theme.region_background));
        assert_eq!(list.items.len(), 5);
    }

    #[test]
    fn a_narrow_frame_never_lays_out_a_negative_width() {
        let theme = reference_theme(ThemeShade::Dark);
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let laid = SplashScreen::laid_out(
            &properties(),
            PointRect::new(0.0, 0.0, 10.0, 300.0),
            &mut context_for(&theme, &mut atlas),
        );

        assert_eq!(laid.place(TITLE_CONTROL).map(|frame| frame.width), Some(0.0));
    }
}
