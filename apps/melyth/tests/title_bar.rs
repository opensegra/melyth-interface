use melyth_app::host_window::keep_windows_behind;
use std::process::ExitCode;

use melyth_app::host_window::HostWindow;
use melyth_foundation::interface_theme::space_colours::{SpaceKind, space_colours};

const COMPONENT_TOLERANCE: f32 = 0.5 / 255.0;

fn the_main_window_title_bar_is_the_top_bar_header_colour_with_a_dark_transparent_title() -> Result<(), String> {
    let header = space_colours(SpaceKind::TopBar).header;
    let window = HostWindow::opened_in_background("Melyth title bar", header, 640.0, 400.0, 2.0)
        .map_err(|error| format!("the window did not open: {error}"))?;
    let shown = window.shown_title_bar();
    let colour_held = (shown.red - header.red).abs() <= COMPONENT_TOLERANCE
        && (shown.green - header.green).abs() <= COMPONENT_TOLERANCE
        && (shown.blue - header.blue).abs() <= COMPONENT_TOLERANCE;

    match colour_held && shown.transparent && shown.dark {
        true => Ok(()),
        false => Err(format!("the title bar shows {shown:?}, the top bar's header is {header:?}")),
    }
}

fn main() -> ExitCode {
    keep_windows_behind();

    match the_main_window_title_bar_is_the_top_bar_header_colour_with_a_dark_transparent_title() {
        Ok(()) => {
            println!("title_bar: the main window's title bar is the top bar's header colour");
            ExitCode::SUCCESS
        }
        Err(failure) => {
            eprintln!("title_bar: {failure}");
            ExitCode::FAILURE
        }
    }
}
