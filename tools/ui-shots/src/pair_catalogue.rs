use std::path::{Path, PathBuf};

use crate::interface_shot::InterfaceShot;
use crate::pair_reading::PairVerdict;
use crate::reference_capture::{BACKGROUND_HAS_NO_WINDOW, PictureSide, REFERENCE_PICTURE_NAME};
use crate::reference_pairs::{NUMBERS_AGAINST_NUMBERS, ReferenceSide};
use crate::reference_probe::{PROBE_READINGS_NAME, PROBE_SCRIPT_NAME, REFERENCE_APP, ReferenceReadings};
use crate::ui_shot_error::UiShotError;

pub const CATALOGUE_NAME: &str = "catalogue.md";
pub const MELYTH_PICTURE_NAME: &str = "melyth.png";
pub const REFERENCE_SIDE_NAME: &str = "reference.txt";
pub const RECORD_NAME: &str = "record.md";

pub struct PairOutcome {
    pub name: &'static str,
    pub said: String,
    pub pictures: String,
    pub reference_picture: bool,
    pub needs_attention: bool,
    pub differences: Vec<String>,
}

fn written_text(path: &Path, text: &str) -> Result<(), UiShotError> {
    std::fs::write(path, text).map_err(|source| UiShotError::UnwritableRecord { path: path.to_owned(), source })
}

fn picture_paragraph(picture: &PictureSide) -> String {
    match picture {
        PictureSide::Captured(captured) => format!(
            "**The reference's picture.** `{REFERENCE_PICTURE_NAME}`, {}\nSo this pair is picture against picture: both pictures are on disk beside this record. The verdict above is still read from the numbers below, because the two interfaces are painted by different renderers and no pixel comparison between them would mean anything.\n\n",
            captured.how
        ),
        PictureSide::NotCaptured { why } => format!(
            "**The reference's picture.** NONE. A background copy of the reference was launched and its window capture was attempted, and it failed: {why}\n\n"
        ),
        PictureSide::NoPlan { tried } => {
            format!("**The reference's picture.** NONE, and this piece cannot be captured. {tried}\n\n")
        }
    }
}

fn reference_side_text(shot: &InterfaceShot, side: &ReferenceSide, picture: &PictureSide) -> String {
    let mut text = format!("{} - the reference's side\n\n", shot.name);

    match &side.verdict {
        PairVerdict::NoReferenceEquivalent { why } => {
            text.push_str(why);
            text.push('\n');

            return text;
        }
        PairVerdict::Unproved { why } => {
            text.push_str("NOT PROVED: ");
            text.push_str(why);
            text.push_str("\n\n");
        }
        PairVerdict::Matched | PairVerdict::Differs { .. } => {}
    }

    text.push_str(&picture_paragraph(picture));

    if !matches!(picture, PictureSide::Captured(_)) {
        text.push_str(NUMBERS_AGAINST_NUMBERS);
        text.push_str("\n\n");
    }

    text.push_str("The reference's own numbers\n");

    for reading in &side.readings {
        text.push_str(&format!(
            "{} = {}\n    where it comes from: {}\n    Melyth = {}\n",
            reading.key(),
            reading.reference_said(),
            reading.source(),
            reading.melyth_said()
        ));
    }

    text.push_str(&format!(
        "\nThe probe that read the reference is {PROBE_SCRIPT_NAME} beside this catalogue, its readings are in {PROBE_READINGS_NAME}, and it ran {REFERENCE_APP} with -b --factory-startup.\n"
    ));

    text
}

fn record_text(shot: &InterfaceShot, side: &ReferenceSide, picture: &PictureSide) -> String {
    let mut text = format!("# {}\n\n**Verdict: {}**\n\n", shot.name, side.verdict.said());

    text.push_str(&format!(
        "**Melyth's side.** {}\nThe picture is `{MELYTH_PICTURE_NAME}`, painted headlessly by `cargo xtask ui-shots {}`: no window, no Swift app, and no engine session.\n\n",
        shot.note, shot.name
    ));
    text.push_str(&picture_paragraph(picture));

    match &side.verdict {
        PairVerdict::NoReferenceEquivalent { why } => {
            text.push_str(&format!("**The reference's numbers.** {why}\n"));

            return text;
        }
        PairVerdict::Unproved { why } => {
            text.push_str(&format!("**The reference's numbers.** NOT PROVED: {why}\n"));

            return text;
        }
        PairVerdict::Matched | PairVerdict::Differs { .. } => {}
    }

    text.push_str(&format!("**The reference's numbers.** They are in `{REFERENCE_SIDE_NAME}`.\n\n"));
    text.push_str("| reading | the reference | Melyth | matched | where the reference's number comes from |\n");
    text.push_str("|---|---|---|---|---|\n");

    for reading in &side.readings {
        text.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            reading.key(),
            reading.reference_said(),
            reading.melyth_said(),
            if reading.matched() { "yes" } else { "**no**" },
            reading.source()
        ));
    }

    if let PairVerdict::Differs { differences } = &side.verdict {
        text.push_str("\n## What differs, and so what to fix\n\n");

        for difference in differences {
            text.push_str(&format!("- {difference}\n"));
        }
    }

    text
}

fn pair_differences(side: &ReferenceSide, picture: &PictureSide) -> Vec<String> {
    let mut differences = match &side.verdict {
        PairVerdict::Differs { differences } => differences.clone(),
        PairVerdict::NoReferenceEquivalent { why } | PairVerdict::Unproved { why } => vec![why.clone()],
        PairVerdict::Matched => Vec::new(),
    };

    if let PictureSide::NotCaptured { why } = picture {
        differences.push(format!("this piece can be captured from the reference, but the capture failed: {why}"));
    }

    differences
}

pub fn write_pair(
    folder: &Path,
    shot: &InterfaceShot,
    side: &ReferenceSide,
    picture: &PictureSide,
) -> Result<PairOutcome, UiShotError> {
    written_text(&folder.join(REFERENCE_SIDE_NAME), &reference_side_text(shot, side, picture))?;
    written_text(&folder.join(RECORD_NAME), &record_text(shot, side, picture))?;

    let captured = matches!(picture, PictureSide::Captured(_));
    let pictures = if captured { "picture against picture".to_owned() } else { "numbers against numbers".to_owned() };

    Ok(PairOutcome {
        name: shot.name,
        said: side.verdict.said(),
        pictures,
        reference_picture: captured,
        needs_attention: side.verdict.needs_attention() || matches!(picture, PictureSide::NotCaptured { .. }),
        differences: pair_differences(side, picture),
    })
}

pub fn write_catalogue(
    directory: &Path,
    outcomes: &[PairOutcome],
    probed: Option<&ReferenceReadings>,
    probe_trouble: Option<&str>,
) -> Result<PathBuf, UiShotError> {
    let mut text = String::from(
        "# Interface pairs\n\nOne row per piece of the interface: Melyth's picture, the reference's picture where one can be captured, the reference's numbers, and whether they matched. `cargo xtask ui-shots --all` writes this.\n\n",
    );

    text.push_str("| piece | verdict | kind of pair | Melyth's picture | the reference's picture | the reference's numbers | the record |\n");
    text.push_str("|---|---|---|---|---|---|---|\n");

    for outcome in outcomes {
        let reference_picture = if outcome.reference_picture {
            format!("[{1}]({0}/{1})", outcome.name, REFERENCE_PICTURE_NAME)
        } else {
            "none".to_owned()
        };

        text.push_str(&format!(
            "| {0} | {1} | {2} | [{3}]({0}/{3}) | {4} | [{5}]({0}/{5}) | [{6}]({0}/{6}) |\n",
            outcome.name,
            outcome.said,
            outcome.pictures,
            MELYTH_PICTURE_NAME,
            reference_picture,
            REFERENCE_SIDE_NAME,
            RECORD_NAME
        ));
    }

    let needing: Vec<&PairOutcome> = outcomes.iter().filter(|outcome| outcome.needs_attention).collect();

    if needing.is_empty() {
        text.push_str("\nEvery pair above matched the reference.\n");
    } else {
        text.push_str("\n## Pairs that did not match, and so are defects to fix\n\n");

        for outcome in needing {
            text.push_str(&format!("### {}\n\n", outcome.name));

            for difference in &outcome.differences {
                text.push_str(&format!("- {difference}\n"));
            }

            text.push('\n');
        }
    }

    text.push_str(&format!("\n## How the reference's pictures are taken\n\n{BACKGROUND_HAS_NO_WINDOW}\n"));

    match (probed, probe_trouble) {
        (Some(readings), _) => {
            written_text(&directory.join(PROBE_READINGS_NAME), &format!("{}\n", readings.raw))?;
            text.push_str(&format!(
                "\nThe reference's numbers were read by `{PROBE_SCRIPT_NAME}` run as `{REFERENCE_APP} -b --factory-startup --python-exit-code 1 --python {PROBE_SCRIPT_NAME}`; its readings are in `{PROBE_READINGS_NAME}`.\n"
            ));
        }
        (None, Some(trouble)) => {
            text.push_str(&format!("\nThe reference could not be read: {trouble}\n"));
        }
        (None, None) => {}
    }

    let path = directory.join(CATALOGUE_NAME);

    written_text(&path, &text)?;

    Ok(path)
}
