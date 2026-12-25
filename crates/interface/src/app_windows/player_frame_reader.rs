use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;

use melyth_engine::animation_player::animation_player_state::AnimationPlayerFlip;
use melyth_foundation::raster::{ImageBuffer, ImagePixels, flipped};
use melyth_io_formats::export_core::io_error::IoError;
use melyth_io_formats::image_tools_tiled_texture_cache::image_files::{
    SCENE_LINEAR_COLOUR_SPACE, read_image_file, top_down_bytes,
};
use melyth_io_formats::media_backend_selection::select_media_backend;
use melyth_video_editing_core::media_core::driver_registry::MediaSetup;
use melyth_video_editing_core::media_core::media_backend::MediaBackend;
use melyth_video_editing_core::media_core::media_error::MediaError;
use melyth_video_editing_core::media_core::video_frame::FrameRequest;
use thiserror::Error;

const RGBA_PLANES: u8 = 32;
const READER_THREAD_NAME: &str = "animation player frames";

#[derive(Debug, Error)]
pub enum PlayerFrameError {
    #[error("the frame reader could not start: {0}")]
    NoReader(#[from] std::io::Error),
    #[error("File '{0}' not found")]
    NotFound(String),
    #[error("'{0}' holds no picture")]
    NoPicture(String),
    #[error(transparent)]
    Unreadable(#[from] IoError),
    #[error(transparent)]
    Undecodable(#[from] MediaError),
}

#[derive(Clone, Debug, PartialEq)]
pub enum FootageSource {
    Files(Vec<String>),
    Movie { path: PathBuf, media: Box<MediaSetup> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameAsk {
    pub index: i64,
    pub flip: AnimationPlayerFlip,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerPixels {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

pub enum PlayerNews {
    Opened { frame_count: i64 },
    Refused(PlayerFrameError),
    Frame { ask: FrameAsk, picture: Result<PlayerPixels, PlayerFrameError> },
}

pub struct PlayerFrameReader {
    asks: Sender<FrameAsk>,
    news: Receiver<PlayerNews>,
}

enum OpenedFootage {
    Files(Vec<String>),
    Movie { path: PathBuf, backend: Box<dyn MediaBackend>, frame_count: i64 },
}

impl PlayerFrameReader {
    pub fn started(source: FootageSource) -> Result<Self, PlayerFrameError> {
        let (asks, asked) = channel();
        let (told, news) = channel();

        thread::Builder::new()
            .name(READER_THREAD_NAME.to_owned())
            .spawn(move || answered_asks(source, &asked, &told))?;

        Ok(Self { asks, news })
    }

    pub fn ask(&self, ask: FrameAsk) -> bool {
        self.asks.send(ask).is_ok()
    }

    pub fn next_news(&self) -> Option<PlayerNews> {
        self.news.try_recv().ok()
    }
}

fn answered_asks(source: FootageSource, asked: &Receiver<FrameAsk>, told: &Sender<PlayerNews>) {
    let footage = match OpenedFootage::of_source(source) {
        Ok(footage) => footage,
        Err(refusal) => {
            let _ = told.send(PlayerNews::Refused(refusal));

            return;
        }
    };

    if told.send(PlayerNews::Opened { frame_count: footage.frame_count() }).is_err() {
        return;
    }

    for ask in asked {
        if told.send(PlayerNews::Frame { ask, picture: footage.picture(ask) }).is_err() {
            return;
        }
    }
}

pub fn unbroken_files(files: Vec<String>, file_exists: impl Fn(&str) -> bool) -> Result<Vec<String>, PlayerFrameError> {
    let first = files.first().cloned().unwrap_or_default();
    let found: Vec<String> = files.into_iter().take_while(|path| file_exists(path)).collect();

    if found.is_empty() { Err(PlayerFrameError::NotFound(first)) } else { Ok(found) }
}

impl OpenedFootage {
    fn of_source(source: FootageSource) -> Result<Self, PlayerFrameError> {
        match source {
            FootageSource::Files(files) => unbroken_files(files, |path| Path::new(path).exists()).map(Self::Files),
            FootageSource::Movie { path, media } => {
                let backend = select_media_backend(&media.preferences, &media.current_registry());

                backend.availability()?;

                let frame_count = backend.probe(&path)?.duration_frames(0);

                if frame_count == 0 {
                    return Err(PlayerFrameError::NoPicture(path.to_string_lossy().into_owned()));
                }

                Ok(Self::Movie { path, backend, frame_count: frame_count as i64 })
            }
        }
    }

    fn frame_count(&self) -> i64 {
        match self {
            Self::Files(files) => files.len() as i64,
            Self::Movie { frame_count, .. } => *frame_count,
        }
    }

    fn picture(&self, ask: FrameAsk) -> Result<PlayerPixels, PlayerFrameError> {
        let index = ask.index.max(0) as u64;

        match self {
            Self::Files(files) => {
                let Some(path) = files.get(index as usize) else {
                    return Err(PlayerFrameError::NoPicture(index.to_string()));
                };

                file_picture(path, ask.flip)
            }
            Self::Movie { path, backend, .. } => {
                let decoded = backend.decode_frame(path, &FrameRequest::at_frame(index))?;

                Ok(turned(
                    PlayerPixels { width: decoded.width_px, height: decoded.height_px, rgba: decoded.to_rgba8() },
                    ask.flip,
                ))
            }
        }
    }
}

fn file_picture(path: &str, flip: AnimationPlayerFlip) -> Result<PlayerPixels, PlayerFrameError> {
    let (decoded, _) = read_image_file(Path::new(path))?;
    let encodes_linear = decoded.colour_space == SCENE_LINEAR_COLOUR_SPACE;
    let pixels = PlayerPixels {
        width: decoded.buffer.width,
        height: decoded.buffer.height,
        rgba: top_down_bytes(&decoded.buffer, encodes_linear),
    };

    Ok(turned(pixels, flip))
}

pub fn turned(pixels: PlayerPixels, flip: AnimationPlayerFlip) -> PlayerPixels {
    if flip == AnimationPlayerFlip::default() {
        return pixels;
    }

    let PlayerPixels { width, height, rgba } = pixels;
    let turned = flipped(&ImageBuffer::from_bytes(width, height, RGBA_PLANES, rgba), flip.horizontal, flip.vertical);
    let rgba = match &turned.pixels {
        ImagePixels::Bytes(bytes) => bytes.to_vec(),
        ImagePixels::Floats(_) => top_down_bytes(&turned, false),
    };

    PlayerPixels { width, height, rgba }
}
