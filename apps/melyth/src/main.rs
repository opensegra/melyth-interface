use std::path::PathBuf;
use std::process::ExitCode;

use melyth_app::component_shot::{painted_component, written_shot};
use melyth_app::interface_component::InterfaceComponent;
use melyth_app::splash_screen::SplashScreen;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;

const WIDTH_POINTS: f32 = 420.0;
const HEIGHT_POINTS: f32 = 300.0;
const PIXELS_PER_POINT: f32 = 2.0;

fn main() -> ExitCode {
    let into = std::env::args().nth(1).map_or_else(|| PathBuf::from("target/melyth-splash.png"), PathBuf::from);
    let every = SplashScreen::states();
    let shown = &every[0].properties;
    let painted =
        painted_component::<SplashScreen>(shown, ThemeShade::Dark, WIDTH_POINTS, HEIGHT_POINTS, PIXELS_PER_POINT);

    match painted.and_then(|(rgba, width, height)| written_shot(&rgba, width, height, &into).map(|()| (width, height)))
    {
        Ok((width, height)) => {
            println!("splash {width} by {height} pixels written to {}", into.display());

            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("the splash could not be painted: {error}");

            ExitCode::FAILURE
        }
    }
}
