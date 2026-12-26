use crate::ffi_screen::melyth_screen_tool_keys::shown_viewport_mode;
use melyth_actions::keymap::pointer_binding::PointerBinding;
use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::LogicalPointerButton;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::bound_presses::pressed_operation_of_bound;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_screen_pointer_keys::{DRAG_DIRECTIONS, event_type_of};
use melyth_interface::screen::part_region::typed_part;
use melyth_interface::screen::part_regions::media_part::MediaPartRegion;
use melyth_screen_values::screen_layout::viewport_mode::EditedData;
use melyth_screen_values::workspace::pointer_keymaps::PointerKeymaps;

const PRESS_VALUE: &str = "PRESS";
const WHEEL_UP_MOUSE: &str = "WHEELUPMOUSE";
const WHEEL_DOWN_MOUSE: &str = "WHEELDOWNMOUSE";
const WHEEL_LEFT_MOUSE: &str = "WHEELLEFTMOUSE";
const WHEEL_RIGHT_MOUSE: &str = "WHEELRIGHTMOUSE";
const SMART_ZOOM: &str = "MOUSESMARTZOOM";
const ANY_VALUE: &str = "ANY";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PointerRowEvent<'a> {
    pub event_value: &'a str,
    pub direction: Option<&'a str>,
}

impl<'a> PointerRowEvent<'a> {
    pub fn of(event_value: &'a str) -> Self {
        Self { event_value, direction: None }
    }

    pub fn dragged(event_value: &'a str, direction: &'a str) -> Self {
        Self { event_value, direction: Some(direction) }
    }

    pub fn takes(&self, row: &PointerBinding) -> bool {
        row.event_value == self.event_value
            && drag_direction_of_row(row).is_none_or(|named| Some(named) == self.direction)
    }
}

pub fn drag_direction_of_row(row: &PointerBinding) -> Option<&str> {
    let (_, event) = row.row_key.rsplit_once(PointerBinding::PROPERTY_SEPARATOR)?;

    event.rsplit('.').next().filter(|last| DRAG_DIRECTIONS.contains(last))
}

fn shown_canvas_keymaps(screen: &InterfaceScreen, family: AreaFamily) -> Option<Vec<String>> {
    let area = screen.hovered_area().and_then(|area_id| screen.shown_area(area_id))?;
    let region = Some(area.region()).filter(|region| region.family() == family)?;
    let shown = match typed_part::<ImageEditorRegion>(region) {
        Some(image) => image.mask_pointer_keymaps(),
        None => typed_part::<MediaPartRegion>(region)?.region.pointer_keymaps(),
    }?;

    Some(shown.iter().chain(&PointerKeymaps::WINDOW_KEYMAPS).map(|named| (*named).to_owned()).collect())
}

pub fn pointer_keymaps_of(screen: &InterfaceScreen, family: AreaFamily) -> Vec<String> {
    if let Some(keymaps) = shown_canvas_keymaps(screen, family) {
        return keymaps;
    }

    let Some(editor) = family.editor_family() else {
        return Vec::new();
    };

    let mode = shown_viewport_mode(screen);
    let tool = screen.active_tool_of(family);

    PointerKeymaps::keymaps(&editor, None, mode, tool, EditedData::default()).unwrap_or_default()
}

pub fn pointer_operation_of(
    screen: &InterfaceScreen,
    family: AreaFamily,
    button: LogicalPointerButton,
    event: PointerRowEvent,
    modifiers: ModifierFlags,
) -> Option<PressedOperation> {
    bound_pointer_operation_of(screen, family, event_type_of(button), event, modifiers)
}

pub fn pointer_operations_of(
    screen: &InterfaceScreen,
    family: AreaFamily,
    button: LogicalPointerButton,
    event: PointerRowEvent,
    modifiers: ModifierFlags,
) -> Vec<PressedOperation> {
    let keymaps = pointer_keymaps_of(screen, family);
    let event_type = event_type_of(button);

    HeldKeymap::read(|keymap| {
        let table = keymap.pointer_bindings();

        keymaps
            .iter()
            .flat_map(|named| {
                table
                    .bound_rows_of_keymap(named)
                    .filter(|(row, _)| row.event_type == event_type && event.takes(row) && row.modifiers == modifiers)
                    .filter_map(|(_, bound)| pressed_operation_of_bound(bound))
            })
            .collect()
    })
}

pub fn smart_zoom_operation_of(
    screen: &InterfaceScreen,
    family: AreaFamily,
    modifiers: ModifierFlags,
) -> Option<PressedOperation> {
    bound_pointer_operation_of(screen, family, SMART_ZOOM, PointerRowEvent::of(ANY_VALUE), modifiers)
}

pub fn wheel_operation_of(
    screen: &InterfaceScreen,
    family: AreaFamily,
    (delta_x_points, delta_y_points): (f32, f32),
    modifiers: ModifierFlags,
) -> Option<PressedOperation> {
    let event_type = wheel_event_type_of(delta_x_points, delta_y_points)?;

    bound_pointer_operation_of(screen, family, event_type, PointerRowEvent::of(PRESS_VALUE), modifiers)
}

pub fn wheel_event_type_of(delta_x_points: f32, delta_y_points: f32) -> Option<&'static str> {
    if delta_y_points > 0.0 {
        return Some(WHEEL_UP_MOUSE);
    }
    if delta_y_points < 0.0 {
        return Some(WHEEL_DOWN_MOUSE);
    }
    if delta_x_points > 0.0 {
        return Some(WHEEL_RIGHT_MOUSE);
    }
    if delta_x_points < 0.0 {
        return Some(WHEEL_LEFT_MOUSE);
    }

    None
}

fn bound_pointer_operation_of(
    screen: &InterfaceScreen,
    family: AreaFamily,
    event_type: &str,
    event: PointerRowEvent,
    modifiers: ModifierFlags,
) -> Option<PressedOperation> {
    let keymaps = pointer_keymaps_of(screen, family);

    HeldKeymap::read(|keymap| {
        let table = keymap.pointer_bindings();

        keymaps.iter().find_map(|named| {
            table
                .bound_rows_of_keymap(named)
                .find(|(row, _)| row.event_type == event_type && event.takes(row) && row.modifiers == modifiers)
                .and_then(|(_, bound)| pressed_operation_of_bound(bound))
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_interface::screen::melyth_screen_pointer_keys::CLICK_DRAG_VALUE;
    use melyth_interface::screen::melyth_screen_pointer_keys::CLICK_VALUE;
    use melyth_interface::screen::melyth_screen_pointer_keys::LEFT_MOUSE;
    use melyth_interface::screen::melyth_screen_pointer_keys::MIDDLE_MOUSE;
    use melyth_interface::screen::melyth_screen_pointer_keys::RIGHT_MOUSE;
    use melyth_screen_values::workspace::pointer_keymaps::VIEWPORT_KEYMAP;

    #[test]
    fn a_left_click_in_the_three_d_view_is_the_reference_s_own_select_row() {
        let row = HeldKeymap::read(|keymap| {
            keymap
                .pointer_bindings()
                .rows_of_keymap(VIEWPORT_KEYMAP)
                .find(|row| {
                    row.event_type == LEFT_MOUSE
                        && row.event_value == CLICK_VALUE
                        && row.modifiers == ModifierFlags::NONE
                })
                .cloned()
        });

        assert_eq!(row.map(|row| row.operation().to_owned()), Some("view3d.select.deselect_all".to_owned()));
    }

    #[test]
    fn a_shift_left_click_toggles_instead_of_setting_the_selection() {
        let row = HeldKeymap::read(|keymap| {
            keymap
                .pointer_bindings()
                .rows_of_keymap(VIEWPORT_KEYMAP)
                .find(|row| {
                    row.event_type == LEFT_MOUSE
                        && row.event_value == CLICK_VALUE
                        && row.modifiers == ModifierFlags::SHIFT
                })
                .cloned()
        });

        assert_eq!(row.map(|row| row.operation().to_owned()), Some("view3d.select.toggle".to_owned()));
    }

    #[test]
    fn one_sculpt_key_holds_two_rows_in_the_reference_s_order_so_a_passed_through_first_reaches_the_second() {
        let operations: Vec<String> = HeldKeymap::read(|keymap| {
            keymap
                .pointer_bindings()
                .rows_of_keymap("Sculpt")
                .filter(|row| {
                    row.event_type == RIGHT_MOUSE
                        && row.event_value == PRESS_VALUE
                        && row.modifiers == ModifierFlags::SHIFT
                })
                .map(|row| row.operation().to_owned())
                .collect()
        });

        assert_eq!(
            operations,
            vec!["brush.stencil_control.scale".to_owned(), "sculpt.set_pivot_position.surface".to_owned()],
            "stencil_control polls only with a stencil brush; without one the press reaches set_pivot_position"
        );
    }

    #[test]
    fn a_wheel_notch_is_named_as_the_reference_names_it() {
        assert_eq!(wheel_event_type_of(0.0, 10.0), Some(WHEEL_UP_MOUSE));
        assert_eq!(wheel_event_type_of(0.0, -10.0), Some(WHEEL_DOWN_MOUSE));
        assert_eq!(wheel_event_type_of(10.0, 0.0), Some(WHEEL_RIGHT_MOUSE));
        assert_eq!(wheel_event_type_of(-10.0, 0.0), Some(WHEEL_LEFT_MOUSE));
        assert_eq!(wheel_event_type_of(0.0, 0.0), None);
    }

    #[test]
    fn alt_and_a_wheel_notch_over_the_timeline_steps_the_frame() {
        let row = HeldKeymap::read(|keymap| {
            keymap
                .pointer_bindings()
                .rows_of_keymap("Frames")
                .find(|row| {
                    row.event_type == WHEEL_UP_MOUSE
                        && row.event_value == PRESS_VALUE
                        && row.modifiers == ModifierFlags::OPTION
                })
                .map(|row| row.operation().to_owned())
        });

        assert!(row.is_some_and(|operation| operation.starts_with("screen.frame_offset")));
    }

    #[test]
    fn an_option_middle_drag_takes_only_the_view_axis_row_of_its_direction() {
        let operation_of = |direction: &str| {
            HeldKeymap::read(|keymap| {
                keymap
                    .pointer_bindings()
                    .rows_of_keymap(VIEWPORT_KEYMAP)
                    .find(|row| {
                        row.event_type == MIDDLE_MOUSE
                            && row.modifiers == ModifierFlags::OPTION
                            && PointerRowEvent::dragged(CLICK_DRAG_VALUE, direction).takes(row)
                    })
                    .map(|row| row.operation().to_owned())
            })
        };

        assert_eq!(operation_of("north").as_deref(), Some("view3d.view_axis.relative.top"));
        assert_eq!(operation_of("south").as_deref(), Some("view3d.view_axis.relative.bottom"));
        assert_eq!(operation_of("east").as_deref(), Some("view3d.view_axis.relative.right"));
        assert_eq!(operation_of("west").as_deref(), Some("view3d.view_axis.relative"));
        assert_eq!(operation_of("south_east"), None, "no row of the reference turns the view for that direction");
    }

    #[test]
    fn an_option_middle_click_centres_the_view_on_the_pointer() {
        let row = HeldKeymap::read(|keymap| {
            keymap
                .pointer_bindings()
                .rows_of_keymap(VIEWPORT_KEYMAP)
                .find(|row| {
                    row.event_type == MIDDLE_MOUSE
                        && row.modifiers == ModifierFlags::OPTION
                        && PointerRowEvent::of(CLICK_VALUE).takes(row)
                })
                .map(|row| row.operation().to_owned())
        });

        assert_eq!(row.as_deref(), Some("view3d.view_center_pick"));
    }

    #[test]
    fn the_back_button_and_a_smart_zoom_have_their_reference_rows_in_the_three_d_view() {
        let operation_of = |event_type: &str, event: PointerRowEvent| {
            HeldKeymap::read(|keymap| {
                keymap
                    .pointer_bindings()
                    .rows_of_keymap(VIEWPORT_KEYMAP)
                    .find(|row| {
                        row.event_type == event_type && event.takes(row) && row.modifiers == ModifierFlags::NONE
                    })
                    .map(|row| row.operation().to_owned())
            })
        };

        assert_eq!(
            operation_of("BUTTON4MOUSE", PointerRowEvent::of(PRESS_VALUE)).as_deref(),
            Some("view3d.view_selected")
        );
        assert_eq!(operation_of(SMART_ZOOM, PointerRowEvent::of(ANY_VALUE)).as_deref(), Some("view3d.localview"));
    }

    #[test]
    fn each_button_is_named_as_the_reference_s_table_names_it() {
        assert_eq!(event_type_of(LogicalPointerButton::Primary), LEFT_MOUSE);
        assert_eq!(event_type_of(LogicalPointerButton::Secondary), RIGHT_MOUSE);
        assert_eq!(event_type_of(LogicalPointerButton::Middle), MIDDLE_MOUSE);
    }
}
