use std::collections::BTreeMap;

use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};
use melyth_interface::screen::window_requests::WindowLayoutRequest;
use objc2::MainThreadMarker;
use objc2_app_kit::NSEvent;

use crate::host_error::HostError;
use crate::host_panel_window::HostPanelWindow;
use crate::host_region_events::region_events_at;
use crate::interface_session::InterfaceSession;
use crate::interface_session::child_window_store::ChildWindowChange;

const MAIN_WINDOW_TITLE: &str = "Melyth";

#[derive(Default)]
pub struct HostChildWindows {
    open: BTreeMap<i64, HostPanelWindow>,
}

pub fn window_title_of(request: &WindowLayoutRequest) -> String {
    let editor_title =
        request.titled_editor().and_then(|editor| editor.family().editor_family()).map(|family| family.title());

    request.title.or(editor_title).unwrap_or(MAIN_WINDOW_TITLE).to_owned()
}

impl HostChildWindows {
    pub fn took(&mut self, session: &mut InterfaceSession, event: &NSEvent, main: MainThreadMarker) -> bool {
        let Some((number, window)) = self.open.iter().find(|(_, window)| window.holds(event, main)) else {
            return false;
        };
        let Some(point) = window.point_of(event, main) else { return true };

        for region in region_events_at(event, Some(point)) {
            session.child_window_responds(*number, &region);
        }

        true
    }

    fn opened_asked(&mut self, session: &mut InterfaceSession, pixels_per_point: f32) -> Result<bool, HostError> {
        let asked = session.take_window_requests();
        let opened = !asked.is_empty();

        for request in asked {
            let window = HostPanelWindow::opened(
                &window_title_of(&request),
                space_colours(SpaceKind::TopBar).header,
                request.frame.width,
                request.frame.height,
                pixels_per_point,
            )?;
            let surface = window.surface()?;
            let number = session.open_child_window(surface, window.size_points(), pixels_per_point, &request);

            self.open.insert(number, window);
        }

        Ok(opened)
    }

    pub fn ran(&mut self, session: &mut InterfaceSession, pixels_per_point: f32) -> Result<bool, HostError> {
        let mut acted = self.opened_asked(session, pixels_per_point)?;

        for change in session.take_window_changes() {
            acted = true;

            match change {
                ChildWindowChange::Raise(number) => {
                    if let Some(window) = self.open.get(&number) {
                        window.raised();
                    }
                }
                ChildWindowChange::Close(number) => {
                    if let Some(window) = self.open.remove(&number) {
                        window.closed();
                    }

                    session.close_child_window(number);
                }
            }
        }

        let closed: Vec<i64> =
            self.open.iter().filter(|(_, window)| window.closed_by_hand()).map(|(number, _)| *number).collect();

        for number in closed {
            self.open.remove(&number);
            session.close_child_window(number);
            acted = true;
        }

        for (number, window) in &mut self.open {
            if let Some(size_points) = window.resized() {
                session.child_window_resized(*number, size_points, pixels_per_point);
                acted = true;
            }
        }

        session.refreshed_child_windows();

        for number in self.open.keys() {
            acted |= session.child_window_painted(*number)?;
        }

        Ok(acted)
    }
}
