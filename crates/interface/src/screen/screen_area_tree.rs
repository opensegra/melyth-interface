use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;
use crate::screen::area_family::AreaFamily;
use crate::screen::area_spacing::{AREA_GAP_POINTS, AREA_TOP_INSET_POINTS};
use melyth_foundation::data_block_store::StoredBlock;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub const SMALLEST_AREA_POINTS: f32 = 32.0;
pub const SMALLEST_STACKED_AREA_POINTS: f32 = 25.0 + AREA_GAP_POINTS;
pub const CORNER_REACH_POINTS: f32 = 8.0;

pub fn corner_zones_of(frame: PointRect, reach_points: f32) -> [PointRect; 2] {
    let reach = reach_points.min(0.5 * frame.width).min(0.5 * frame.height).max(0.0);

    [
        PointRect::new(frame.x, frame.y + frame.height - reach, reach, reach),
        PointRect::new(frame.x + frame.width - reach, frame.y, reach, reach),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitDirection {
    SideBySide,
    Stacked,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScreenEditor {
    Viewport,
    Properties { tab: String },
    Outliner { display: String },
    Timeline,
    TopBar,
    WorkspaceSidebar,
    StatusBar,
    Notice { title: String, lines: Vec<String> },
    Image { uv: bool },
    Nodes { kind: NodeEditorKind },
    Animation { kind: AnimationEditorKind },
    Media { editor: MediaEditorKind },
    Preferences,
    Text,
    Console,
    Info,
    Spreadsheet,
    FileBrowser { assets: bool },
    Reference { mode: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum KeptSettings {
    Viewport,
    Nodes,
    Files,
    Assets,
    Spreadsheet,
}

impl ScreenEditor {
    pub fn kept_settings(&self) -> Option<KeptSettings> {
        match self {
            ScreenEditor::Viewport => Some(KeptSettings::Viewport),
            ScreenEditor::Nodes { .. } => Some(KeptSettings::Nodes),
            ScreenEditor::FileBrowser { assets: false } => Some(KeptSettings::Files),
            ScreenEditor::FileBrowser { assets: true } => Some(KeptSettings::Assets),
            ScreenEditor::Spreadsheet => Some(KeptSettings::Spreadsheet),
            _ => None,
        }
    }

    pub fn is_top_bar(&self) -> bool {
        matches!(self, ScreenEditor::TopBar)
    }

    pub fn is_global(&self) -> bool {
        matches!(self, ScreenEditor::TopBar | ScreenEditor::StatusBar)
    }

    pub fn is_file_browser(&self) -> bool {
        matches!(self, ScreenEditor::FileBrowser { .. })
    }

    pub fn family(&self) -> AreaFamily {
        match self {
            ScreenEditor::Viewport => AreaFamily::Viewport,
            ScreenEditor::Properties { .. } => AreaFamily::Properties,
            ScreenEditor::Outliner { .. } => AreaFamily::Outliner,
            ScreenEditor::Timeline => AreaFamily::Timeline,
            ScreenEditor::TopBar => AreaFamily::TopBar,
            ScreenEditor::WorkspaceSidebar => AreaFamily::WorkspaceSidebar,
            ScreenEditor::StatusBar => AreaFamily::StatusBar,
            ScreenEditor::Notice { .. } => AreaFamily::Notice,
            ScreenEditor::Image { uv: false } => AreaFamily::Image,
            ScreenEditor::Image { uv: true } => AreaFamily::Uv,
            ScreenEditor::Nodes { kind } => AreaFamily::Nodes(*kind),
            ScreenEditor::Animation { kind } => AreaFamily::Animation(*kind),
            ScreenEditor::Media { editor } => AreaFamily::Media(*editor),
            ScreenEditor::Preferences => AreaFamily::Preferences,
            ScreenEditor::Text => AreaFamily::Text,
            ScreenEditor::Console => AreaFamily::Console,
            ScreenEditor::Info => AreaFamily::Info,
            ScreenEditor::Spreadsheet => AreaFamily::Spreadsheet,
            ScreenEditor::FileBrowser { assets: false } => AreaFamily::FileBrowser,
            ScreenEditor::FileBrowser { assets: true } => AreaFamily::AssetBrowser,
            ScreenEditor::Reference { .. } => AreaFamily::Reference,
        }
    }

    pub fn properties_tab(&self) -> Option<&str> {
        match self {
            ScreenEditor::Properties { tab } => Some(tab),
            _ => None,
        }
    }

    pub fn outliner_display(&self) -> Option<&str> {
        match self {
            ScreenEditor::Outliner { display } => Some(display),
            _ => None,
        }
    }

    pub fn notice(&self) -> Option<(&str, &[String])> {
        match self {
            ScreenEditor::Notice { title, lines } => Some((title, lines)),
            _ => None,
        }
    }

    pub fn is_same_choice_as(&self, other: &ScreenEditor) -> bool {
        let state_is_the_area_s = matches!(
            self,
            ScreenEditor::Properties { .. } | ScreenEditor::Outliner { .. } | ScreenEditor::Reference { .. }
        );

        std::mem::discriminant(self) == std::mem::discriminant(other) && (state_is_the_area_s || self == other)
    }

    pub fn adopts_in_place(&self) -> bool {
        matches!(self, ScreenEditor::Properties { .. } | ScreenEditor::Notice { .. })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScreenAreaTree {
    Area { id: i64, editor: ScreenEditor },
    Split { id: i64, direction: SplitDirection, fraction: f32, first: Box<ScreenAreaTree>, second: Box<ScreenAreaTree> },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScreenAreaFrame {
    pub id: i64,
    pub editor: ScreenEditor,
    pub rect: PointRect,
    pub meets_window_top: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitLine {
    pub id: i64,
    pub direction: SplitDirection,
    pub parent: PointRect,
    pub position_points: f32,
}

impl SplitLine {
    pub fn grab_rect(&self, reach_points: f32) -> PointRect {
        match self.direction {
            SplitDirection::SideBySide => PointRect::new(
                self.position_points - reach_points,
                self.parent.y,
                2.0 * reach_points,
                self.parent.height,
            ),
            SplitDirection::Stacked => PointRect::new(
                self.parent.x,
                self.position_points - reach_points,
                self.parent.width,
                2.0 * reach_points,
            ),
        }
    }

    pub fn fraction_at(&self, point: RegionPoint) -> f32 {
        let (start, length, along) = match self.direction {
            SplitDirection::SideBySide => (self.parent.x, self.parent.width, point.x),
            SplitDirection::Stacked => (self.parent.y, self.parent.height, point.y),
        };
        if length <= 2.0 * SMALLEST_AREA_POINTS {
            return 0.5;
        }

        let smallest = SMALLEST_AREA_POINTS / length;

        ((along - start) / length).clamp(smallest, 1.0 - smallest)
    }
}

impl ScreenAreaTree {
    pub fn area_frames(&self, rect: PointRect, pixels_per_point: f32) -> Vec<ScreenAreaFrame> {
        let mut frames = Vec::new();

        self.collect_area_frames(rect, rect.y, pixels_per_point, &mut frames);

        frames
    }

    pub fn split_lines(&self, rect: PointRect, pixels_per_point: f32) -> Vec<SplitLine> {
        let mut lines = Vec::new();

        self.collect_split_lines(rect, rect.y, pixels_per_point, &mut lines);

        lines
    }

    pub fn setting_fraction(&mut self, split_id: i64, new_fraction: f32) -> bool {
        match self {
            ScreenAreaTree::Area { .. } => false,
            ScreenAreaTree::Split { id, fraction, first, second, .. } => {
                if *id == split_id {
                    *fraction = new_fraction;

                    return true;
                }

                first.setting_fraction(split_id, new_fraction) || second.setting_fraction(split_id, new_fraction)
            }
        }
    }

    pub fn showing_editor(&mut self, area_id: i64, shown: &ScreenEditor) -> bool {
        match self {
            ScreenAreaTree::Area { id, editor } => {
                if *id != area_id || editor == shown {
                    return false;
                }

                *editor = shown.clone();

                true
            }
            ScreenAreaTree::Split { first, second, .. } => {
                first.showing_editor(area_id, shown) || second.showing_editor(area_id, shown)
            }
        }
    }

    pub fn editors(&self) -> Vec<(i64, ScreenEditor)> {
        self.area_frames(PointRect::default(), 1.0).into_iter().map(|frame| (frame.id, frame.editor)).collect()
    }

    fn collect_area_frames(
        &self,
        rect: PointRect,
        window_top: f32,
        pixels_per_point: f32,
        frames: &mut Vec<ScreenAreaFrame>,
    ) {
        match self {
            ScreenAreaTree::Area { id, editor } => frames.push(ScreenAreaFrame {
                id: *id,
                editor: editor.clone(),
                rect,
                meets_window_top: rect.y == window_top,
            }),
            ScreenAreaTree::Split { direction, fraction, first, second, .. } => {
                let (first_rect, second_rect, _) =
                    divided_in_window(rect, *direction, *fraction, pixels_per_point, rect.y == window_top);

                first.collect_area_frames(first_rect, window_top, pixels_per_point, frames);
                second.collect_area_frames(second_rect, window_top, pixels_per_point, frames);
            }
        }
    }

    fn collect_split_lines(&self, rect: PointRect, window_top: f32, pixels_per_point: f32, lines: &mut Vec<SplitLine>) {
        let ScreenAreaTree::Split { id, direction, fraction, first, second } = self else {
            return;
        };

        let (first_rect, second_rect, position_points) =
            divided_in_window(rect, *direction, *fraction, pixels_per_point, rect.y == window_top);

        lines.push(SplitLine { id: *id, direction: *direction, parent: rect, position_points });
        first.collect_split_lines(first_rect, window_top, pixels_per_point, lines);
        second.collect_split_lines(second_rect, window_top, pixels_per_point, lines);
    }
}

pub fn whole_pixel_points(points: f32, pixels_per_point: f32) -> f32 {
    (points * pixels_per_point).round() / pixels_per_point
}

pub fn divided(
    rect: PointRect,
    direction: SplitDirection,
    fraction: f32,
    pixels_per_point: f32,
) -> (PointRect, PointRect, f32) {
    divided_in_window(rect, direction, fraction, pixels_per_point, false)
}

fn divided_in_window(
    rect: PointRect,
    direction: SplitDirection,
    fraction: f32,
    pixels_per_point: f32,
    meets_window_top: bool,
) -> (PointRect, PointRect, f32) {
    match direction {
        SplitDirection::SideBySide => {
            let first_width = whole_pixel_points(rect.width * fraction, pixels_per_point).clamp(0.0, rect.width);

            (
                PointRect::new(rect.x, rect.y, first_width, rect.height),
                PointRect::new(rect.x + first_width, rect.y, rect.width - first_width, rect.height),
                rect.x + first_width,
            )
        }
        SplitDirection::Stacked => {
            let top_trim = if meets_window_top { AREA_GAP_POINTS / 2.0 - AREA_TOP_INSET_POINTS } else { 0.0 };
            let effective_height = rect.height + top_trim;
            let raw_second = whole_pixel_points(effective_height * (1.0 - fraction), pixels_per_point);
            let min_height = whole_pixel_points(SMALLEST_STACKED_AREA_POINTS, pixels_per_point);
            let second_height = if rect.height >= 2.0 * min_height {
                raw_second.clamp(min_height, rect.height - min_height)
            } else {
                raw_second.clamp(0.0, rect.height)
            };
            let first_height = rect.height - second_height;

            (
                PointRect::new(rect.x, rect.y, rect.width, first_height),
                PointRect::new(rect.x, rect.y + first_height, rect.width, rect.height - first_height),
                rect.y + first_height,
            )
        }
    }
}

impl StoredBlock for SplitLine {
    type Key = i64;

    fn store_key(&self) -> i64 {
        self.id
    }
}
