use std::time::Instant;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_table;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::arrives_tooltip;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use crate::window_bars::status_bar_snapshot::RunningJob;
use crate::window_bars::window_bar_icons::{
    CANCEL_JOB_ICON, COMPOSITING_JOB_ICON, IMAGE_BAKE_JOB_ICON, PHYSICS_BAKE_JOB_ICON, RENDER_JOB_ICON,
};
use melyth_action_values::document::running_work_ids::{JobId, JobKind};

const WIDGET_UNIT_POINTS: f32 = 20.0;
const TEXT_POINTS: f32 = 11.0;
const JOB_GAP_POINTS: f32 = 6.0;
const JOB_TITLE_PADDING_POINTS: f32 = 1.5 * WIDGET_UNIT_POINTS;
const PROGRESS_WIDTH_POINTS: f32 = 6.0 * WIDGET_UNIT_POINTS;
const CANCEL_BUTTON_SIDE_POINTS: f32 = 18.0;
const SECONDS_PER_HOUR: i64 = 3600;
const SECONDS_PER_MINUTE: i64 = 60;
const JOB_CELLS_FORM: &str = include_str!("../../data/interface/forms/running_job_cells.tsv");

pub const CANCEL_TOOLTIP: &str = "Stop this job";
pub const SHOW_RENDER_TITLE: &str = "Show the render window";
pub const SHOW_RENDER_ARRIVES: &str = "#2759";
pub const STOPPING_TITLE: &str = "Canceling...";
pub const UNKNOWN_REMAINING: &str = "Unknown";

pub fn job_kind_icon(kind: JobKind) -> Option<&'static str> {
    match kind {
        JobKind::Render => Some(RENDER_JOB_ICON),
        JobKind::Compositing => Some(COMPOSITING_JOB_ICON),
        JobKind::ImageBake => Some(IMAGE_BAKE_JOB_ICON),
        JobKind::PhysicsBake => Some(PHYSICS_BAKE_JOB_ICON),
        JobKind::Other => None,
    }
}

pub fn simple_timecode(time_seconds: f64) -> String {
    let whole_seconds = time_seconds as i64;
    let hours = whole_seconds / SECONDS_PER_HOUR;
    let minutes = (whole_seconds / SECONDS_PER_MINUTE) % SECONDS_PER_MINUTE;
    let seconds = whole_seconds % SECONDS_PER_MINUTE;
    let hundredths = ((time_seconds % 1.0) * 100.0) as i64;

    if hours != 0 {
        return format!("{hours:02}:{minutes:02}:{seconds:02}.{hundredths:02}");
    }

    format!("{minutes:02}:{seconds:02}.{hundredths:02}")
}

pub fn progress_tooltip(fraction_done: f32, elapsed_seconds: f64) -> String {
    let remaining = if fraction_done > 0.0 {
        simple_timecode(elapsed_seconds / f64::from(fraction_done) - elapsed_seconds)
    } else {
        UNKNOWN_REMAINING.to_owned()
    };

    format!("Time Remaining: {remaining}\nTime Elapsed: {}", simple_timecode(elapsed_seconds))
}

pub fn job_title(job: &RunningJob) -> &str {
    if job.stopping {
        return STOPPING_TITLE;
    }

    &job.title
}

#[derive(Clone, Debug, PartialEq)]
pub struct PlacedJobRow {
    pub row: PanelRow,
    pub left_points: f32,
    pub width_points: f32,
    pub square: bool,
}

pub fn running_job_width_points(rows: &[PlacedJobRow]) -> f32 {
    rows.last().map_or(0.0, |last| last.left_points + last.width_points)
}

fn job_values(job: &RunningJob, label_icon: Option<&str>) -> AppWindowSnapshot {
    let fraction = job.fraction_done();
    let elapsed_seconds = Instant::now().saturating_duration_since(job.started).as_secs_f64();
    let others = if job.others_running > 0 { format!("+{}", job.others_running) } else { String::new() };
    let mut shown = AppWindowSnapshot::default()
        .with_text("job.title", job_title(job))
        .with_text("job.label_icon", label_icon.unwrap_or_default())
        .with_text("job.kind_icon", job_kind_icon(job.kind).unwrap_or_default())
        .with_text("job.cancel_icon", CANCEL_JOB_ICON)
        .with_text("job.progress_tooltip", &progress_tooltip(fraction, elapsed_seconds))
        .with_text("job.percent", &format!("{}%", (fraction * 100.0) as i64))
        .with_text("job.fraction", &fraction.to_string())
        .with_text("job.others", &others)
        .with_text("job.show_render_tooltip", &arrives_tooltip(SHOW_RENDER_TITLE, SHOW_RENDER_ARRIVES))
        .with_value("job.stopping", ShownValue::Flag(job.stopping))
        .with_value("job.show_render_performed", ShownValue::Flag(false))
        .with_value(
            "job.shows_render_icon",
            ShownValue::Flag(job.shows_render_view && job_kind_icon(job.kind).is_some()),
        );

    shown.looks.insert("job.look".to_owned(), RowLook::PLAIN.flat());
    shown.operations.insert("job.show_render".to_owned(), PressedOperation::Arriving { issue: SHOW_RENDER_ARRIVES.to_owned(), label: SHOW_RENDER_TITLE.to_owned() });
    shown.operations.insert("job.cancel".to_owned(), PressedOperation::CancelJob { job: JobId(job.id) });

    shown
}

pub fn running_job_rows(job: &RunningJob, measure: &mut TextMeasure) -> Vec<PlacedJobRow> {
    let label_icon = if job.shows_render_view { None } else { job_kind_icon(job.kind) };
    let values = job_values(job, label_icon);
    let cells = form_of_table(JOB_CELLS_FORM, &values);
    let mut rows = Vec::new();
    let mut x = 0.0;

    for panel in cells.panels.iter() {
        let Some(row) = panel.body.first() else { continue };

        let (width_points, square, gap_after) = match panel.id.as_str() {
            "job.show_render" => (WIDGET_UNIT_POINTS, true, 0.0),
            "job.title" => {
                let title_width = measure.measure_width_points(job_title(job), TEXT_POINTS).ceil();

                (
                    title_width + JOB_TITLE_PADDING_POINTS + label_icon.map_or(0.0, |_| WIDGET_UNIT_POINTS),
                    false,
                    JOB_GAP_POINTS,
                )
            }
            "job.progress" => (PROGRESS_WIDTH_POINTS, false, JOB_GAP_POINTS),
            "job.others" => {
                (measure.measure_width_points(values.text("job.others"), TEXT_POINTS).ceil(), false, JOB_GAP_POINTS)
            }
            _ => (CANCEL_BUTTON_SIDE_POINTS, true, 0.0),
        };

        rows.push(PlacedJobRow { row: row.clone(), left_points: x, width_points, square });
        x += width_points + gap_after;
    }

    rows
}
