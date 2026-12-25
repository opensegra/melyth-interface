use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use melyth_action_values::grease_pencil::tool::image_file::ImageFileFormat;
use melyth_engine::animation_player::animation_player_command::AnimationPlayerPreset;
use melyth_engine::animation_player::animation_player_state::AnimationPlayerFlip;
use melyth_foundation::raster::ImageBuffer;
use melyth_hosting::animation_player::animation_player_window::AnimationPlayerWindow;
use melyth_hosting::animation_player::player_frame_reader::{FootageSource, PlayerPixels, turned, unbroken_files};
use melyth_hosting::animation_player::rendered_playback::{PlayerFootage, RenderedPlayback};
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_io_formats::image_tools_tiled_texture_cache::image_files::encode_image_buffer;
use melyth_operators::session_preset_core::rendered_animation::RenderedAnimation;
use melyth_video_editing_core::media_core::driver_registry::MediaSetup;

const LONGEST_WAIT: Duration = Duration::from_secs(10);
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

fn rendered(preset: AnimationPlayerPreset) -> RenderedPlayback {
    RenderedPlayback {
        animation: RenderedAnimation {
            path: "/shot/0001.png".to_owned(),
            hashed_path: "/shot/####.png".to_owned(),
            is_movie: false,
            exists: false,
            frame_start: 10,
            frame_end: 12,
            frame_step: 1,
            frame_current: 11,
            scene_frame_start: 1,
            scene_frame_end: 250,
            fps: 24,
            fps_base: 1.0,
            uses_preview_range: true,
            frames: ["/shot/0010.png", "/shot/0011.png", "/shot/0012.png"].map(str::to_owned).to_vec(),
        },
        preset,
        custom_player: PathBuf::from("/players/mine"),
        media: MediaSetup::default(),
    }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn written_frame(folder: &Path, name: &str, colour: [u8; 4]) -> String {
    let path = folder.join(name);
    let bytes = encode_image_buffer(&ImageBuffer::from_bytes(1, 1, 32, colour.to_vec()), ImageFileFormat::Png, false)
        .unwrap_or_else(|error| panic!("{error}"));

    std::fs::write(&path, bytes).unwrap_or_else(|error| panic!("{error}"));

    path.to_string_lossy().into_owned()
}

fn opened(files: Vec<String>) -> AnimationPlayerWindow {
    let footage = PlayerFootage { source: FootageSource::Files(files), frame_step: 1, frames_per_second: 10.0 };

    AnimationPlayerWindow::opened(footage, (640.0, 360.0)).unwrap_or_else(|error| panic!("{error}"))
}

fn next_picture(player: &mut AnimationPlayerWindow, elapsed_seconds: f64) -> PlayerPixels {
    let started = Instant::now();
    let mut elapsed_seconds = elapsed_seconds;

    while started.elapsed() < LONGEST_WAIT {
        if let Some(pixels) = player.stepped(std::mem::take(&mut elapsed_seconds)) {
            return pixels;
        }

        std::thread::yield_now();
    }

    panic!("no picture arrived")
}

#[test]
fn the_apps_player_starts_at_the_first_frame_of_the_preview_range() {
    let playback = rendered(AnimationPlayerPreset::InternalPlayer);

    assert_eq!(playback.missing_file(|path| path == "/shot/0010.png"), None);
    assert_eq!(playback.missing_file(|path| path == "/shot/0001.png"), Some("/shot/0010.png"));
    assert_eq!(playback.footage().source, FootageSource::Files(playback.animation.frames.clone()));
}

#[test]
fn a_program_that_takes_a_pattern_is_not_checked_for_one_file() {
    let rv = rendered(AnimationPlayerPreset::Rv);
    let custom = rendered(AnimationPlayerPreset::Custom);

    assert_eq!(rv.missing_file(|_| false), None);
    assert_eq!(rv.launch(|_| false).arguments, ["rv", "-fps", "24", "-play", "/shot/#.png", "10-12"]);
    assert_eq!(custom.missing_file(|_| false), Some("/shot/0001.png"));
    assert_eq!(custom.launch(|_| false).arguments, ["/players/mine", "/shot/0001.png"]);
}

#[test]
fn playback_stops_at_the_first_missing_file() {
    let files = ["1", "2", "4"].map(str::to_owned).to_vec();
    let found = unbroken_files(files.clone(), |path| path != "2").unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(found, ["1"]);
    assert!(
        unbroken_files(files, |path| path != "1").is_err_and(|refusal| refusal.to_string() == "File '1' not found")
    );
}

#[test]
fn a_flip_across_swaps_the_columns() {
    let pixels = PlayerPixels { width: 2, height: 1, rgba: [RED, BLUE].concat() };
    let across = AnimationPlayerFlip { horizontal: true, vertical: false };

    assert_eq!(turned(pixels.clone(), AnimationPlayerFlip::default()), pixels);
    assert_eq!(turned(pixels, across).rgba, [BLUE, RED].concat());
}

#[test]
fn the_player_shows_each_frame_when_its_time_comes_and_steps_back_on_a_key() {
    let folder = std::env::temp_dir().join(format!("melyth-player-{}", std::process::id()));

    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("{error}"));

    let files = vec![written_frame(&folder, "0001.png", RED), written_frame(&folder, "0002.png", BLUE)];
    let mut player = opened(files);

    assert_eq!(next_picture(&mut player, 0.0).rgba, RED);
    assert_eq!(next_picture(&mut player, 0.1).rgba, BLUE);
    assert!(!player.closes_after(&key("left")));
    assert_eq!(next_picture(&mut player, 0.0).rgba, RED);
    assert!(!player.wants_frames());
    assert!(player.closes_after(&key("escape")));

    std::fs::remove_dir_all(&folder).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn a_player_without_frames_stops_asking_for_turns() {
    let mut player = opened(vec!["/no/such/frame.png".to_owned()]);
    let started = Instant::now();

    while player.wants_frames() && started.elapsed() < LONGEST_WAIT {
        assert!(player.stepped(0.0).is_none());
        std::thread::yield_now();
    }

    assert!(!player.wants_frames());
}
