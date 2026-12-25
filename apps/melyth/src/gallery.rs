use std::fs::{create_dir_all, write};
use std::path::{Path, PathBuf};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;

use crate::component_shot::{ComponentShotError, PaintedPixels, painted_component, written_shot};
use crate::interface_component::{ComponentState, InterfaceComponent};
use crate::region_screen::RegionScreen;
use crate::splash_screen::SplashScreen;
use crate::window_screen::WindowScreen;

pub type PaintStep = Box<dyn Fn(f32) -> Result<PaintedPixels, ComponentShotError>>;

pub struct GalleryEntry {
    pub component: &'static str,
    pub state: &'static str,
    pub width_points: f32,
    pub height_points: f32,
    pub painted: PaintStep,
}

pub struct PaintedEntry {
    pub component: &'static str,
    pub state: &'static str,
    pub width_points: f32,
    pub height_points: f32,
    pub file_name: String,
    pub source: String,
}

fn entries_of<Shown>() -> Vec<GalleryEntry>
where
    Shown: InterfaceComponent,
    Shown::Properties: 'static,
{
    Shown::states()
        .into_iter()
        .map(|shown| {
            let ComponentState { state, shade, width_points, height_points, properties } = shown;

            GalleryEntry {
                component: Shown::COMPONENT,
                state,
                width_points,
                height_points,
                painted: Box::new(move |pixels_per_point| {
                    painted_component::<Shown>(&properties, shade, width_points, height_points, pixels_per_point)
                }),
            }
        })
        .collect()
}

pub fn catalogue() -> Vec<GalleryEntry> {
    let mut every = entries_of::<SplashScreen>();

    every.extend(entries_of::<RegionScreen>());
    every.extend(entries_of::<WindowScreen>());

    every
}

pub fn written_gallery(into: &Path, pixels_per_point: f32) -> Result<Vec<PaintedEntry>, ComponentShotError> {
    create_dir_all(into)?;

    let mut painted = Vec::new();

    for entry in catalogue() {
        let (rgba, width, height) = (entry.painted)(pixels_per_point)?;
        let file_name = file_name_of(entry.component, entry.state);

        let file = into.join(&file_name);

        written_shot(&rgba, width, height, &file)?;
        painted.push(PaintedEntry {
            source: format!("data:image/png;base64,{}", STANDARD.encode(std::fs::read(&file)?)),
            component: entry.component,
            state: entry.state,
            width_points: entry.width_points,
            height_points: entry.height_points,
            file_name,
        });
    }

    write(into.join("index.html"), page_of(&painted))?;

    Ok(painted)
}

pub fn index_path(into: &Path) -> PathBuf {
    into.join("index.html")
}

fn file_name_of(component: &str, state: &str) -> String {
    let stem: String = format!("{component}-{state}")
        .chars()
        .map(|letter| if letter.is_ascii_alphanumeric() { letter.to_ascii_lowercase() } else { '-' })
        .collect();

    format!("{stem}.png")
}

fn page_of(painted: &[PaintedEntry]) -> String {
    let cards: String = painted
        .iter()
        .map(|entry| {
            format!(
                concat!(
                    "<figure class=\"card\">",
                    "<div class=\"shot\" style=\"width:{width}px;height:{height}px\">",
                    "<img src=\"{source}\" width=\"{width}\" height=\"{height}\" alt=\"{component}, {state}\">",
                    "</div>",
                    "<figcaption><b>{component}</b><span>{state}</span>",
                    "<code>{width} × {height} pt</code></figcaption>",
                    "</figure>",
                ),
                component = entry.component,
                state = entry.state,
                source = entry.source,
                width = entry.width_points as u32,
                height = entry.height_points as u32,
            )
        })
        .collect();

    format!(include_str!("gallery.html"), count = painted.len(), cards = cards)
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_render::renderer_core_viewport_new::gpu::shared_context;

    #[test]
    fn every_state_paints_and_the_pane_is_written() {
        let into = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/melyth-gallery");

        if shared_context().is_none() {
            return;
        }

        let painted = written_gallery(&into, 2.0).expect("every catalogued state paints");

        assert_eq!(painted.len(), catalogue().len());
        assert!(index_path(&into).exists());
    }

    #[test]
    fn a_state_name_becomes_one_file_name() {
        assert_eq!(file_name_of("splash screen", "no recent files"), "splash-screen-no-recent-files.png");
    }
}
