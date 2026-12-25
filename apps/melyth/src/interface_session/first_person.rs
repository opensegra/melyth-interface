use super::*;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface_orchestrator::ffi_view::first_person::decoded_input;

impl InterfaceSession {
    pub(super) fn first_person_view(&self) -> Option<(u32, bool)> {
        self.melyth.views.iter().find_map(|(&id, view)| {
            let flies = view.first_person_status(&self.melyth.walk_memory)?.flies();

            Some((id, flies))
        })
    }

    pub(super) fn responded_first_person(&mut self, event: &RegionEvent) -> bool {
        let Some((view_id, flies)) = self.first_person_view() else {
            self.first_person_last_pixel = None;

            return false;
        };

        match event {
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                self.first_person_last_pixel = None;
                self.melyth.with_session(view_id, |view, session| {
                    view.end_first_person(session, true);
                    view.tagged_redraw = true;
                });
                self.refreshed_areas();
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                self.first_person_last_pixel = None;
                self.melyth.with_session(view_id, |view, session| {
                    view.end_first_person(session, false);
                    view.tagged_redraw = true;
                });
                self.refreshed_areas();
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Middle, .. } => {
                let code = if flies { 38 } else { 13 };

                if let Some(input) = decoded_input(code, true) {
                    self.melyth.with_session_remembering(view_id, |view, session, memory| {
                        view.steer_first_person(session, input, memory);
                    });
                }
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Middle, .. } => {
                if flies && let Some(input) = decoded_input(38, false) {
                    self.melyth.with_session_remembering(view_id, |view, session, memory| {
                        view.steer_first_person(session, input, memory);
                    });
                }
            }
            RegionEvent::PointerMoved { point, .. } => {
                if let Some(pixel) = self.gizmo_pixel_of(view_id, *point) {
                    let previous = self.first_person_last_pixel.unwrap_or(pixel);
                    let delta = Vec2::new(pixel.x - previous.x, previous.y - pixel.y);

                    self.first_person_last_pixel = Some(pixel);
                    self.melyth.with_session(view_id, |view, _| {
                        view.point_first_person(pixel, delta);
                        view.tagged_redraw = true;
                    });
                }
            }
            RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. } => {
                if *delta_y_points != 0.0 {
                    let code = match (flies, *delta_y_points > 0.0) {
                        (false, true) => 15,
                        (false, false) => 16,
                        (true, true) => 36,
                        (true, false) => 37,
                    };

                    if let Some(input) = decoded_input(code, true) {
                        self.melyth.with_session_remembering(view_id, |view, session, memory| {
                            view.steer_first_person(session, input, memory);
                        });
                    }
                }
            }
            RegionEvent::KeyPressed { key, .. } => {
                let lower = key.to_ascii_lowercase();

                match lower.as_str() {
                    "escape" => {
                        self.first_person_last_pixel = None;
                        self.melyth.with_session(view_id, |view, session| {
                            view.end_first_person(session, false);
                            view.tagged_redraw = true;
                        });
                        self.refreshed_areas();
                    }
                    "return" | "kp_enter" => {
                        self.first_person_last_pixel = None;
                        self.melyth.with_session(view_id, |view, session| {
                            view.end_first_person(session, true);
                            view.tagged_redraw = true;
                        });
                        self.refreshed_areas();
                    }
                    "space" if flies => {
                        self.first_person_last_pixel = None;
                        self.melyth.with_session(view_id, |view, session| {
                            view.end_first_person(session, true);
                            view.tagged_redraw = true;
                        });
                        self.refreshed_areas();
                    }
                    _ => {
                        if let Some(code) = first_person_key_code(&lower, flies)
                            && let Some(input) = decoded_input(code, true)
                        {
                            self.melyth.with_session_remembering(view_id, |view, session, memory| {
                                view.steer_first_person(session, input, memory);
                                view.tagged_redraw = true;
                            });
                        }
                    }
                }
            }
            _ => return false,
        }

        true
    }
}

fn first_person_key_code(key: &str, flies: bool) -> Option<u32> {
    if flies {
        return Some(match key {
            "w" | "up" => 30,
            "s" | "down" => 31,
            "a" | "left" => 32,
            "d" | "right" => 33,
            "e" | "r" => 34,
            "q" | "f" => 35,
            "+" | "kp_plus" => 36,
            "-" | "kp_minus" => 37,
            "x" => 39,
            "z" => 40,
            _ => return None,
        });
    }

    Some(match key {
        "w" | "up" => 0,
        "s" | "down" => 1,
        "a" | "left" => 2,
        "d" | "right" => 3,
        "e" => 4,
        "q" => 5,
        "r" => 6,
        "f" => 7,
        "v" => 12,
        "space" => 13,
        "tab" | "g" => 14,
        "+" | "kp_plus" => 15,
        "-" | "kp_minus" => 16,
        "." => 17,
        "," => 18,
        "z" => 19,
        _ => return None,
    })
}
