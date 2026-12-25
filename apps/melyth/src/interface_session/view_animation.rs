use super::*;
use std::path::Path;
use std::process::Command;

use melyth_engine::animation_player::animation_player_command::AnimationPlayerLaunch;
use melyth_hosting::animation_player::rendered_playback::{PlayerFootage, RenderedPlayback};
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_interface::view_state::melyth_screen_hosts::home_directory;

const COLOUR_CONFIGURATION_VARIABLE: &str = "OCIO";

fn file_exists(path: &str) -> bool {
    Path::new(path).exists()
}

fn started_player(launch: &AnimationPlayerLaunch) -> std::io::Result<()> {
    let Some((program, arguments)) = launch.arguments.split_first() else { return Ok(()) };

    let mut command = Command::new(program);

    command.args(arguments);

    if launch.drops_colour_configuration {
        command.env_remove(COLOUR_CONFIGURATION_VARIABLE);
    }

    let mut player = command.spawn()?;

    std::thread::Builder::new().name("external animation player".to_owned()).spawn(move || player.wait())?;

    Ok(())
}

impl InterfaceSession {
    pub fn take_player_request(&mut self) -> Option<PlayerFootage> {
        self.child_windows.player_wanted.take()
    }

    pub(super) fn ran_view_animation(&mut self, operation: &PressedOperation) -> Option<bool> {
        (operation.operator()? == OperatorId::RENDER_PLAY_RENDERED_ANIM).then(|| self.viewed_animation())
    }

    fn viewed_animation(&mut self) -> bool {
        let home = home_directory();
        let playback =
            match RenderedPlayback::of_engine(&self.melyth.engine.published_snapshot(), Some(Path::new(&home))) {
                Ok(playback) => playback,
                Err(refusal) => return self.reported_playback(InfoReportKind::Error, &refusal.to_string()),
            };
        let missing = playback.missing_file(file_exists).map(|path| format!("File '{path}' not found"));

        if let Some(report) = &missing {
            self.reported_playback(InfoReportKind::Warning, report);
        }

        if playback.plays_here() {
            self.child_windows.player_wanted = missing.is_none().then(|| playback.footage());

            return true;
        }

        let launch = playback.launch(file_exists);

        if let Err(refusal) = started_player(&launch) {
            let command = launch.arguments.join(" ");
            let report = format!("Couldn't run external animation player with command '{command}': {refusal}");

            self.reported_playback(InfoReportKind::Error, &report);
        }

        true
    }

    fn reported_playback(&mut self, kind: InfoReportKind, report: &str) -> bool {
        self.entry.hosts.info_log.record(kind, report);
        self.refreshed_areas();

        true
    }
}
