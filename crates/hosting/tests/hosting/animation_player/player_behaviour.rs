use std::cell::RefCell;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

use melyth_engine_session::animation_playback::{FrameAsk, PlayerFootage, PlayerFrames, PlayerNews, PlayerPixels};
use melyth_hosting::animation_player::animation_player_window::AnimationPlayerWindow;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};

const LONGEST_WAIT: Duration = Duration::from_secs(10);
const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];

struct HeldFrames {
    colours: Vec<[u8; 4]>,
    news: RefCell<VecDeque<PlayerNews>>,
}

impl HeldFrames {
    fn of(colours: Vec<[u8; 4]>) -> Self {
        let opened = if colours.is_empty() {
            PlayerNews::Refused("File '/no/such/frame.png' not found".to_owned())
        } else {
            PlayerNews::Opened { frame_count: colours.len() as i64 }
        };

        Self { colours, news: RefCell::new(VecDeque::from([opened])) }
    }
}

impl PlayerFrames for HeldFrames {
    fn ask(&self, ask: FrameAsk) -> bool {
        let pixels = PlayerPixels { width: 1, height: 1, rgba: self.colours[ask.index as usize].to_vec() };

        self.news.borrow_mut().push_back(PlayerNews::Frame { ask, picture: Ok(pixels) });

        true
    }

    fn next_news(&self) -> Option<PlayerNews> {
        self.news.borrow_mut().pop_front()
    }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn opened(colours: Vec<[u8; 4]>) -> AnimationPlayerWindow {
    let footage = PlayerFootage { frames: Box::new(HeldFrames::of(colours)), frame_step: 1, frames_per_second: 10.0 };

    AnimationPlayerWindow::opened(footage, (640.0, 360.0))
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
fn the_player_shows_each_frame_when_its_time_comes_and_steps_back_on_a_key() {
    let mut player = opened(vec![RED, BLUE]);

    assert_eq!(next_picture(&mut player, 0.0).rgba, RED);
    assert_eq!(next_picture(&mut player, 0.1).rgba, BLUE);
    assert!(!player.closes_after(&key("left")));
    assert_eq!(next_picture(&mut player, 0.0).rgba, RED);
    assert!(!player.wants_frames());
    assert!(player.closes_after(&key("escape")));
}

#[test]
fn a_player_without_frames_stops_asking_for_turns() {
    let mut player = opened(Vec::new());
    let started = Instant::now();

    while player.wants_frames() && started.elapsed() < LONGEST_WAIT {
        assert!(player.stepped(0.0).is_none());
        std::thread::yield_now();
    }

    assert!(!player.wants_frames());
}
