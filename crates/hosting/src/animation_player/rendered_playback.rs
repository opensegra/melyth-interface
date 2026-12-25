use std::path::{Path, PathBuf};

use melyth_document_tools::action_values_requests::save_load_preferences::SaveLoadPreferences;
use melyth_engine::animation_player::animation_player_command::{
    AnimationPlayerCommand, AnimationPlayerLaunch, AnimationPlayerPreset, AnimationPlayerRequest,
};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::gizmo_core::session_error::session_error_core::SessionError;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_preset_core::rendered_animation::{RenderedAnimation, rendered_animation};
use melyth_video_editing_core::media_core::driver_registry::MediaSetup;

use crate::animation_player::player_frame_reader::FootageSource;

#[derive(Clone, Debug, PartialEq)]
pub struct PlayerFootage {
    pub source: FootageSource,
    pub frame_step: i64,
    pub frames_per_second: f64,
}

pub struct RenderedPlayback {
    pub animation: RenderedAnimation,
    pub preset: AnimationPlayerPreset,
    pub custom_player: PathBuf,
    pub media: MediaSetup,
}

impl RenderedPlayback {
    pub fn of_engine(engine: &EngineSnapshot, home: Option<&Path>) -> Result<Self, SessionError> {
        let preferences = SaveLoadPreferences::stored(&engine.animation_area().defaults);

        Ok(Self {
            animation: rendered_animation(engine)?,
            preset: AnimationPlayerPreset::from_raw_value(&preferences.animation_player_preset_name)
                .unwrap_or(AnimationPlayerPreset::InternalPlayer),
            custom_player: preferences.animation_player_path(home),
            media: engine.services().media.clone(),
        })
    }

    pub fn plays_here(&self) -> bool {
        self.preset == AnimationPlayerPreset::InternalPlayer
    }

    fn names_every_frame(&self) -> bool {
        !self.animation.is_movie
            && matches!(
                self.preset,
                AnimationPlayerPreset::FrameCycler | AnimationPlayerPreset::Rv | AnimationPlayerPreset::Mplayer
            )
    }

    fn first_file(&self) -> &str {
        match self.animation.frames.first() {
            Some(first) if self.plays_here() => first,
            _ => &self.animation.path,
        }
    }

    pub fn missing_file(&self, file_exists: impl Fn(&str) -> bool) -> Option<&str> {
        let first = self.first_file();

        (!self.names_every_frame() && !file_exists(first)).then_some(first)
    }

    pub fn footage(&self) -> PlayerFootage {
        let animation = &self.animation;
        let source = if animation.is_movie {
            FootageSource::Movie { path: PathBuf::from(&animation.path), media: Box::new(self.media.clone()) }
        } else {
            FootageSource::Files(animation.frames.clone())
        };

        PlayerFootage {
            source,
            frame_step: i64::from(animation.frame_step),
            frames_per_second: animation.frames_per_second(),
        }
    }

    pub fn launch(&self, file_exists: impl Fn(&str) -> bool) -> AnimationPlayerLaunch {
        let animation = &self.animation;
        let request = AnimationPlayerRequest {
            file: animation.path.clone(),
            hashed_file: animation.hashed_path.clone(),
            is_movie: animation.is_movie,
            frame_range: i64::from(animation.frame_start)..=i64::from(animation.frame_end),
            scene_range: i64::from(animation.scene_frame_start)..=i64::from(animation.scene_frame_end),
            frame_current: i64::from(animation.frame_current),
            fps: i64::from(animation.fps),
            frames_per_second: animation.frames_per_second(),
            uses_preview_range: animation.uses_preview_range,
        };

        AnimationPlayerCommand::command(self.preset, &self.custom_player.to_string_lossy(), &request, file_exists)
    }
}
