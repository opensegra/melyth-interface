use super::*;
use melyth_actions::actions_animation::AnimationAction;
use melyth_interface::app_windows::system_report_words::redraw_timer_report;
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::text_editors::info_log::InfoReportKind;
use melyth_screen::screen_layout::redraw_timer_kind::RedrawTimerKind;

const ITERATIONS: u32 = 10;
const MILLISECONDS_PER_SECOND: f64 = 1000.0;

impl InterfaceSession {
    pub(super) fn ran_redraw_timer(&mut self, operation: &PressedOperation) -> Option<bool> {
        let PressedOperation::Operator { operator: OperatorId::WM_REDRAW_TIMER, choice } = operation else {
            return None;
        };

        let kind = match choice.is_empty() {
            true => RedrawTimerKind::Draw,
            false => RedrawTimerKind::of_word(&choice.text())?,
        };
        let shown_frame = self.shown_frame();
        let began = Instant::now();
        let finished = (0..ITERATIONS).take_while(|step| self.timed_step(kind, *step, shown_frame)).count() as u32;
        let total_milliseconds = began.elapsed().as_secs_f64() * MILLISECONDS_PER_SECOND;

        if matches!(kind, RedrawTimerKind::AnimationStep | RedrawTimerKind::AnimationPlay) {
            self.changed_frame(shown_frame);
            self.refreshed_areas();
        }

        if finished == 0 {
            return Some(false);
        }

        let report = redraw_timer_report(kind.title(), finished, total_milliseconds);

        self.entry.hosts.info_log.record(InfoReportKind::Warning, &report);
        self.refreshed_areas();

        Some(true)
    }

    fn timed_step(&mut self, kind: RedrawTimerKind, step: u32, shown_frame: i32) -> bool {
        match kind {
            RedrawTimerKind::Draw | RedrawTimerKind::DrawSwap => self.repainted_operator_area(),
            RedrawTimerKind::DrawWindow | RedrawTimerKind::DrawWindowSwap => {
                self.repaint_every_region();

                self.painted().is_ok()
            }
            RedrawTimerKind::AnimationStep => self.changed_frame(shown_frame + i32::from(step % 2 == 0)),
            RedrawTimerKind::AnimationPlay => self.played_once(),
            RedrawTimerKind::Undo => {
                self.run_operator(&PressedOperation::of_operator(OperatorId::ED_UNDO))
                    && self.run_operator(&PressedOperation::of_operator(OperatorId::ED_REDO))
            }
        }
    }

    fn repainted_operator_area(&mut self) -> bool {
        let area = operator_area_of_screen(&self.entry.screen).and_then(|area| self.entry.screen.area_mut(area));
        let Some(area) = area else { return false };

        area.region_mut().forget_painting();

        self.painted().is_ok()
    }

    fn played_once(&mut self) -> bool {
        let snapshot = self.melyth.engine.published_snapshot();
        let Some(range) = snapshot.scene_timing().map(|timing| match timing.use_preview_range {
            true => timing.preview_start..=timing.preview_end,
            false => timing.frame_start..=timing.frame_end,
        }) else {
            return false;
        };

        drop(snapshot);

        for frame in range {
            if !self.changed_frame(frame) {
                return false;
            }

            self.refreshed_areas();

            if self.painted().is_err() {
                return false;
            }
        }

        true
    }

    fn shown_frame(&mut self) -> i32 {
        self.melyth.engine.published_snapshot().scene_timing().map_or(1, |timing| timing.frame_current)
    }

    fn changed_frame(&mut self, frame: i32) -> bool {
        let changed =
            self.melyth.engine.apply_action(AnimationAction::ChangeFrame { frame: frame as f32 }.into()).is_ok();

        if changed {
            self.melyth.note_unpublished_change();
        }

        changed
    }
}
