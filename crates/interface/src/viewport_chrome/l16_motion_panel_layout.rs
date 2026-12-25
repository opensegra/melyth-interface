use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_screen_values::l16_ui_tools::L16ViewportToolsViewState;
use melyth_engine_session::l16_tool_reads::MotionClipRowView;

use crate::layout::layout_leaf::LeafNeighbours;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::info_shadow;
use crate::viewport_chrome::chrome_command::ChromeCommand;

const ROW_HEIGHT_POINTS: f32 = 22.0;
const PANEL_MARGIN_POINTS: f32 = 8.0;
const ROW_PADDING_POINTS: f32 = 16.0;
const MINIMUM_PANEL_WIDTH_POINTS: f32 = 280.0;
const HEADER_COLOUR: Rgba = Rgba { red: 0.9, green: 0.92, blue: 0.98, alpha: 1.0 };
const SELECTED_MARK: &str = "> ";
const UNSOURCED: &str = "no source";
const IMPORT_LABEL: &str = "Import BVH";
const APPLY_LABEL: &str = "Apply";
const REMOVE_LABEL: &str = "Remove";

pub fn motion_clip_label_of(clip: &MotionClipRowView, selected: bool) -> String {
    let source = if clip.source.trim().is_empty() { UNSOURCED } else { clip.source.as_str() };
    let mark = if selected { SELECTED_MARK } else { "" };

    format!("{mark}{} - {} frames - {source} - licence: {}", clip.name, clip.frame_count, clip.licence)
}

pub fn motion_panel_header_of(tools: &L16ViewportToolsViewState) -> String {
    format!("Motion Library ({} clips)", tools.motion_clips.len())
}

pub fn motion_panel_clip_rows_of(tools: &L16ViewportToolsViewState) -> Vec<(String, ChromeCommand)> {
    tools
        .motion_clips
        .iter()
        .map(|clip| {
            let selected = tools.motion_selected_clip.as_deref() == Some(clip.name.as_str());

            (motion_clip_label_of(clip, selected), ChromeCommand::SelectMotionClip { name: clip.name.clone() })
        })
        .collect()
}

pub fn motion_panel_buttons_of(tools: &L16ViewportToolsViewState) -> Vec<(&'static str, ChromeCommand)> {
    let mut buttons = vec![(IMPORT_LABEL, ChromeCommand::ImportMotionClip)];
    let selected = tools
        .motion_selected_clip
        .as_deref()
        .is_some_and(|name| tools.motion_clips.iter().any(|clip| clip.name == name));

    if selected {
        buttons.push((APPLY_LABEL, ChromeCommand::ApplyMotionClip));
        buttons.push((REMOVE_LABEL, ChromeCommand::RemoveMotionClip));
    }

    buttons
}

pub fn lay_out_motion_library(canvas: &mut ChromeCanvas<'_>, tools: &L16ViewportToolsViewState, area: PointRect) {
    if !tools.motion_library_open {
        return;
    }

    let header = motion_panel_header_of(tools);
    let clip_rows = motion_panel_clip_rows_of(tools);
    let mut widest_text = canvas.measure_text(&header);

    for (label, _) in &clip_rows {
        widest_text = widest_text.max(canvas.measure_text(label));
    }

    let width = (widest_text.ceil() + ROW_PADDING_POINTS).max(MINIMUM_PANEL_WIDTH_POINTS);
    let x = area.x + PANEL_MARGIN_POINTS;
    let mut y = area.y + PANEL_MARGIN_POINTS;
    let header_rect = PointRect::new(x, y, width, ROW_HEIGHT_POINTS);

    canvas.push_text(&header, header_rect.x + 1.0, PointRect::new(header_rect.x, header_rect.y + 1.0, width, ROW_HEIGHT_POINTS), info_shadow());
    canvas.push_text(&header, header_rect.x, header_rect, HEADER_COLOUR);

    y += ROW_HEIGHT_POINTS;

    let row_count = clip_rows.len();

    for (index, (label, command)) in clip_rows.into_iter().enumerate() {
        let neighbours = LeafNeighbours { left: false, right: false, above: index > 0, below: index + 1 < row_count };

        canvas.place_button(ChromeButton::new(command.into(), &label, None), PointRect::new(x, y, width, ROW_HEIGHT_POINTS), neighbours);

        y += ROW_HEIGHT_POINTS;
    }

    let buttons = motion_panel_buttons_of(tools);
    let button_count = buttons.len();
    let mut button_x = x;

    for (index, (label, command)) in buttons.into_iter().enumerate() {
        let button_width = canvas.measure_text(label).ceil() + ROW_PADDING_POINTS;

        canvas.place_button(ChromeButton::new(command.into(), label, None),
            PointRect::new(button_x, y + PANEL_MARGIN_POINTS, button_width, ROW_HEIGHT_POINTS),
            LeafNeighbours::in_row(index, button_count),
        );

        button_x += button_width;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn clip(name: &str) -> MotionClipRowView {
        MotionClipRowView { name: name.to_owned(), frame_count: 30, source: String::new(), licence: "pending".to_owned() }
    }

    fn tools_with(names: &[&str], selected: Option<&str>) -> L16ViewportToolsViewState {
        L16ViewportToolsViewState {
            motion_library_open: true,
            motion_clips: names.iter().map(|name| clip(name)).collect(),
            motion_selected_clip: selected.map(str::to_owned),
            ..L16ViewportToolsViewState::default()
        }
    }

    #[test]
    fn a_clip_row_shows_its_source_and_a_pending_licence() {
        assert_eq!(motion_clip_label_of(&clip("walk"), false), "walk - 30 frames - no source - licence: pending");
        assert!(motion_clip_label_of(&clip("walk"), true).starts_with("> walk"));
    }

    #[test]
    fn with_no_selection_only_import_is_offered() {
        let buttons = motion_panel_buttons_of(&tools_with(&["walk"], None));

        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].1, ChromeCommand::ImportMotionClip);
    }

    #[test]
    fn a_selected_clip_offers_apply_and_remove() {
        let buttons = motion_panel_buttons_of(&tools_with(&["walk"], Some("walk")));
        let commands: Vec<&ChromeCommand> = buttons.iter().map(|(_, command)| command).collect();

        assert!(commands.contains(&&ChromeCommand::ApplyMotionClip));
        assert!(commands.contains(&&ChromeCommand::RemoveMotionClip));
    }

    #[test]
    fn a_selection_naming_a_removed_clip_offers_nothing_to_apply() {
        assert_eq!(motion_panel_buttons_of(&tools_with(&["walk"], Some("gone"))).len(), 1);
    }

    #[test]
    fn every_clip_gets_a_select_row_and_the_header_counts_them() {
        let tools = tools_with(&["walk", "run"], None);

        assert_eq!(motion_panel_header_of(&tools), "Motion Library (2 clips)");
        assert_eq!(motion_panel_clip_rows_of(&tools)[1].1, ChromeCommand::SelectMotionClip { name: "run".to_owned() });
    }
}
