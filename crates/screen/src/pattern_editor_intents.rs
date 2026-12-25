use melyth_action_values::document::sewing_pattern::{GarmentSide, PatternPiece, PatternSeam, PieceEdge};
use melyth_screen_values::pattern_editor_view::{PatternEditorViewState, PatternPointGrab, pattern_metres_of_point};

pub const PATTERN_PICK_RADIUS_METRES: f32 = 0.03;

const MINIMUM_POINT_SPACING_METRES: f32 = 0.02;
const MINIMUM_OUTLINE_POINTS: usize = 3;

fn distance_metres(first: [f32; 2], second: [f32; 2]) -> f32 {
    (first[0] - second[0]).hypot(first[1] - second[1])
}

fn distance_to_segment_metres(point: [f32; 2], start: [f32; 2], end: [f32; 2]) -> f32 {
    let along = [end[0] - start[0], end[1] - start[1]];
    let length_squared = along[0] * along[0] + along[1] * along[1];

    if length_squared <= f32::EPSILON {
        return distance_metres(point, start);
    }

    let share = (((point[0] - start[0]) * along[0] + (point[1] - start[1]) * along[1]) / length_squared).clamp(0.0, 1.0);

    distance_metres(point, [start[0] + share * along[0], start[1] + share * along[1]])
}

pub fn spaced_outline_metres(stroke_points: &[[f32; 2]]) -> Vec<[f32; 2]> {
    let mut outline: Vec<[f32; 2]> = Vec::with_capacity(stroke_points.len());

    for metres in stroke_points.iter().map(|point| pattern_metres_of_point(*point)) {
        let far_enough = outline.last().is_none_or(|last| distance_metres(*last, metres) >= MINIMUM_POINT_SPACING_METRES);

        if far_enough {
            outline.push(metres);
        }
    }

    let closes_on_start = outline.len() > MINIMUM_OUTLINE_POINTS
        && outline.first().zip(outline.last()).is_some_and(|(first, last)| distance_metres(*first, *last) < MINIMUM_POINT_SPACING_METRES);

    if closes_on_start {
        outline.pop();
    }

    outline
}

pub fn add_pattern_piece(state: &mut PatternEditorViewState, stroke_points: &[[f32; 2]]) -> bool {
    let outline_metres = spaced_outline_metres(stroke_points);

    if outline_metres.len() < MINIMUM_OUTLINE_POINTS {
        return false;
    }

    state.pieces.push(PatternPiece { outline_metres, side: state.drawing_side });
    state.pending_edge = None;

    true
}

pub fn pattern_point_under(state: &PatternEditorViewState, point: [f32; 2]) -> Option<PatternPointGrab> {
    let metres = pattern_metres_of_point(point);

    state
        .pieces
        .iter()
        .enumerate()
        .flat_map(|(piece, found)| found.outline_metres.iter().enumerate().map(move |(index, outline)| (piece, index, *outline)))
        .map(|(piece, index, outline)| (PatternPointGrab { piece, point: index }, distance_metres(outline, metres)))
        .filter(|(_, distance)| *distance <= PATTERN_PICK_RADIUS_METRES)
        .min_by(|first, second| first.1.total_cmp(&second.1))
        .map(|(grab, _)| grab)
}

pub fn move_pattern_point(state: &mut PatternEditorViewState, grab: PatternPointGrab, point: [f32; 2]) -> bool {
    let Some(moved) = state.pieces.get_mut(grab.piece).and_then(|piece| piece.outline_metres.get_mut(grab.point)) else {
        return false;
    };

    *moved = pattern_metres_of_point(point);

    true
}

pub fn pattern_edge_under(state: &PatternEditorViewState, point: [f32; 2]) -> Option<PieceEdge> {
    let metres = pattern_metres_of_point(point);
    let mut nearest: Option<(PieceEdge, f32)> = None;

    for (piece, found) in state.pieces.iter().enumerate() {
        let count = found.outline_metres.len();

        for edge in 0..count {
            let distance = distance_to_segment_metres(metres, found.outline_metres[edge], found.outline_metres[(edge + 1) % count]);
            let is_nearer = distance <= PATTERN_PICK_RADIUS_METRES && nearest.is_none_or(|(_, best)| distance < best);

            if is_nearer {
                nearest = Some((PieceEdge { piece, edge }, distance));
            }
        }
    }

    nearest.map(|(edge, _)| edge)
}

pub fn pick_pattern_edge(state: &mut PatternEditorViewState, point: [f32; 2]) -> bool {
    let Some(edge) = pattern_edge_under(state, point) else {
        state.pending_edge = None;

        return false;
    };

    match state.pending_edge.take() {
        Some(first) if first != edge => {
            state.seams.retain(|seam| ![seam.first, seam.second].iter().any(|sewn| *sewn == first || *sewn == edge));
            state.seams.push(PatternSeam { first, second: edge });

            true
        }
        Some(_) => false,
        None => {
            state.pending_edge = Some(edge);

            false
        }
    }
}

pub fn remove_last_pattern_piece(state: &mut PatternEditorViewState) -> bool {
    let Some(removed) = state.pieces.len().checked_sub(1) else { return false };

    state.pieces.truncate(removed);
    state.seams.retain(|seam| seam.first.piece != removed && seam.second.piece != removed);
    state.pending_edge = None;

    true
}

pub fn toggle_pattern_side(state: &mut PatternEditorViewState) {
    state.drawing_side = match state.drawing_side {
        GarmentSide::Front => GarmentSide::Back,
        GarmentSide::Back => GarmentSide::Front,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn square_stroke(origin: [f32; 2], side_points: f32) -> Vec<[f32; 2]> {
        let [x, y] = origin;

        vec![[x, y], [x + side_points, y], [x + side_points, y + side_points], [x, y + side_points], [x, y]]
    }

    #[test]
    fn a_drawn_closed_stroke_becomes_a_piece_in_metres_on_the_drawing_side() {
        let mut state = PatternEditorViewState { drawing_side: GarmentSide::Back, ..PatternEditorViewState::default() };

        assert!(add_pattern_piece(&mut state, &square_stroke([0.0, 0.0], 200.0)));
        assert_eq!(state.pieces.len(), 1);
        assert_eq!(state.pieces[0].side, GarmentSide::Back);
        assert_eq!(state.pieces[0].outline_metres, vec![[0.0, 0.0], [0.5, 0.0], [0.5, -0.5], [0.0, -0.5]]);
    }

    #[test]
    fn a_stroke_too_short_for_three_spaced_points_adds_no_piece() {
        let mut state = PatternEditorViewState::default();

        assert!(!add_pattern_piece(&mut state, &[[0.0, 0.0], [1.0, 1.0], [2.0, 0.0]]));
        assert!(state.pieces.is_empty());
    }

    #[test]
    fn two_picked_edges_of_two_pieces_are_sewn_into_one_seam() {
        let mut state = PatternEditorViewState::default();

        add_pattern_piece(&mut state, &square_stroke([0.0, 0.0], 200.0));
        add_pattern_piece(&mut state, &square_stroke([400.0, 0.0], 200.0));

        assert!(!pick_pattern_edge(&mut state, [100.0, 0.0]));
        assert_eq!(state.pending_edge, Some(PieceEdge { piece: 0, edge: 0 }));
        assert!(pick_pattern_edge(&mut state, [400.0, 100.0]));
        assert_eq!(state.seams, vec![PatternSeam { first: PieceEdge { piece: 0, edge: 0 }, second: PieceEdge { piece: 1, edge: 3 } }]);
        assert_eq!(state.pending_edge, None);
    }

    #[test]
    fn a_grabbed_outline_point_moves_with_the_pointer() {
        let mut state = PatternEditorViewState::default();

        add_pattern_piece(&mut state, &square_stroke([0.0, 0.0], 200.0));

        let grab = pattern_point_under(&state, [201.0, 1.0]);

        assert_eq!(grab, Some(PatternPointGrab { piece: 0, point: 1 }));
        assert!(grab.is_some_and(|grab| move_pattern_point(&mut state, grab, [240.0, 0.0])));
        assert_eq!(state.pieces[0].outline_metres[1], [0.6, 0.0]);
    }

    #[test]
    fn removing_the_last_piece_drops_its_seams() {
        let mut state = PatternEditorViewState::default();

        add_pattern_piece(&mut state, &square_stroke([0.0, 0.0], 200.0));
        add_pattern_piece(&mut state, &square_stroke([400.0, 0.0], 200.0));
        pick_pattern_edge(&mut state, [100.0, 0.0]);
        pick_pattern_edge(&mut state, [400.0, 100.0]);

        assert!(remove_last_pattern_piece(&mut state));
        assert_eq!(state.pieces.len(), 1);
        assert!(state.seams.is_empty());
    }
}
