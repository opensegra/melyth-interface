use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

use crate::interface_component::{ComponentLayout, ComponentPlace, ComponentState, InterfaceComponent, PaintContext};

pub const WINDOW_CONTROL: &str = "window.screen";

#[derive(Clone, Debug, PartialEq)]
pub struct WindowProperties {
    pub workspace: String,
    pub tree: ScreenAreaTree,
}

pub struct WindowScreen;

impl InterfaceComponent for WindowScreen {
    type Properties = WindowProperties;

    const COMPONENT: &'static str = "window";

    fn laid_out(_properties: &Self::Properties, inside: PointRect, _context: &mut PaintContext) -> ComponentLayout {
        ComponentLayout {
            frame: inside,
            places: vec![ComponentPlace { control_id: WINDOW_CONTROL.to_owned(), frame: inside }].into(),
        }
    }

    fn painted(
        properties: &Self::Properties,
        layout: &ComponentLayout,
        context: &mut PaintContext,
        into: &mut DrawList,
    ) {
        let Some(frame) = layout.place(WINDOW_CONTROL) else {
            return;
        };

        let mut screen = InterfaceScreen::new(frame.width, frame.height, context.pixels_per_point);

        screen.show(&properties.workspace, Some(properties.tree.clone()));

        if let Some(composed) = screen.composed(context.atlas) {
            into.background = composed.background.or(Some(context.theme.region_background));
            into.items.extend(composed.items.iter().cloned());
        }
    }

    fn states() -> Vec<ComponentState<Self::Properties>> {
        vec![
            ComponentState {
                state: "layout workspace",
                shade: ThemeShade::Dark,
                width_points: 900.0,
                height_points: 600.0,
                properties: WindowProperties { workspace: "layout".to_owned(), tree: layout_workspace() },
            },
            ComponentState {
                state: "one viewport",
                shade: ThemeShade::Dark,
                width_points: 600.0,
                height_points: 420.0,
                properties: WindowProperties {
                    workspace: "modelling".to_owned(),
                    tree: area(1, ScreenEditor::Viewport),
                },
            },
        ]
    }
}

fn area(id: i64, editor: ScreenEditor) -> ScreenAreaTree {
    ScreenAreaTree::Area { id, editor }
}

fn split(
    id: i64,
    direction: SplitDirection,
    fraction: f32,
    first: ScreenAreaTree,
    second: ScreenAreaTree,
) -> ScreenAreaTree {
    ScreenAreaTree::Split { id, direction, fraction, first: Box::new(first), second: Box::new(second) }
}

fn layout_workspace() -> ScreenAreaTree {
    split(
        7,
        SplitDirection::SideBySide,
        0.8,
        split(5, SplitDirection::Stacked, 0.85, area(1, ScreenEditor::Viewport), area(2, ScreenEditor::Timeline)),
        split(
            6,
            SplitDirection::Stacked,
            0.35,
            area(3, ScreenEditor::Outliner { display: "view_layer".to_owned() }),
            area(4, ScreenEditor::Properties { tab: "render".to_owned() }),
        ),
    )
}

#[cfg(test)]
mod tests {
    use melyth_foundation::interface_theme::reference_themes::reference_theme;
    use melyth_interface::glyph_atlas::GlyphAtlas;
    use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

    use super::*;

    #[test]
    fn a_window_paints_every_area_of_its_workspace() {
        let frame = PointRect::new(0.0, 0.0, 900.0, 600.0);
        let theme = reference_theme(ThemeShade::Dark);
        let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, 2.0).expect("the interface font reads");
        let mut context = PaintContext { theme: &theme, atlas: &mut atlas, pixels_per_point: 2.0 };
        let shown = WindowProperties { workspace: "layout".to_owned(), tree: layout_workspace() };
        let laid = WindowScreen::laid_out(&shown, frame, &mut context);
        let mut list = DrawList::default();

        WindowScreen::painted(&shown, &laid, &mut context, &mut list);

        assert!(!list.items.is_empty());
    }

    #[test]
    fn the_layout_workspace_tiles_into_four_areas() {
        let frames = layout_workspace().area_frames(PointRect::new(0.0, 0.0, 900.0, 600.0), 2.0);

        assert_eq!(frames.len(), 4);
    }
}
