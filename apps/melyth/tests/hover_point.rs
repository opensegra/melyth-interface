use melyth_app::host_window::HostWindow;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use objc2_foundation::NSPoint;

#[test]
fn a_screen_point_and_its_window_point_reach_the_same_control_place() {
    let Ok(window) = HostWindow::opened_in_background("Melyth hover", Rgba::grey(0.1), 1280.0, 800.0, 2.0) else {
        return;
    };

    let origin = window.screen_origin();
    let in_window = NSPoint::new(240.0, 180.0);
    let on_screen = NSPoint::new(in_window.x + origin.x, in_window.y + origin.y);

    let from_window = window.point_in_view(in_window, true).expect("the window has a content view");
    let from_screen = window.point_in_view(on_screen, false).expect("the window has a content view");

    assert_eq!(from_window, from_screen);
}

#[test]
fn a_screen_point_read_as_a_window_point_is_wrong_by_the_window_origin() {
    let Ok(window) = HostWindow::opened_in_background("Melyth hover", Rgba::grey(0.1), 1280.0, 800.0, 2.0) else {
        return;
    };

    let origin = window.screen_origin();

    if origin.x == 0.0 && origin.y == 0.0 {
        return;
    }

    let in_window = NSPoint::new(240.0, 180.0);
    let on_screen = NSPoint::new(in_window.x + origin.x, in_window.y + origin.y);

    let correct = window.point_in_view(on_screen, false).expect("the window has a content view");
    let mistaken = window.point_in_view(on_screen, true).expect("the window has a content view");

    assert_ne!(correct, mistaken);
    assert_eq!(mistaken.x - correct.x, origin.x as f32);
}
