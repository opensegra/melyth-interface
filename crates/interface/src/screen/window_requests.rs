use melyth_interface_draw::point_rect::PointRect;

use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};

pub const NEW_WINDOW_WIDTH_SHARE: f32 = 0.95;
pub const NEW_WINDOW_HEIGHT_SHARE: f32 = 0.9;
pub const WINDOW_AREA_ID_STRIDE: i64 = 1_000_000;
const TEMPORARY_WINDOW_WIDTH_POINTS: f32 = 800.0;
const TEMPORARY_WINDOW_HEIGHT_POINTS: f32 = 600.0;
const TEMPORARY_AREA_ID: i64 = 1;
const RENDER_WINDOW_TITLE: &str = "Melyth Render";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowRole {
    Child,
    Main,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WindowLayoutRequest {
    pub role: WindowRole,
    pub workspace: String,
    pub tree: ScreenAreaTree,
    pub frame: PointRect,
    pub title: Option<&'static str>,
    pub render_image: Option<u64>,
}

impl WindowLayoutRequest {
    pub fn duplicating_area(
        workspace: &str,
        tree: &ScreenAreaTree,
        area_id: i64,
        area_frame: PointRect,
    ) -> Option<Self> {
        let only = tree.only_area(area_id)?;

        Some(Self {
            role: WindowRole::Child,
            workspace: workspace.to_owned(),
            tree: only,
            frame: area_frame,
            title: None,
            render_image: None,
        })
    }

    pub fn of_biggest_area(
        workspace: &str,
        areas: &[(i64, ScreenEditor, PointRect)],
        window: PointRect,
    ) -> Option<Self> {
        let (area_id, editor, _) = areas
            .iter()
            .filter(|(_, editor, _)| !editor.family().belongs_to_window())
            .max_by(|one, other| area_of(one.2).total_cmp(&area_of(other.2)))?;
        let frame = PointRect::new(
            window.x,
            window.y,
            window.width * NEW_WINDOW_WIDTH_SHARE,
            window.height * NEW_WINDOW_HEIGHT_SHARE,
        );

        Some(Self {
            role: WindowRole::Child,
            workspace: workspace.to_owned(),
            tree: ScreenAreaTree::Area { id: *area_id, editor: editor.clone() },
            frame,
            title: None,
            render_image: None,
        })
    }

    pub fn showing_editor(workspace: &str, editor: ScreenEditor, title: &'static str) -> Self {
        Self {
            role: WindowRole::Child,
            workspace: workspace.to_owned(),
            tree: ScreenAreaTree::Area { id: TEMPORARY_AREA_ID, editor },
            frame: PointRect::new(0.0, 0.0, TEMPORARY_WINDOW_WIDTH_POINTS, TEMPORARY_WINDOW_HEIGHT_POINTS),
            title: Some(title),
            render_image: None,
        }
    }

    pub fn showing_render(workspace: &str, image: u64, [width_points, height_points]: [f32; 2]) -> Self {
        Self {
            frame: PointRect::new(0.0, 0.0, width_points, height_points),
            render_image: Some(image),
            ..Self::showing_editor(workspace, ScreenEditor::Image { uv: false }, RENDER_WINDOW_TITLE)
        }
    }

    pub fn copying_window(workspace: &str, tree: &ScreenAreaTree, window: PointRect) -> Self {
        Self {
            role: WindowRole::Main,
            workspace: workspace.to_owned(),
            tree: tree.clone(),
            frame: window,
            title: None,
            render_image: None,
        }
    }

    pub fn titled_editor(&self) -> Option<&ScreenEditor> {
        match (&self.role, &self.tree) {
            (WindowRole::Child, ScreenAreaTree::Area { editor, .. }) => Some(editor),
            _ => None,
        }
    }

    pub fn placed_in_window(&self, window_number: i64) -> ScreenAreaTree {
        renumbered(&self.tree, window_number * WINDOW_AREA_ID_STRIDE)
    }
}

fn area_of(frame: PointRect) -> f32 {
    frame.width * frame.height
}

pub fn renumbered(tree: &ScreenAreaTree, offset: i64) -> ScreenAreaTree {
    match tree {
        ScreenAreaTree::Area { id, editor } => ScreenAreaTree::Area { id: id + offset, editor: editor.clone() },
        ScreenAreaTree::Split { id, direction, fraction, first, second } => ScreenAreaTree::Split {
            id: id + offset,
            direction: *direction,
            fraction: *fraction,
            first: Box::new(renumbered(first, offset)),
            second: Box::new(renumbered(second, offset)),
        },
    }
}

#[cfg(test)]
mod tests {
    use melyth_interface_draw::point_rect::PointRect;

    use super::{WINDOW_AREA_ID_STRIDE, WindowLayoutRequest, WindowRole, renumbered};
    use crate::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor, SplitDirection};

    fn two_areas() -> ScreenAreaTree {
        ScreenAreaTree::Split {
            id: 3,
            direction: SplitDirection::Stacked,
            fraction: 0.8,
            first: Box::new(ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport }),
            second: Box::new(ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline }),
        }
    }

    #[test]
    fn a_duplicated_area_opens_alone_in_a_child_window_the_size_of_the_area() {
        let frame = PointRect::new(0.0, 600.0, 1280.0, 150.0);
        let request = WindowLayoutRequest::duplicating_area("layout", &two_areas(), 2, frame);
        let request = request.expect("area 2 is in the tree");

        assert_eq!(request.role, WindowRole::Child);
        assert_eq!(request.tree, ScreenAreaTree::Area { id: 2, editor: ScreenEditor::Timeline });
        assert_eq!(request.frame, frame);
        assert_eq!(request.titled_editor(), Some(&ScreenEditor::Timeline));
        assert!(WindowLayoutRequest::duplicating_area("layout", &two_areas(), 9, frame).is_none());
    }

    #[test]
    fn a_new_window_shows_the_biggest_area_at_the_reference_s_share_of_the_window() {
        let window = PointRect::new(0.0, 0.0, 1000.0, 800.0);
        let areas = [
            (7, ScreenEditor::TopBar, PointRect::new(0.0, 0.0, 1000.0, 790.0)),
            (1, ScreenEditor::Viewport, PointRect::new(0.0, 0.0, 1000.0, 600.0)),
            (2, ScreenEditor::Timeline, PointRect::new(0.0, 600.0, 1000.0, 200.0)),
        ];
        let request = WindowLayoutRequest::of_biggest_area("layout", &areas, window).expect("two workspace areas");

        assert_eq!(request.tree, ScreenAreaTree::Area { id: 1, editor: ScreenEditor::Viewport });
        assert_eq!((request.frame.width, request.frame.height), (950.0, 720.0));
    }

    #[test]
    fn a_main_window_copies_the_whole_layout_with_ids_of_its_own() {
        let window = PointRect::new(0.0, 0.0, 1280.0, 773.0);
        let request = WindowLayoutRequest::copying_window("layout", &two_areas(), window);
        let placed = request.placed_in_window(2);

        assert_eq!(request.role, WindowRole::Main);
        assert_eq!(request.titled_editor(), None);
        assert_eq!(placed, renumbered(&two_areas(), 2 * WINDOW_AREA_ID_STRIDE));
        assert_eq!(
            placed.editors().into_iter().map(|(id, _)| id).collect::<Vec<i64>>(),
            vec![2 * WINDOW_AREA_ID_STRIDE + 1, 2 * WINDOW_AREA_ID_STRIDE + 2]
        );
    }
}
