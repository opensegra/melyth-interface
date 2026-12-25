use std::path::PathBuf;
use std::process::ExitCode;

use melyth_app::gallery::{index_path, written_gallery};

const PIXELS_PER_POINT: f32 = 2.0;

fn main() -> ExitCode {
    let into = std::env::args().nth(1).map_or_else(|| PathBuf::from("target/melyth-gallery"), PathBuf::from);

    match written_gallery(&into, PIXELS_PER_POINT) {
        Ok(painted) => {
            println!("{} states written to {}", painted.len(), index_path(&into).display());

            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("the gallery could not be painted: {error}");

            ExitCode::FAILURE
        }
    }
}
