use melyth_interface_draw::point_rect::PointRect;
use melyth_screen_values::l16_ui_tools::{L16ViewportToolsViewState, ReferenceGuide};

use crate::layout::layout_leaf::LeafNeighbours;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::view_state::l16_guided_workflow::{GuidedWorkflowBarState, GuidedWorkflowStep};
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::l16_form_command::L16FormCommand;

const STRIP_HEIGHT_POINTS: f32 = 22.0;
const STRIP_MARGIN_POINTS: f32 = 8.0;
const BUTTON_PADDING_POINTS: f32 = 16.0;

fn guide_bar(guide: &ReferenceGuide) -> GuidedWorkflowBarState {
    GuidedWorkflowBarState::evaluate(
        guide.photos, if guide.has_front_and_side { guide.photos } else { 0 },
        guide.aligned, usize::from(guide.missing_outline.is_none()), guide.checked, guide.exported, guide.dismissed,
    )
}

fn guide_button(guide: &ReferenceGuide) -> (String, L16FormCommand) {
    let bar = guide_bar(guide);
    let (label, form) = match bar.current_step {
        GuidedWorkflowStep::ImportPhotos => ("Import front and side pictures", L16FormCommand::ImportReferences),
        GuidedWorkflowStep::MarkViews => ("Add the missing front or side view", L16FormCommand::ImportReferences),
        GuidedWorkflowStep::AutoAlign => ("Auto Align", L16FormCommand::AlignReferences),
        GuidedWorkflowStep::AutoOutline => match (guide.trace_part, guide.missing_outline) {
            (Some(part), Some(reference)) => ("Auto Outline", L16FormCommand::TraceReference { part, reference }),
            _ => ("Add a part to trace", L16FormCommand::StartTrace),
        },
        GuidedWorkflowStep::CheckViews => ("Compare outlines", L16FormCommand::CaptureBoard),
        GuidedWorkflowStep::Export => ("Export OBJ", L16FormCommand::ExportModel),
    };

    (format!("{} · {label}", bar.progress_label()), form)
}

fn guide_buttons(guide: &ReferenceGuide) -> Vec<(String, L16FormCommand)> {
    if guide.dismissed {
        return vec![("Show Guide".to_owned(), L16FormCommand::DismissGuide { dismissed: false })];
    }

    if !guide_bar(guide).visible {
        return Vec::new();
    }

    let mut buttons = vec![guide_button(guide)];
    let unbuilt = !guide.aligned || guide.trace_part.is_none() || guide.missing_outline.is_some();

    if guide.has_front_and_side && unbuilt {
        buttons.push(("Build from Photos".to_owned(), L16FormCommand::BuildFromPhotos));
    }

    buttons.push(("Dismiss".to_owned(), L16FormCommand::DismissGuide { dismissed: true }));

    buttons
}

pub fn lay_out_guide_strip(canvas: &mut ChromeCanvas<'_>, tools: &L16ViewportToolsViewState, area: PointRect) {
    let Some(guide) = &tools.guide else { return };

    let buttons = guide_buttons(guide);

    let mut left = area.x + STRIP_MARGIN_POINTS;
    let count = buttons.len();

    for (index, (label, form)) in buttons.into_iter().enumerate() {
        let width = canvas.measure_text(&label).ceil() + BUTTON_PADDING_POINTS;
        let rect = PointRect::new(left, area.y + STRIP_MARGIN_POINTS, width, STRIP_HEIGHT_POINTS);

        canvas.place_button(ChromeButton::new(ChromeCommand::RunL16Form { form }.into(), &label, None),
            rect,
            LeafNeighbours::in_row(index, count),
        );
        left += width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_guide_traces_only_the_missing_view_before_comparison() {
        let mut guide = ReferenceGuide {
            photos: 2, has_front_and_side: true, aligned: true, trace_part: Some(7), missing_outline: Some(3), ..Default::default()
        };

        assert_eq!(guide_button(&guide).1, L16FormCommand::TraceReference { part: 7, reference: 3 });
        guide.missing_outline = None;
        assert_eq!(guide_button(&guide).1, L16FormCommand::CaptureBoard);
        guide.checked = true;
        assert_eq!(guide_button(&guide).1, L16FormCommand::ExportModel);
    }

    #[test]
    fn a_front_and_side_pair_offers_build_from_photos_until_every_view_is_traced() {
        let mut guide = ReferenceGuide { photos: 2, has_front_and_side: true, ..Default::default() };
        let forms = |guide: &ReferenceGuide| -> Vec<L16FormCommand> {
            guide_buttons(guide).into_iter().map(|(_, form)| form).collect()
        };

        assert!(forms(&guide).contains(&L16FormCommand::BuildFromPhotos));

        guide.aligned = true;
        guide.trace_part = Some(7);

        assert!(!forms(&guide).contains(&L16FormCommand::BuildFromPhotos), "built: the bar moves on to checking");

        guide.has_front_and_side = false;
        guide.aligned = false;

        assert!(!forms(&guide).contains(&L16FormCommand::BuildFromPhotos), "one picture cannot be built from");
    }

    #[test]
    fn the_guide_hides_once_the_model_is_exported() {
        let mut guide = ReferenceGuide {
            photos: 2, has_front_and_side: true, aligned: true, trace_part: Some(7), checked: true, ..Default::default()
        };

        assert_eq!(guide_buttons(&guide)[0].1, L16FormCommand::ExportModel);

        guide.exported = true;

        assert!(guide_buttons(&guide).is_empty(), "every step is done");
    }
}
