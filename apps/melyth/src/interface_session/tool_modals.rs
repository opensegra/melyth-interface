use super::*;
use melyth_interface::hit_path::region_event::LogicalPointerButton;

impl InterfaceSession {
    pub(super) fn tool_modal_view(&mut self) -> Option<(u32, &'static str)> {
        let MelythEngine { engine, views, .. } = &mut self.melyth;
        let session = &*engine.session();

        views.iter().find_map(|(&id, view)| {
            if view.has_modal_bevel(session) {
                return Some((id, "bevel"));
            }
            if view.has_modal_inset(session) {
                return Some((id, "inset"));
            }
            if view.has_modal_point_normals(session) {
                return Some((id, "point_normals"));
            }
            if view.has_modal_knife(session) {
                return Some((id, "knife"));
            }
            if view.has_modal_loop_cut(session) {
                return Some((id, "loop_cut"));
            }
            if view.has_modal_ruler(session) {
                return Some((id, "ruler"));
            }
            if view.has_modal_curve_draw(session) {
                return Some((id, "curve_draw"));
            }
            if view.has_modal_brush_radial(session) {
                return Some((id, "brush_radial"));
            }
            if view.size_edit.is_some() {
                return Some((id, "size_edit"));
            }
            if view.shape_edit.is_some() {
                return Some((id, "shape_edit"));
            }
            if view.annotation.is_some() {
                return Some((id, "annotation"));
            }
            if view.interpolation_drag.is_some() {
                return Some((id, "interpolation"));
            }

            None
        })
    }

    pub(super) fn responded_tool_modal(&mut self, event: &RegionEvent) -> bool {
        if let Some(view_id) = self.sculpt_stroke {
            match event {
                RegionEvent::PointerMoved { point, .. } => {
                    if let Some(pixel) = self.gizmo_pixel_of(view_id, *point) {
                        self.melyth.with_session(view_id, |view, session| {
                            let _ = view.move_sculpt_stroke(session, (pixel, 1.0));
                        });
                        self.tag_views_changed_by(Some(view_id));
                    }

                    return true;
                }
                RegionEvent::PointerReleased { point, .. } => {
                    self.sculpt_stroke = None;
                    if let Some(pixel) = self.gizmo_pixel_of(view_id, *point) {
                        self.melyth.with_session(view_id, |view, session| {
                            let _ = view.end_sculpt_stroke(session, pixel);
                        });
                        self.tag_views_changed_by(Some(view_id));
                        self.refreshed_areas();
                    }

                    return true;
                }
                _ => {}
            }
        }

        let Some((view_id, kind)) = self.tool_modal_view() else {
            return false;
        };

        let pixel = self.last_pointer_point.and_then(|point| self.gizmo_pixel_of(view_id, point)).unwrap_or(Vec2::ZERO);

        match kind {
            "bevel" => match event {
                RegionEvent::PointerMoved { point, modifiers } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                    self.melyth.with_session(view_id, |view, session| {
                        view.hold_bevel_keys(session, moved, modifiers.control, modifiers.shift);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.end_transform(session, false));
                }
                RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. } => {
                    if *delta_y_points != 0.0 {
                        self.melyth.with_session(view_id, |view, session| {
                            view.pan_bevel(session, *delta_y_points);
                        });
                    }
                }
                RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                    "escape" => self.melyth.with_session(view_id, |view, session| view.end_transform(session, false)),
                    "return" | "kp_enter" | "space" => {
                        self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                    }
                    "backspace" => {
                        self.melyth.with_session(view_id, |view, session| view.type_into_bevel(session, None));
                    }
                    _ => {
                        if let Some(ch) = key.chars().next()
                            && key.chars().count() == 1
                            && "0123456789.-".contains(ch)
                        {
                            self.melyth.with_session(view_id, |view, session| view.type_into_bevel(session, Some(ch)));
                        }
                    }
                },
                _ => return false,
            },
            "inset" => match event {
                RegionEvent::PointerMoved { point, modifiers } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                    self.melyth.with_session(view_id, |view, session| {
                        view.hold_inset_keys(session, moved, modifiers.control, modifiers.shift);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.end_transform(session, false));
                }
                RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                    "escape" => self.melyth.with_session(view_id, |view, session| view.end_transform(session, false)),
                    "return" | "kp_enter" | "space" => {
                        self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                    }
                    "backspace" => {
                        self.melyth.with_session(view_id, |view, session| view.type_into_transform(session, None));
                    }
                    _ => {
                        if let Some(ch) = key.chars().next()
                            && key.chars().count() == 1
                            && "0123456789.-".contains(ch)
                        {
                            self.melyth
                                .with_session(view_id, |view, session| view.type_into_transform(session, Some(ch)));
                        }
                    }
                },
                _ => return false,
            },
            "point_normals" => match event {
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.end_transform(session, false));
                }
                RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                    "escape" => self.melyth.with_session(view_id, |view, session| view.end_transform(session, false)),
                    "return" | "kp_enter" | "space" => {
                        self.melyth.with_session(view_id, |view, session| view.end_transform(session, true));
                    }
                    _ => return false,
                },
                _ => return false,
            },
            "knife" => match event {
                RegionEvent::PointerMoved { point, modifiers } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                    self.melyth.with_session(view_id, |view, session| {
                        view.knife_named_input(session, "MOUSEMOVE", modifiers.shift, moved);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, point, modifiers, .. } => {
                    let pressed = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                    self.melyth.with_session(view_id, |view, session| {
                        view.knife_named_input(session, "ADD_CUT", modifiers.shift, pressed);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, modifiers, .. } => {
                    self.melyth.with_session(view_id, |view, session| {
                        view.knife_named_input(session, "NEW_CUT", modifiers.shift, pixel);
                    });
                }
                RegionEvent::KeyPressed { key, modifiers } => {
                    let input = match key.to_ascii_lowercase().as_str() {
                        "escape" => "CANCEL",
                        "return" | "kp_enter" | "space" => "CONFIRM",
                        "e" => "NEW_CUT",
                        "a" => "ANGLE_SNAP_TOGGLE",
                        "c" => "CUT_THROUGH_TOGGLE",
                        "x" => "X_AXIS",
                        "y" => "Y_AXIS",
                        "z" => "Z_AXIS",
                        _ => return false,
                    };

                    self.melyth.with_session(view_id, |view, session| {
                        view.knife_named_input(session, input, modifiers.shift, pixel);
                    });
                }
                _ => return false,
            },
            "loop_cut" => match event {
                RegionEvent::PointerMoved { point, .. } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);
                    let gesture = self.next_gizmo_gesture;

                    self.melyth.with_session(view_id, |view, session| {
                        view.loop_cut_named_event(session, "move", moved, gesture);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, point, .. } => {
                    let pressed = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);
                    let gesture = self.next_gizmo_gesture;

                    self.next_gizmo_gesture += 1;
                    self.melyth.with_session(view_id, |view, session| {
                        view.loop_cut_named_event(session, "confirm", pressed, gesture);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                    let gesture = self.next_gizmo_gesture;

                    self.melyth.with_session(view_id, |view, session| {
                        view.loop_cut_named_event(session, "cancel", pixel, gesture);
                    });
                }
                RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. } => {
                    if *delta_y_points != 0.0 {
                        let name = if *delta_y_points > 0.0 { "increase" } else { "decrease" };
                        let gesture = self.next_gizmo_gesture;

                        self.melyth.with_session(view_id, |view, session| {
                            view.loop_cut_named_event(session, name, pixel, gesture);
                        });
                    }
                }
                RegionEvent::KeyPressed { key, .. } => {
                    let name = match key.to_ascii_lowercase().as_str() {
                        "escape" => "cancel",
                        "return" | "kp_enter" | "space" => "confirm",
                        "page_up" | "+" => "increase",
                        "page_down" | "-" => "decrease",
                        _ => return false,
                    };
                    let gesture = self.next_gizmo_gesture;

                    self.next_gizmo_gesture += 1;
                    self.melyth.with_session(view_id, |view, session| {
                        view.loop_cut_named_event(session, name, pixel, gesture);
                    });
                }
                _ => return false,
            },
            "ruler" => match event {
                RegionEvent::PointerMoved { point, modifiers } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);
                    let snap = modifiers.control;
                    let thickness = modifiers.shift;

                    self.melyth.with_session(view_id, |view, session| {
                        view.drag_ruler(session, moved, Default::default());
                        let _ = (snap, thickness);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                    self.melyth.with_session(view_id, |view, session| {
                        let _ = view.finish_ruler(session);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                    self.melyth.with_session(view_id, |view, session| view.cancel_ruler(session));
                }
                RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                    "escape" => self.melyth.with_session(view_id, |view, session| view.cancel_ruler(session)),
                    "return" | "kp_enter" | "space" => {
                        self.melyth.with_session(view_id, |view, session| {
                            let _ = view.finish_ruler(session);
                        });
                    }
                    "x" => self.melyth.with_session(view_id, |view, session| {
                        view.constrain_ruler(session, 0);
                    }),
                    "y" => self.melyth.with_session(view_id, |view, session| {
                        view.constrain_ruler(session, 1);
                    }),
                    "z" => self.melyth.with_session(view_id, |view, session| {
                        view.constrain_ruler(session, 2);
                    }),
                    _ => return false,
                },
                _ => return false,
            },
            "curve_draw" => match event {
                RegionEvent::PointerMoved { point, .. } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);

                    self.melyth.with_session(view_id, |view, session| {
                        view.curve_draw_moved(session, moved, 1.0);
                    });
                }
                RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, .. } => {
                    self.melyth.with_session(view_id, |view, session| {
                        let _ = view.finish_curve_draw(session, true);
                    });
                }
                RegionEvent::KeyPressed { key, .. } if key.eq_ignore_ascii_case("escape") => {
                    self.melyth.with_session(view_id, |view, session| {
                        let _ = view.finish_curve_draw(session, false);
                    });
                }
                _ => return false,
            },
            "size_edit" if !self.responded_size_edit(view_id, event) => return false,
            "size_edit" => {}
            "shape_edit" if !self.responded_shape_edit(view_id, event, pixel) => return false,
            "shape_edit" => {}
            "annotation" if !self.responded_annotation(view_id, event) => return false,
            "annotation" => {}
            "interpolation" if !self.responded_interpolation(view_id, event) => return false,
            "interpolation" => {}
            "brush_radial" => match event {
                RegionEvent::PointerMoved { point, modifiers } => {
                    let moved = self.gizmo_pixel_of(view_id, *point).unwrap_or(pixel);
                    let snapping = modifiers.control || modifiers.command;

                    self.melyth.with_session(view_id, |view, session| {
                        view.follow_brush_radial(session, moved, modifiers.shift, snapping);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Primary, .. } => {
                    self.melyth.with_session(view_id, |view, session| {
                        view.confirm_brush_radial(session);
                    });
                }
                RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => {
                    self.melyth.with_session(view_id, |view, session| {
                        view.cancel_brush_radial(session);
                    });
                }
                RegionEvent::KeyPressed { key, .. } => match key.to_ascii_lowercase().as_str() {
                    "escape" => self.melyth.with_session(view_id, |view, session| {
                        view.cancel_brush_radial(session);
                    }),
                    "return" | "kp_enter" => self.melyth.with_session(view_id, |view, session| {
                        view.confirm_brush_radial(session);
                    }),
                    _ => return false,
                },
                _ => return false,
            },
            _ => return false,
        }

        self.tag_views_changed_by(Some(view_id));
        self.refreshed_areas();

        true
    }
}
