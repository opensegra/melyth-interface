use std::process::ExitCode;

use melyth_app::host_application::opened_window;

fn main() -> ExitCode {
    let seconds = std::env::args().nth(1).and_then(|given| given.parse::<f64>().ok());

    match opened_window(seconds) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("the window could not be opened: {error}");

            ExitCode::FAILURE
        }
    }
}
