use melyth_action_values::document::sewing_pattern::{GarmentSide, PatternPiece, PieceEdge};
use melyth_interface_draw::draw_list::{DrawItem, LineSegment};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_screen_values::l16_ui_tools::{L16ViewportTool, L16ViewportToolsViewState};
use melyth_screen_values::pattern_editor_view::pattern_point_of_metres;

use crate::hit_path::hit_list::WidgetKind;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::viewport_chrome::chrome_canvas::{ButtonSpec, ChromeCanvas};
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeDragKind};
use crate::viewport_chrome::l16_form_command::L16FormCommand;

pub const STROKE_TOOLS: [(L16ViewportTool, &str); 6] = [
    (L16ViewportTool::MotionDoodle, "Doodle Motion"),
    (L16ViewportTool::SewingPattern2d, "Pattern Editor"),
    (L16ViewportTool::PlushSketch, "Sketch Plush"),
    (L16ViewportTool::LineOfActionPose, "Line of Action"),
    (L16ViewportTool::SpatialPuppet, "Puppet"),
    (L16ViewportTool::PropSupportCarry, "Place Props"),
];

const STROKE_PAD_CONTROL_ID: &str = "l16.tool_stroke.pad";
const STROKE_PAD_TOOLTIP: &str = "Drag to draw a stroke with the chosen tool";
const PAD_INSET_POINTS: f32 = 40.0;
const ROW_HEIGHT_POINTS: f32 = 22.0;
const ROW_PADDING_POINTS: f32 = 16.0;
const STROKE_WIDTH_POINTS: f32 = 2.0;
const OUTLINE_WIDTH_POINTS: f32 = 1.5;
const SEAM_WIDTH_POINTS: f32 = 1.0;
const PENDING_WIDTH_POINTS: f32 = 3.0;
const STROKE_COLOUR: Rgba = Rgba { red: 0.98, green: 0.85, blue: 0.3, alpha: 0.95 };
const FRONT_COLOUR: Rgba = Rgba { red: 0.45, green: 0.78, blue: 0.98, alpha: 0.95 };
const BACK_COLOUR: Rgba = Rgba { red: 0.92, green: 0.55, blue: 0.85, alpha: 0.95 };
const SEAM_COLOUR: Rgba = Rgba { red: 0.98, green: 0.98, blue: 0.98, alpha: 0.8 };
const PENDING_COLOUR: Rgba = Rgba { red: 0.98, green: 0.45, blue: 0.35, alpha: 1.0 };

pub fn is_stroke_tool(tool: L16ViewportTool) -> bool {
    STROKE_TOOLS.iter().any(|(stroke_tool, _)| *stroke_tool == tool)
}

pub fn stroke_tool_select_buttons_of(tools: &L16ViewportToolsViewState) -> Vec<(&'static str, ChromeCommand)> {
    STROKE_TOOLS
        .iter()
        .map(|(tool, label)| {
            let chosen = if tools.active_tool == *tool { L16ViewportTool::None } else { *tool };

            (*label, ChromeCommand::SelectL16Tool { tool: chosen })
        })
        .collect()
}

fn form(form: L16FormCommand) -> ChromeCommand {
    ChromeCommand::RunL16Form { form }
}

pub fn stroke_tool_buttons_of(tools: &L16ViewportToolsViewState) -> Vec<(&'static str, ChromeCommand)> {
    let stroked = tools.tool_stroke_px.len() >= 2;
    let mut buttons = Vec::new();

    match tools.active_tool {
        L16ViewportTool::MotionDoodle if stroked => {
            buttons.push(("Preview Doodle", form(L16FormCommand::PreviewMotionDoodle)));
            buttons.push(("Apply Doodle", form(L16FormCommand::ApplyMotionDoodle)));
        }
        L16ViewportTool::SewingPattern2d => {
            let side = match tools.pattern_editor.drawing_side {
                GarmentSide::Front => "Drawing: Front",
                GarmentSide::Back => "Drawing: Back",
            };

            buttons.push((side, form(L16FormCommand::TogglePatternSide)));

            if !tools.pattern_editor.pieces.is_empty() {
                buttons.push(("Remove Last Piece", form(L16FormCommand::RemoveLastPatternPiece)));
                buttons.push(("Drape", form(L16FormCommand::DrapePattern)));
            }
        }
        L16ViewportTool::PlushSketch if stroked => buttons.push(("Build Plush", form(L16FormCommand::BuildPlush))),
        L16ViewportTool::LineOfActionPose if stroked && tools.active_is_armature => {
            buttons.push(("Pose Along Line", form(L16FormCommand::PoseAlongLine)));
        }
        L16ViewportTool::SpatialPuppet if stroked && tools.active_is_armature => {
            buttons.push(("Keep Pose at Stroke End", form(L16FormCommand::PlacePuppetSpot)));
            buttons.push(("Record Along Stroke", form(L16FormCommand::RecordPuppetPerformance)));
        }
        _ => {}
    }

    if stroked && is_stroke_tool(tools.active_tool) {
        buttons.push(("Clear Stroke", form(L16FormCommand::ClearToolStroke)));
    }

    buttons
}

fn push_line(canvas: &mut ChromeCanvas<'_>, from: [f32; 2], to: [f32; 2], width_points: f32, colour: Rgba) {
    canvas.draw.items.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: from[0], y: from[1] },
        to: RegionPoint { x: to[0], y: to[1] },
        width_points,
        colour,
    }));
}

fn edge_points_of(piece: &PatternPiece, edge: usize) -> Option<([f32; 2], [f32; 2])> {
    let count = piece.outline_metres.len();
    let start = piece.outline_metres.get(edge)?;
    let end = piece.outline_metres.get((edge + 1) % count.max(1))?;

    Some((pattern_point_of_metres(*start), pattern_point_of_metres(*end)))
}

fn edge_middle_of(pieces: &[PatternPiece], edge: PieceEdge) -> Option<[f32; 2]> {
    let (start, end) = edge_points_of(pieces.get(edge.piece)?, edge.edge)?;

    Some([(start[0] + end[0]) * 0.5, (start[1] + end[1]) * 0.5])
}

fn draw_pattern(canvas: &mut ChromeCanvas<'_>, tools: &L16ViewportToolsViewState) {
    let pattern = &tools.pattern_editor;

    for piece in &pattern.pieces {
        let colour = if piece.side == GarmentSide::Front { FRONT_COLOUR } else { BACK_COLOUR };

        for edge in 0..piece.outline_metres.len() {
            if let Some((start, end)) = edge_points_of(piece, edge) {
                push_line(canvas, start, end, OUTLINE_WIDTH_POINTS, colour);
            }
        }
    }

    for seam in &pattern.seams {
        if let (Some(first), Some(second)) = (edge_middle_of(&pattern.pieces, seam.first), edge_middle_of(&pattern.pieces, seam.second)) {
            push_line(canvas, first, second, SEAM_WIDTH_POINTS, SEAM_COLOUR);
        }
    }

    let pending = pattern.pending_edge.and_then(|edge| edge_points_of(pattern.pieces.get(edge.piece)?, edge.edge));

    if let Some((start, end)) = pending {
        push_line(canvas, start, end, PENDING_WIDTH_POINTS, PENDING_COLOUR);
    }
}

pub fn lay_out_stroke_tool_pad(canvas: &mut ChromeCanvas<'_>, tools: &L16ViewportToolsViewState, area: PointRect) {
    if !is_stroke_tool(tools.active_tool) {
        return;
    }

    let pad = PointRect::new(
        area.x + PAD_INSET_POINTS,
        area.y + PAD_INSET_POINTS,
        area.width - 2.0 * PAD_INSET_POINTS,
        area.height - 2.0 * PAD_INSET_POINTS,
    );

    if pad.width > 0.0 && pad.height > 0.0 {
        canvas.push_bare_target(ButtonSpec {
            rect: pad,
            control_id: STROKE_PAD_CONTROL_ID.to_owned(),
            kind: WidgetKind::Button,
            tooltip: Some(STROKE_PAD_TOOLTIP.to_owned()),
            operation: ChromeCommand::Drag { gesture: ChromeDragKind::DrawToolStroke }.into(),
        });
    }

    if tools.active_tool == L16ViewportTool::SewingPattern2d {
        draw_pattern(canvas, tools);
    }

    for pair in tools.tool_stroke_px.windows(2) {
        push_line(canvas, pair[0], pair[1], STROKE_WIDTH_POINTS, STROKE_COLOUR);
    }
}

pub fn lay_out_stroke_tool_buttons(canvas: &mut ChromeCanvas<'_>, tools: &L16ViewportToolsViewState, area: PointRect) {
    let buttons = stroke_tool_buttons_of(tools);
    let count = buttons.len();
    let mut x = area.x + PAD_INSET_POINTS;
    let y = area.y + PAD_INSET_POINTS - ROW_HEIGHT_POINTS;

    for (index, (label, command)) in buttons.into_iter().enumerate() {
        let width = canvas.measure_text(label).ceil() + ROW_PADDING_POINTS;

        canvas.place_button(ChromeButton::new(command.into(), label, None), PointRect::new(x, y, width, ROW_HEIGHT_POINTS), LeafNeighbours::in_row(index, count));

        x += width;
    }

    if tools.active_tool != L16ViewportTool::MotionDoodle || tools.doodle_segments.is_empty() {
        return;
    }

    let parsed: Vec<&str> = tools.doodle_segments.iter().map(|segment| segment.motion.as_str()).collect();
    let text = format!("Doodle: {}", parsed.join(", "));
    let row = PointRect::new(x + ROW_PADDING_POINTS, y, canvas.measure_text(&text).ceil(), ROW_HEIGHT_POINTS);

    canvas.push_text(&text, row.x, row, STROKE_COLOUR);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tools_with(tool: L16ViewportTool, stroke: Vec<[f32; 2]>) -> L16ViewportToolsViewState {
        L16ViewportToolsViewState { active_tool: tool, tool_stroke_px: stroke, ..L16ViewportToolsViewState::default() }
    }

    #[test]
    fn each_stroke_tool_is_selected_by_its_button_and_its_second_press_puts_it_away() {
        let buttons = stroke_tool_select_buttons_of(&tools_with(L16ViewportTool::MotionDoodle, Vec::new()));

        assert_eq!(buttons.len(), STROKE_TOOLS.len());
        assert_eq!(buttons[0].1, ChromeCommand::SelectL16Tool { tool: L16ViewportTool::None });
        assert_eq!(buttons[1].1, ChromeCommand::SelectL16Tool { tool: L16ViewportTool::SewingPattern2d });
    }

    #[test]
    fn a_drawn_doodle_offers_its_preview_apply_and_clear() {
        let buttons = stroke_tool_buttons_of(&tools_with(L16ViewportTool::MotionDoodle, vec![[0.0, 0.0], [10.0, 0.0]]));
        let commands: Vec<ChromeCommand> = buttons.into_iter().map(|(_, command)| command).collect();

        assert_eq!(
            commands,
            vec![
                form(L16FormCommand::PreviewMotionDoodle),
                form(L16FormCommand::ApplyMotionDoodle),
                form(L16FormCommand::ClearToolStroke)
            ]
        );
        assert!(stroke_tool_buttons_of(&tools_with(L16ViewportTool::MotionDoodle, Vec::new())).is_empty());
    }

    #[test]
    fn the_pattern_editor_offers_drape_only_once_a_piece_is_drawn() {
        let empty = stroke_tool_buttons_of(&tools_with(L16ViewportTool::SewingPattern2d, Vec::new()));

        assert_eq!(empty.len(), 1);
        assert_eq!(empty[0].1, form(L16FormCommand::TogglePatternSide));

        let mut drawn = tools_with(L16ViewportTool::SewingPattern2d, Vec::new());

        drawn.pattern_editor.pieces.push(PatternPiece { outline_metres: vec![[0.0, 0.0], [0.5, 0.0], [0.5, 0.5]], side: GarmentSide::Front });

        let offered: Vec<ChromeCommand> = stroke_tool_buttons_of(&drawn).into_iter().map(|(_, command)| command).collect();

        assert!(offered.contains(&form(L16FormCommand::DrapePattern)));
    }

    #[test]
    fn only_the_stroke_tools_draw_on_the_stroke_pad() {
        assert!(is_stroke_tool(L16ViewportTool::MotionDoodle));
        assert!(is_stroke_tool(L16ViewportTool::SewingPattern2d));
        assert!(is_stroke_tool(L16ViewportTool::PlushSketch));
        assert!(!is_stroke_tool(L16ViewportTool::DrawFramePose));
        assert!(!is_stroke_tool(L16ViewportTool::None));
    }
}
