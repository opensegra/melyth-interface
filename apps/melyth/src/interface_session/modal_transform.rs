use super::*;
use melyth_interface::hit_path::region_event::LogicalPointerButton;

impl InterfaceSession {
    pub(super) fn modal_transform_view(&mut self) -> Option<u32> {
        if self.gizmo_drag.is_some() {
            return None;
        }

        let MelythEngine { engine, views, .. } = &mut self.melyth;
        let session = &*engine.session();

        views.iter().find_map(|(&id, view)| view.has_modal_transform(session).then_some(id))
    }

    pub(super) fn responded_modal_transform(&mut self, event: &RegionEvent) -> bool {
        let Some(view_id) = self.modal_transform_view() else {
            return false;
        };

        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                let pixel = self.gizmo_pixel_of(view_id, *point);
                let (snap, precise) = (modifiers.control, modifiers.shift);

                self.melyth.with_session(view_id, |view, session| {
                    view.update_transform(session, pixel, snap, precise);
                });
                self.tag_views_changed_by(Some(view_id));
                self.refreshed_areas();
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                self.tag_views_changed_by(Some(view_id));
                self.refreshed_areas();
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                self.melyth.with_session(view_id, |view, session| view.end_transform(session, false));
                self.tag_views_changed_by(Some(view_id));
                self.refreshed_areas();
            }
            RegionEvent::Scrolled { delta_y_points, .. } => {
                let steps = if *delta_y_points > 0.0 { 1 } else { -1 };

                if *delta_y_points != 0.0 {
                    self.melyth.with_session(view_id, |view, session| {
                        view.resize_transform_proportional(session, steps, false);
                        view.update_transform(session, None, false, false);
                    });
                    self.tag_views_changed_by(Some(view_id));
                }
            }
            RegionEvent::ModifiedScroll { delta_y_points, modifiers, .. } => {
                let steps = if *delta_y_points > 0.0 { 1 } else { -1 };

                if *delta_y_points != 0.0 {
                    self.melyth.with_session(view_id, |view, session| {
                        view.resize_transform_proportional(session, steps, modifiers.shift);
                        view.update_transform(session, None, modifiers.control, modifiers.shift);
                    });
                    self.tag_views_changed_by(Some(view_id));
                }
            }
            RegionEvent::KeyPressed { key, modifiers } => {
                let lower = key.to_ascii_lowercase();
                let (snap, precise) = (modifiers.control, modifiers.shift);

                match lower.as_str() {
                    "escape" => {
                        self.melyth.with_session(view_id, |view, session| view.end_transform(session, false));
                    }
                    "return" | "kp_enter" | "space" => {
                        self.melyth.with_session(view_id, |view, session| {
                            if view.transform_picks_snap_base(session) {
                                view.set_transform_snap_base(session);
                            } else {
                                view.end_transform(session, true);
                            }
                        });
                    }
                    "b" if !modifiers.control && !modifiers.option && !modifiers.command => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.set_transform_snap_base(session);
                        });
                    }
                    "a" if modifiers.option && !modifiers.command => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.remove_transform_snap_point(session);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "a" if !modifiers.option => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.add_transform_snap_point(session);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "x" | "y" | "z" => {
                        let axis = match lower.as_str() {
                            "x" => 0,
                            "y" => 1,
                            _ => 2,
                        };

                        self.melyth.with_session(view_id, |view, session| {
                            view.constrain_transform(session, axis, modifiers.shift);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "g" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.switch_transform_named(session, "Move");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "r" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.switch_transform_named(session, "Rotate");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "s" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.switch_transform_named(session, "Scale");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "c" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.clear_transform_constraint(session);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "tab" if modifiers.shift => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.toggle_transform_snap(session);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "backspace" => {
                        self.melyth.with_session(view_id, |view, session| {
                            if modifiers.control {
                                view.press_transform_numeric_key_named(session, "eraseWordBefore");
                            } else {
                                view.type_into_transform(session, None);
                            }

                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "delete" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.press_transform_numeric_key_named(session, "eraseAfter");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "left" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.press_transform_numeric_key_named(session, "cursorLeft");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "right" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.press_transform_numeric_key_named(session, "cursorRight");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "home" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.press_transform_numeric_key_named(session, "cursorHome");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "end" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.press_transform_numeric_key_named(session, "cursorEnd");
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "page_up" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.resize_transform_proportional(session, 1, precise);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    "page_down" => {
                        self.melyth.with_session(view_id, |view, session| {
                            view.resize_transform_proportional(session, -1, precise);
                            view.update_transform(session, None, snap, precise);
                        });
                    }
                    _ => {
                        if let Some(character) = key.chars().next()
                            && key.chars().count() == 1
                            && "0123456789.-=*/".contains(character)
                        {
                            self.melyth.with_session(view_id, |view, session| {
                                view.type_into_transform(session, Some(character));
                                view.update_transform(session, None, snap, precise);
                            });
                        }
                    }
                }

                self.tag_views_changed_by(Some(view_id));
                self.refreshed_areas();
            }
            _ => return false,
        }

        true
    }
}
