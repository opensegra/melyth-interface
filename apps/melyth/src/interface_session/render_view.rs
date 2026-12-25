use super::*;
use melyth_interface::screen::interface_screen::render_view::RenderViewOpened;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::render_view_facts::RenderViewFacts;

pub(super) fn shows_its_render(operation: &PressedOperation) -> bool {
    matches!(operation.operator(), Some(OperatorId::RENDER_RENDER | OperatorId::RENDER_OPENGL))
}

impl InterfaceSession {
    pub(super) fn ran_render_view(&mut self, operation: &PressedOperation) -> Option<bool> {
        match operation.operator()? {
            OperatorId::RENDER_VIEW_SHOW => Some(self.toggled_render_view()),
            OperatorId::RENDER_VIEW_CANCEL => Some(self.cancelled_render_view()),
            _ => None,
        }
    }

    fn render_view_facts(&mut self) -> Option<RenderViewFacts> {
        self.melyth.engine.ensure_render_result_image().ok()?;

        RenderViewFacts::of_engine(&*self.melyth.engine.published_snapshot())
    }

    pub(super) fn opened_render_view(&mut self) -> bool {
        let Some(facts) = self.render_view_facts() else { return false };

        if self.child_windows.raise_render_window() {
            return true;
        }

        match self.entry.screen.open_render_view(&facts) {
            RenderViewOpened::Nowhere => return false,
            RenderViewOpened::Window => return true,
            RenderViewOpened::Area(area_id) => {
                let Some(workspace) = self.shown_workspace() else { return false };

                self.entry.hosts.shown_images.insert((workspace, area_id), facts.image);
                self.entry.screen.forget_area_values(area_id);
                self.entry.screen.ask_area(area_id);
            }
        }

        self.refreshed_areas();
        self.repaint_every_region();

        true
    }

    fn toggled_render_view(&mut self) -> bool {
        if self.child_windows.raise_render_window() {
            return true;
        }
        if self.entry.screen.area_showing_render().is_none() {
            return self.opened_render_view();
        }

        let rendering = self.render_view_facts().is_some_and(|facts| facts.rendering);

        if !rendering {
            self.closed_render_view();
        }

        true
    }

    fn cancelled_render_view(&mut self) -> bool {
        let hovers_render = operator_area_of_screen(&self.entry.screen) == self.entry.screen.area_showing_render();

        hovers_render && self.closed_render_view()
    }

    fn closed_render_view(&mut self) -> bool {
        if !self.entry.screen.close_render_view() {
            return false;
        }

        self.refreshed_areas();
        self.repaint_every_region();

        true
    }
}
