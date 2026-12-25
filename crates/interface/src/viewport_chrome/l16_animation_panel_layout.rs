use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_screen_values::effort_dial::EffortDial;
use melyth_engine_session::l16_tool_reads::{AnimationRowKind, AnimationRowView};
use melyth_screen_values::l16_ui_tools::L16ViewportToolsViewState;

use crate::layout::layout_leaf::LeafNeighbours;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::info_shadow;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::viewport_chrome::l16_animation_action_rows::l16_animation_action_panel;

const ROW_HEIGHT_POINTS: f32 = 22.0;
const PANEL_MARGIN_POINTS: f32 = 8.0;
const ROW_PADDING_POINTS: f32 = 16.0;
const MINIMUM_PANEL_WIDTH_POINTS: f32 = 260.0;
const HEADER_COLOUR: Rgba = Rgba { red: 0.9, green: 0.92, blue: 0.98, alpha: 1.0 };
const BLOCK_COLOUR: Rgba = Rgba { red: 0.62, green: 0.82, blue: 0.98, alpha: 1.0 };
const PROBLEM_COLOUR: Rgba = Rgba { red: 0.98, green: 0.45, blue: 0.35, alpha: 1.0 };
const CHECK_LABEL: &str = "Check Motion";
const FIX_LABEL: &str = "Fix Findings";

pub fn animation_row_text_of(row: &AnimationRowView) -> String {
    format!("Frame {}: {}", row.frame, row.label)
}

pub fn animation_problem_count_of(tools: &L16ViewportToolsViewState) -> usize {
    tools.animation_rows.iter().filter(|row| row.kind == AnimationRowKind::Problem).count()
}

pub fn animation_panel_header_of(tools: &L16ViewportToolsViewState) -> String {
    let blocks = tools.animation_rows.iter().filter(|row| row.kind == AnimationRowKind::Block).count();

    format!("Animation: {blocks} block marks, {} problems", animation_problem_count_of(tools))
}

pub fn animation_panel_buttons_of(tools: &L16ViewportToolsViewState) -> Vec<(&'static str, ChromeCommand)> {
    let mut buttons = vec![(CHECK_LABEL, ChromeCommand::RunAnimationPanelCheck)];

    if animation_problem_count_of(tools) > 0 {
        buttons.push((FIX_LABEL, ChromeCommand::FixAnimationPanelFindings));
    }

    buttons
}

pub fn effort_dial_rows_of(tools: &L16ViewportToolsViewState) -> Vec<[(&'static str, ChromeCommand); 2]> {
    if tools.effort_action_name.is_none() {
        return Vec::new();
    }

    EffortDial::ALL
        .into_iter()
        .map(|dial| {
            let (lower, higher) = dial.step_labels();

            [(lower, ChromeCommand::StepEffortDial { dial, up: false }), (higher, ChromeCommand::StepEffortDial { dial, up: true })]
        })
        .collect()
}

fn place_button_row(canvas: &mut ChromeCanvas<'_>, buttons: Vec<(&'static str, ChromeCommand)>, x: f32, y: f32) {
    let button_count = buttons.len();
    let mut button_x = x;

    for (index, (label, command)) in buttons.into_iter().enumerate() {
        let button_width = canvas.measure_text(label).ceil() + ROW_PADDING_POINTS;

        let rect = PointRect::new(button_x, y, button_width, ROW_HEIGHT_POINTS);

        canvas.place_button(ChromeButton::new(command.into(), label, None), rect, LeafNeighbours::in_row(index, button_count));

        button_x += button_width;
    }
}

pub fn lay_out_animation_panel(canvas: &mut ChromeCanvas<'_>, tools: &L16ViewportToolsViewState, area: PointRect) {
    if !tools.animation_panel_open {
        return;
    }

    let header = animation_panel_header_of(tools);
    let mut widest_text = canvas.measure_text(&header);

    for row in &tools.animation_rows {
        widest_text = widest_text.max(canvas.measure_text(&animation_row_text_of(row)));
    }

    let width = (widest_text.ceil() + ROW_PADDING_POINTS).max(MINIMUM_PANEL_WIDTH_POINTS);
    let x = (area.max_x() - width - PANEL_MARGIN_POINTS).max(area.x);
    let mut y = area.y + PANEL_MARGIN_POINTS;
    let header_rect = PointRect::new(x, y, width, ROW_HEIGHT_POINTS);

    canvas.push_text(&header, header_rect.x + 1.0, PointRect::new(header_rect.x, header_rect.y + 1.0, width, ROW_HEIGHT_POINTS), info_shadow());
    canvas.push_text(&header, header_rect.x, header_rect, HEADER_COLOUR);

    y += ROW_HEIGHT_POINTS;

    for row in &tools.animation_rows {
        let colour = if row.kind == AnimationRowKind::Problem { PROBLEM_COLOUR } else { BLOCK_COLOUR };
        let text = animation_row_text_of(row);

        canvas.push_text(&text, x, PointRect::new(x, y, width, ROW_HEIGHT_POINTS), colour);

        y += ROW_HEIGHT_POINTS;
    }

    y += PANEL_MARGIN_POINTS;
    place_button_row(canvas, animation_panel_buttons_of(tools), x, y);

    for effort_row in effort_dial_rows_of(tools) {
        y += ROW_HEIGHT_POINTS;
        place_button_row(canvas, effort_row.to_vec(), x, y);
    }

    let action_rows = l16_animation_action_panel(tools).body;
    let action_row_count = action_rows.len();

    y += PANEL_MARGIN_POINTS;

    for (index, action_row) in action_rows.iter().enumerate() {
        y += ROW_HEIGHT_POINTS;
        canvas.place_row(action_row, PointRect::new(x, y, width, ROW_HEIGHT_POINTS), LeafNeighbours::in_column(index, action_row_count));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(kind: AnimationRowKind, label: &str, frame: i32) -> AnimationRowView {
        AnimationRowView { kind, label: label.to_owned(), frame }
    }

    fn tools_with(rows: Vec<AnimationRowView>) -> L16ViewportToolsViewState {
        L16ViewportToolsViewState { animation_panel_open: true, animation_rows: rows, ..L16ViewportToolsViewState::default() }
    }

    #[test]
    fn with_no_problems_only_the_check_button_is_offered() {
        let buttons = animation_panel_buttons_of(&tools_with(vec![row(AnimationRowKind::Block, "Walk start", 1)]));

        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].1, ChromeCommand::RunAnimationPanelCheck);
    }

    #[test]
    fn a_problem_adds_the_one_click_fix() {
        let buttons = animation_panel_buttons_of(&tools_with(vec![row(AnimationRowKind::Problem, "foot slides", 9)]));

        assert_eq!(buttons.len(), 2);
        assert_eq!(buttons[1].1, ChromeCommand::FixAnimationPanelFindings);
    }

    #[test]
    fn the_effort_dials_are_offered_only_when_the_active_object_has_an_action() {
        assert!(effort_dial_rows_of(&tools_with(Vec::new())).is_empty());

        let tools = L16ViewportToolsViewState { effort_action_name: Some("Reach".to_owned()), ..tools_with(Vec::new()) };
        let rows = effort_dial_rows_of(&tools);

        assert_eq!(rows.len(), EffortDial::ALL.len());
        assert_eq!(rows[0][1], ("Stronger", ChromeCommand::StepEffortDial { dial: EffortDial::Weight, up: true }));
        assert_eq!(rows[5][0].0, "Sinking");
    }

    #[test]
    fn the_header_counts_block_marks_and_problems() {
        let tools = tools_with(vec![
            row(AnimationRowKind::Block, "Walk start", 1),
            row(AnimationRowKind::Block, "Walk end", 49),
            row(AnimationRowKind::Problem, "foot slides", 9),
        ]);

        assert_eq!(animation_panel_header_of(&tools), "Animation: 2 block marks, 1 problems");
        assert_eq!(animation_row_text_of(&tools.animation_rows[2]), "Frame 9: foot slides");
    }
}
