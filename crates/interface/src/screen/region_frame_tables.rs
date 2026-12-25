use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::layout::region_frame::{
    HEADER_SIZE_POINTS, RegionAlignment, RegionFrame, RegionType, TOOLBAR_COLUMN_POINTS, TOOLBAR_MARGIN_POINTS,
};
use crate::media_editors::media_editor_kind::MediaEditorKind;
use crate::node_editor::node_editor_snapshot::NodeEditorKind;

pub const SIDEBAR_SIZE_POINTS: i32 = 280;
pub const NAVIGATION_BAR_POINTS: i32 = 29;
pub const CHANNELS_POINTS: i32 = 200;
pub const ASSET_SHELF_POINTS: i32 = 59;
pub const ASSET_SHELF_HEADER_POINTS: i32 = 24;
pub const SPREADSHEET_DATASETS_POINTS: i32 = 161;
pub const FILE_PATH_BAR_POINTS: i32 = 70;
pub const FILE_EXECUTE_POINTS: i32 = 52;
pub const FILE_TOOL_PROPS_POINTS: i32 = 250;
pub const PREFERENCES_NAVIGATION_POINTS: i32 = 160;
pub const PREFERENCES_NARROW_NAVIGATION_POINTS: i32 = 100;
pub const SCRUBBING_POINTS: i32 = 23;
const PREFERENCES_NARROW_AREA_NAVIGATION_WIDTHS: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolbarStartWidth {
    Preferred(i32),
    Sized(i32),
}

fn header() -> RegionFrame {
    RegionFrame::new(RegionType::Header, RegionAlignment::Top, HEADER_SIZE_POINTS)
}

fn tool_header() -> RegionFrame {
    RegionFrame::new(RegionType::ToolHeader, RegionAlignment::Top, HEADER_SIZE_POINTS)
}

fn footer() -> RegionFrame {
    RegionFrame::new(RegionType::Footer, RegionAlignment::Bottom, HEADER_SIZE_POINTS)
}

fn window() -> RegionFrame {
    RegionFrame::new(RegionType::Window, RegionAlignment::None, 0)
}

fn bar_header() -> RegionFrame {
    RegionFrame::new(RegionType::Header, RegionAlignment::None, 0)
}

fn preview(alignment: RegionAlignment) -> RegionFrame {
    RegionFrame::new(RegionType::Preview, alignment, 0).hidden_at_start(true)
}

fn scrubbing() -> RegionFrame {
    RegionFrame::new(RegionType::Scrubbing, RegionAlignment::Bottom, SCRUBBING_POINTS).hidden_at_start(true)
}

fn sidebar() -> RegionFrame {
    RegionFrame::new(RegionType::Ui, RegionAlignment::Right, SIDEBAR_SIZE_POINTS).with_tabs()
}

fn channels(points: i32) -> RegionFrame {
    RegionFrame::new(RegionType::Channels, RegionAlignment::Left, points)
}

fn toolbar() -> RegionFrame {
    let column_points = (TOOLBAR_MARGIN_POINTS + TOOLBAR_COLUMN_POINTS) as i32;

    RegionFrame::new(RegionType::Tools, RegionAlignment::Left, column_points).snapping_to_toolbar_columns()
}

fn tool_panels() -> RegionFrame {
    RegionFrame::new(RegionType::Tools, RegionAlignment::Left, SIDEBAR_SIZE_POINTS).with_tabs()
}

fn asset_shelf_pair(shown: bool) -> [RegionFrame; 2] {
    [
        RegionFrame::new(RegionType::AssetShelf, RegionAlignment::Bottom, ASSET_SHELF_POINTS)
            .overlapping()
            .sized(ASSET_SHELF_POINTS)
            .hidden_at_start(!shown),
        RegionFrame::new(RegionType::AssetShelfHeader, RegionAlignment::Bottom, ASSET_SHELF_HEADER_POINTS)
            .overlapping()
            .hidden_at_start(!shown),
    ]
}

fn navigation_bar(workspace_id: &str) -> RegionFrame {
    let bar = RegionFrame::new(RegionType::NavigationBar, RegionAlignment::Left, NAVIGATION_BAR_POINTS);

    match workspace_id {
        "sculpting" | "texture-paint" => bar.sized(NAVIGATION_BAR_POINTS),
        _ => bar,
    }
}

fn hud() -> RegionFrame {
    RegionFrame::new(RegionType::Hud, RegionAlignment::Float, 0).hidden_at_start(true)
}

fn toolbar_of_width(start: ToolbarStartWidth) -> RegionFrame {
    match start {
        ToolbarStartWidth::Preferred(points) => RegionFrame { preferred_points: points, ..toolbar() },
        ToolbarStartWidth::Sized(points) => toolbar().sized(points),
    }
}

pub fn viewport_toolbar_start_of(workspace_id: &str) -> ToolbarStartWidth {
    match workspace_id {
        "modeling" => ToolbarStartWidth::Preferred(96),
        "sculpting" => ToolbarStartWidth::Sized(388),
        "uv" => ToolbarStartWidth::Preferred(522),
        "texture-paint" => ToolbarStartWidth::Sized(451),
        "geometry-nodes" => ToolbarStartWidth::Preferred(602),
        _ => ToolbarStartWidth::Preferred((TOOLBAR_MARGIN_POINTS + TOOLBAR_COLUMN_POINTS) as i32),
    }
}

pub(crate) fn viewport_frames(workspace_id: &str) -> Vec<RegionFrame> {
    let shows_shelf =
        matches!(workspace_id, "animation" | "modeling" | "sculpting" | "shading" | "texture-paint" | "uv");
    let hides_toolbar = matches!(workspace_id, "animation" | "scripting" | "shading");
    let has_hud = matches!(workspace_id, "" | "layout" | "modeling" | "sculpting" | "texture-paint");
    let mut frames = vec![header().overlapping(), tool_header().overlapping()];

    frames.extend(asset_shelf_pair(shows_shelf));
    frames.push(toolbar_of_width(viewport_toolbar_start_of(workspace_id)).overlapping().hidden_at_start(hides_toolbar));
    frames.push(sidebar().overlapping().sized(SIDEBAR_SIZE_POINTS).hidden_at_start(true));

    if has_hud {
        frames.push(hud());
    }

    frames.push(window());

    frames
}

pub(crate) fn image_frames(uv: bool, workspace_id: &str) -> Vec<RegionFrame> {
    let painting = workspace_id == "texture-paint";
    let shows_tool_header = uv || matches!(workspace_id, "texture-paint" | "shading");
    let shows_toolbar = uv || painting;
    let shows_sidebar = workspace_id == "rendering";
    let toolbar_width = if painting { ToolbarStartWidth::Sized(96) } else { viewport_toolbar_start_of("") };
    let mut frames = vec![header(), tool_header().overlapping().hidden_at_start(!shows_tool_header)];

    frames.extend(asset_shelf_pair(painting));
    frames.push(RegionFrame { preferred_points: 135, ..sidebar() }.overlapping().hidden_at_start(!shows_sidebar));
    frames.push(toolbar_of_width(toolbar_width).overlapping().hidden_at_start(!shows_toolbar));
    frames.push(window());

    frames
}

pub(crate) fn node_frames(kind: NodeEditorKind, workspace_id: &str) -> Vec<RegionFrame> {
    let compositing = kind == NodeEditorKind::Compositor && workspace_id == "compositing";
    let mut frames = vec![header()];

    frames.extend(asset_shelf_pair(compositing));

    let node_sidebar = if compositing { sidebar().sized(450) } else { sidebar() };

    frames.push(node_sidebar.overlapping().hidden_at_start(!compositing));
    frames.push(toolbar().overlapping().hidden_at_start(true));
    frames.push(window());

    frames
}

pub(crate) fn animation_frames(kind: AnimationEditorKind, workspace_id: &str) -> Vec<RegionFrame> {
    let opened = kind == AnimationEditorKind::DopeSheet && workspace_id == "animation";
    let channels_points = if opened { 260 } else { CHANNELS_POINTS };

    vec![
        header(),
        footer().hidden_at_start(!opened),
        channels(channels_points).hidden_at_start(!opened),
        sidebar().hidden_at_start(!opened),
        window(),
    ]
}

pub(crate) fn timeline_frames() -> Vec<RegionFrame> {
    vec![
        header(),
        footer().hidden_at_start(true),
        channels(CHANNELS_POINTS).hidden_at_start(true),
        sidebar().hidden_at_start(true),
        window(),
    ]
}

pub(crate) fn media_frames(editor: MediaEditorKind) -> Vec<RegionFrame> {
    match editor {
        MediaEditorKind::Sequencer => vec![
            header(),
            tool_header().hidden_at_start(true),
            footer().hidden_at_start(true),
            scrubbing(),
            toolbar().overlapping().hidden_at_start(true),
            channels(CHANNELS_POINTS).hidden_at_start(true),
            sidebar().overlapping().hidden_at_start(true),
            preview(RegionAlignment::Top),
            window(),
        ],
        MediaEditorKind::Clip => vec![
            header(),
            channels(CHANNELS_POINTS).hidden_at_start(true),
            tool_panels().hidden_at_start(true),
            sidebar().hidden_at_start(true),
            preview(RegionAlignment::None),
            window(),
        ],
    }
}

pub(crate) fn file_browser_frames() -> Vec<RegionFrame> {
    vec![
        header(),
        toolbar().hidden_at_start(true),
        RegionFrame::new(RegionType::Ui, RegionAlignment::Top, FILE_PATH_BAR_POINTS).sized(FILE_PATH_BAR_POINTS),
        RegionFrame::new(RegionType::Execute, RegionAlignment::Bottom, FILE_EXECUTE_POINTS).hidden_at_start(true),
        RegionFrame::new(RegionType::ToolProps, RegionAlignment::Right, FILE_TOOL_PROPS_POINTS).hidden_at_start(true),
        window(),
    ]
}

pub(crate) fn preferences_frames(area_width_points: Option<f32>) -> Vec<RegionFrame> {
    let narrow_below = PREFERENCES_NARROW_AREA_NAVIGATION_WIDTHS * PREFERENCES_NAVIGATION_POINTS as f32;
    let narrow = area_width_points.is_some_and(|width| width > 0.0 && width < narrow_below);
    let navigation = RegionFrame::new(RegionType::Ui, RegionAlignment::Left, PREFERENCES_NAVIGATION_POINTS);

    vec![
        RegionFrame::new(RegionType::Header, RegionAlignment::Bottom, HEADER_SIZE_POINTS),
        if narrow { navigation.sized(PREFERENCES_NARROW_NAVIGATION_POINTS) } else { navigation },
        RegionFrame::new(RegionType::Execute, RegionAlignment::Bottom, HEADER_SIZE_POINTS)
            .splitting_previous()
            .without_user_resize()
            .hidden_at_start(true),
        window(),
    ]
}

pub(crate) fn bar_frames() -> Vec<RegionFrame> {
    vec![bar_header()]
}

pub(crate) fn window_frames() -> Vec<RegionFrame> {
    vec![window()]
}

pub(crate) fn header_and_window_frames() -> Vec<RegionFrame> {
    vec![header(), window()]
}

pub(crate) fn properties_frames(workspace_id: &str) -> Vec<RegionFrame> {
    vec![header(), navigation_bar(workspace_id), window()]
}

pub(crate) fn text_frames(workspace_id: &str) -> Vec<RegionFrame> {
    vec![header(), footer().hidden_at_start(workspace_id != "scripting"), sidebar().hidden_at_start(true), window()]
}

pub(crate) fn info_frames(workspace_id: &str) -> Vec<RegionFrame> {
    vec![header().hidden_at_start(workspace_id == "scripting"), window()]
}

pub(crate) fn spreadsheet_frames() -> Vec<RegionFrame> {
    vec![
        header(),
        footer(),
        RegionFrame::new(RegionType::Tools, RegionAlignment::Left, SPREADSHEET_DATASETS_POINTS),
        sidebar().hidden_at_start(true),
        window(),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::layout::toolbar_width_rule::{ToolbarArrangement, toolbar_arrangement_of};

    fn toolbar_points(workspace_id: &str) -> i32 {
        let toolbar = toolbar_of_width(viewport_toolbar_start_of(workspace_id));

        toolbar.size_points.max(toolbar.preferred_points)
    }

    #[test]
    fn the_sculpting_toolbar_starts_wide_enough_for_the_labelled_list() {
        assert_eq!(
            toolbar_arrangement_of(toolbar_points("sculpting") as f32),
            ToolbarArrangement { columns: 1, labelled: true },
            "the reference's Sculpting workspace opens its toolbar as one labelled column"
        );
        assert!(!toolbar_arrangement_of(toolbar_points("layout") as f32).labelled, "Layout opens as icons");
    }
}
