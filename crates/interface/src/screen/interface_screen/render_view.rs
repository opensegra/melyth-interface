use melyth_rigging_core::action_values_preferences_tools_requests::interface_preferences::RenderDisplay;

use super::InterfaceScreen;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::melyth_screen_operator::operator_area_of_screen;
use crate::screen::render_view_facts::RenderViewFacts;
use crate::screen::screen_area::ScreenArea;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::screen::window_requests::WindowLayoutRequest;

const RENDER_EDITOR: ScreenEditor = ScreenEditor::Image { uv: false };

#[derive(Clone, Debug, PartialEq)]
pub struct RenderViewArea {
    workspace: String,
    area: i64,
    before: ScreenEditor,
    maximized: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenderViewOpened {
    Nowhere,
    Area(i64),
    Window,
}

fn covers_points(area: &ScreenArea) -> f32 {
    area.frame.width * area.frame.height
}

impl InterfaceScreen {
    pub fn open_render_view(&mut self, facts: &RenderViewFacts) -> RenderViewOpened {
        match facts.display {
            RenderDisplay::None => RenderViewOpened::Nowhere,
            RenderDisplay::Window => self.ask_render_window(facts),
            RenderDisplay::Screen => self.maximize_render_view().unwrap_or_else(|| self.show_render_in_area()),
            RenderDisplay::Area => self.show_render_in_area(),
        }
    }

    pub fn area_showing_render(&self) -> Option<i64> {
        let opened = self.standing_render_view().map(|view| view.area);

        opened.or_else(|| {
            self.image_areas().find(|(_, region)| region.snapshot().shows_render_result()).map(|(area_id, _)| area_id)
        })
    }

    pub fn close_render_view(&mut self) -> bool {
        let standing = self.standing_render_view().is_some();
        let Some(view) = self.render_view.take().filter(|_| standing) else { return false };
        let restored = self.show_editor_in_area(view.area, &view.before);
        let shrunk = view.maximized
            && self
                .shown_screen_mut()
                .is_some_and(|screen| screen.is_maximized() && screen.toggle_maximized(view.area));

        self.adopt_area_edit(shrunk);

        restored || shrunk
    }

    fn standing_render_view(&self) -> Option<&RenderViewArea> {
        self.render_view.as_ref().filter(|view| {
            self.shown_workspace() == Some(view.workspace.as_str())
                && self.shown_area(view.area).is_some_and(|area| area.editor == RENDER_EDITOR)
        })
    }

    fn image_areas(&self) -> impl Iterator<Item = (i64, &ImageEditorRegion)> {
        self.shown_areas()
            .iter()
            .filter(|area| area.region().family() == AreaFamily::Image)
            .filter_map(|area| Some((area.id, area.typed_region::<ImageEditorRegion>()?)))
    }

    fn ask_render_window(&mut self, facts: &RenderViewFacts) -> RenderViewOpened {
        let Some(workspace) = self.shown.as_deref() else { return RenderViewOpened::Nowhere };
        let size_points = facts.window_points(self.pixels_per_point);

        self.window_requests.push(WindowLayoutRequest::showing_render(workspace, facts.image, size_points));

        RenderViewOpened::Window
    }

    fn maximize_render_view(&mut self) -> Option<RenderViewOpened> {
        let area_id = operator_area_of_screen(self)?;

        if self.shown_screen()?.is_maximized() {
            return None;
        }

        let maximized = self.shown_screen_mut()?.toggle_maximized(area_id);

        self.adopt_area_edit(maximized);

        Some(self.turn_into_render_view(area_id, maximized))
    }

    fn show_render_in_area(&mut self) -> RenderViewOpened {
        let without_image =
            || self.image_areas().find(|(_, region)| region.snapshot().shown_entry().is_none()).map(|(area, _)| area);

        if let Some(area_id) = self.area_showing_render().or_else(without_image) {
            return RenderViewOpened::Area(area_id);
        }

        let biggest = |shows_images: bool| {
            self.shown_areas()
                .iter()
                .filter(|area| !area.region().family().belongs_to_window())
                .filter(|area| shows_images || area.editor != RENDER_EDITOR)
                .max_by(|one, other| covers_points(one).total_cmp(&covers_points(other)))
                .map(|area| area.id)
        };

        match biggest(false).or_else(|| biggest(true)) {
            Some(area_id) => self.turn_into_render_view(area_id, false),
            None => RenderViewOpened::Nowhere,
        }
    }

    fn turn_into_render_view(&mut self, area_id: i64, maximized: bool) -> RenderViewOpened {
        let Some(before) = self.shown_area(area_id).map(|area| area.editor.clone()) else {
            return RenderViewOpened::Nowhere;
        };
        let Some(workspace) = self.shown.clone() else { return RenderViewOpened::Nowhere };

        self.show_editor_in_area(area_id, &RENDER_EDITOR);
        self.render_view = Some(RenderViewArea { workspace, area: area_id, before, maximized });

        RenderViewOpened::Area(area_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::screen::screen_area_tree::{ScreenAreaTree, SplitDirection};

    fn shown_screen() -> InterfaceScreen {
        let mut screen = InterfaceScreen::new(1280.0, 773.0, 2.0);
        let tree = ScreenAreaTree::Split {
            id: 3,
            direction: SplitDirection::Stacked,
            fraction: 0.8,
            first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
            second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
        };

        assert!(screen.show("layout", Some(tree)));

        screen
    }

    fn facts(display: RenderDisplay) -> RenderViewFacts {
        RenderViewFacts { display, image: 9, size_pixels: [1920, 1080], rendering: false }
    }

    fn editors(screen: &InterfaceScreen) -> Vec<ScreenEditor> {
        screen.shown_areas().iter().map(|area| area.editor.clone()).collect()
    }

    #[test]
    fn a_render_in_an_area_takes_the_biggest_one_and_gives_it_back() {
        let mut screen = shown_screen();

        assert_eq!(screen.open_render_view(&facts(RenderDisplay::Area)), RenderViewOpened::Area(1));
        assert_eq!(editors(&screen), vec![RENDER_EDITOR, ScreenEditor::Timeline]);
        assert_eq!(screen.area_showing_render(), Some(1));
        assert_eq!(screen.open_render_view(&facts(RenderDisplay::Area)), RenderViewOpened::Area(1));
        assert!(screen.close_render_view());
        assert_eq!(editors(&screen), vec![ScreenEditor::Viewport, ScreenEditor::Timeline]);
        assert!(!screen.close_render_view(), "there is nothing left to close");
    }

    #[test]
    fn a_maximized_render_restores_the_whole_layout() {
        let mut screen = shown_screen();

        assert_eq!(screen.open_render_view(&facts(RenderDisplay::Screen)), RenderViewOpened::Area(1));
        assert_eq!(editors(&screen), vec![RENDER_EDITOR]);
        assert!(screen.close_render_view());
        assert_eq!(editors(&screen), vec![ScreenEditor::Viewport, ScreenEditor::Timeline]);
    }

    #[test]
    fn a_render_in_a_window_leaves_the_layout_and_names_its_image() {
        let mut screen = shown_screen();

        assert_eq!(screen.open_render_view(&facts(RenderDisplay::Window)), RenderViewOpened::Window);
        assert_eq!(editors(&screen), vec![ScreenEditor::Viewport, ScreenEditor::Timeline]);

        let asked = screen.take_window_requests();

        assert_eq!(asked[0].render_image, Some(9));
        assert_eq!((asked[0].frame.width, asked[0].frame.height), (990.0, 600.0));
    }

    #[test]
    fn keeping_the_interface_opens_nothing_and_a_changed_area_is_not_taken_back() {
        let mut screen = shown_screen();

        assert_eq!(screen.open_render_view(&facts(RenderDisplay::None)), RenderViewOpened::Nowhere);

        screen.open_render_view(&facts(RenderDisplay::Area));
        screen.show_editor_in_area(1, &ScreenEditor::Text);

        assert!(!screen.close_render_view());
        assert_eq!(editors(&screen), vec![ScreenEditor::Text, ScreenEditor::Timeline]);
    }
}
