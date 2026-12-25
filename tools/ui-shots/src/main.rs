mod headless_painter;
mod interface_shot;
mod pair_catalogue;
mod pair_reading;
mod png_file;
mod reference_capture;
mod reference_pairs;
mod reference_probe;
mod shot_catalogue;
mod shot_scene;
mod ui_shot_error;
mod viewport_chrome_shots;
mod viewport_popover_shots;
mod window_bar_shots;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;

use crate::headless_painter::HeadlessPainter;
use crate::interface_shot::InterfaceShot;
use crate::pair_catalogue::{MELYTH_PICTURE_NAME, write_catalogue, write_pair};
use crate::png_file::write_rgba_png;
use crate::reference_capture::{KEEP_REFERENCE_FLAG, PictureSide, picture_side, stored_picture_side};
use crate::reference_pairs::reference_side;
use crate::reference_probe::{ReferenceReadings, probed_reference};
use crate::shot_catalogue::{SHOT_NAMES, composed_shot, known_names};
use crate::ui_shot_error::UiShotError;
use melyth_render_core::interface_icons::icon_atlas_pack::packed_icon_atlas;

const PIXELS_PER_POINT: f32 = 2.0;
const DEFAULT_OUTPUT_DIRECTORY: &str = "target/tmp/ui-shots";
const ALL_PIECES_FLAG: &str = "--all";
const OUTPUT_FLAG: &str = "--out";

struct AskedShots {
    names: Vec<String>,
    directory: PathBuf,
    keeps_reference: bool,
}

fn main() -> ExitCode {
    match painted_interface_pairs() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("ui-shots: {error}");

            ExitCode::FAILURE
        }
    }
}

fn asked_shots(arguments: &[String]) -> Result<AskedShots, UiShotError> {
    let mut names = Vec::new();
    let mut directory = PathBuf::from(DEFAULT_OUTPUT_DIRECTORY);
    let mut keeps_reference = false;
    let mut reading = arguments.iter();

    while let Some(argument) = reading.next() {
        match argument.as_str() {
            ALL_PIECES_FLAG => names.extend(SHOT_NAMES.iter().map(|name| (*name).to_owned())),
            KEEP_REFERENCE_FLAG => keeps_reference = true,
            OUTPUT_FLAG => {
                directory = reading.next().map(PathBuf::from).ok_or(UiShotError::NoOutputDirectory)?;
            }
            asked => names.push(asked.to_owned()),
        }
    }

    if names.is_empty() {
        return Err(UiShotError::NoPieceAsked { known: known_names() });
    }

    Ok(AskedShots { names, directory, keeps_reference })
}

fn painted_interface_pairs() -> Result<(), UiShotError> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let asked = asked_shots(&arguments)?;
    let mut glyphs = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .map_err(|source| UiShotError::UnusableInterfaceFont { source })?;
    let mut shots = Vec::new();

    for name in &asked.names {
        shots.push(composed_shot(name, &mut glyphs)?);
    }

    let mut icon_names = BTreeSet::new();

    for shot in &shots {
        icon_names.extend(shot.draw.icon_names());
    }

    let packed = packed_icon_atlas(&icon_names, PIXELS_PER_POINT)?;
    let mut painter = HeadlessPainter::created()?;

    painter.adopt_icons(&packed.atlas)?;
    std::fs::create_dir_all(&asked.directory)
        .map_err(|source| UiShotError::UnmakeableDirectory { path: asked.directory.clone(), source })?;

    let (probed, probe_trouble) =
        if asked.keeps_reference { (None, None) } else { read_the_reference(&asked.directory) };
    let mut outcomes = Vec::new();

    for shot in &shots {
        let folder = asked.directory.join(shot.name);

        std::fs::create_dir_all(&folder)
            .map_err(|source| UiShotError::UnmakeableDirectory { path: folder.clone(), source })?;

        let side = reference_side(shot, probed.as_ref());
        let captured = if asked.keeps_reference {
            stored_picture_side(shot.name, &folder)
        } else {
            picture_side(shot.name, &folder)
        };
        let outcome = write_pair(&folder, shot, &side, &captured)?;

        paint_melyth_side(&mut painter, &mut glyphs, shot, &folder.join(MELYTH_PICTURE_NAME))?;

        if let PictureSide::Captured(reference) = &captured {
            println!("ui-shots: the reference's picture is {}", reference.picture.display());
        }

        println!("ui-shots: {} is {} ({}): {}", outcome.name, outcome.said, outcome.pictures, shot.note);

        for difference in &outcome.differences {
            println!("ui-shots:   {difference}");
        }

        outcomes.push(outcome);
    }

    if !packed.without_art.is_empty() {
        println!(
            "ui-shots: the icon pack holds no art for {}. The app draws those as system symbols, so they are blank here",
            packed.without_art.join(" ")
        );
    }

    let catalogue = write_catalogue(&asked.directory, &outcomes, probed.as_ref(), probe_trouble.as_deref())?;

    println!("ui-shots: {} pair(s) are in {}", outcomes.len(), asked.directory.display());
    println!("ui-shots: the catalogue is {}", catalogue.display());

    let needing = outcomes.iter().filter(|outcome| outcome.needs_attention).count();

    if needing > 0 {
        return Err(UiShotError::PairsNeedAttention { count: needing });
    }

    Ok(())
}

fn read_the_reference(directory: &Path) -> (Option<ReferenceReadings>, Option<String>) {
    match probed_reference(directory) {
        Ok(readings) => (Some(readings), None),
        Err(trouble) => {
            let said = trouble.to_string();

            eprintln!("ui-shots: the reference could not be read: {said}");

            (None, Some(said))
        }
    }
}

fn paint_melyth_side(
    painter: &mut HeadlessPainter,
    glyphs: &mut GlyphAtlas,
    shot: &InterfaceShot,
    path: &Path,
) -> Result<(), UiShotError> {
    let size_pixels =
        ((shot.width_points * PIXELS_PER_POINT).round() as u32, (shot.height_points * PIXELS_PER_POINT).round() as u32);
    let painted = painter.painted_pixels(&shot.draw, size_pixels, PIXELS_PER_POINT, glyphs)?;
    let cropped = painted.top_rows((shot.shown_height_points * PIXELS_PER_POINT).round() as u32);

    write_rgba_png(path, &cropped)?;

    let missing = painter.take_missing_icons();

    println!(
        "ui-shots: {} is {}x{} pixels{}",
        path.display(),
        cropped.width_pixels,
        cropped.height_pixels,
        if missing.is_empty() { String::new() } else { format!(" (no art for {})", missing.join(" ")) }
    );

    Ok(())
}
