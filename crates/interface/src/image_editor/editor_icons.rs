use crate::image_editor::image_area_settings::ShownChannels;
use crate::image_editor::image_editor_controls::{
    DUPLICATE_ICON, FRAME_ALL_ICON, GIZMO_ICON, IMAGE_ICON, ISLAND_ICON, MESH_EDGE_ICON, MESH_FACE_ICON,
    MESH_VERTEX_ICON, NEW_ICON, OPEN_ICON, OVERLAY_ICON, PAINT_MODE_ICON, PANEL_OPEN_ICON, PINNED_ICON,
    PROPORTIONAL_OFF_ICON, PROPORTIONAL_ON_ICON, RENDER_RESULT_ICON, SNAP_GRID_ICON, SNAP_INCREMENT_ICON,
    SNAP_OFF_ICON, SNAP_ON_ICON, SNAP_VERTEX_ICON, STICKY_ICON, SYNC_SELECT_ICON, UNLINK_ICON, UNPINNED_ICON,
    UV_EDGE_ICON, UV_FACE_ICON, UV_MAP_ICON, UV_VERTEX_ICON, VIEW_MODE_ICON, ZOOM_ICON,
};
use crate::image_editor::tool_column::tool_icons;
use crate::image_editor::uv_editor_tools::{SELECT_MODES, select_mode_icon};
use crate::image_editor_drawing::widget_icons::{
    CHECKED_ICON, NUMBER_LEFT_ARROW_ICON, NUMBER_RIGHT_ARROW_ICON, UNCHECKED_ICON,
};

const OTHER_ICONS: [&str; 8] =
    ["CAMERA_STEREO", "REMOVE", "SNAP_FACE", "RENDER_RESULT", "IMAGE", "MOD_MASK", "TRIA_UP", "TRIA_DOWN"];

pub fn image_editor_icons() -> Vec<&'static str> {
    let mut icons = vec![
        CHECKED_ICON,
        UNCHECKED_ICON,
        IMAGE_ICON,
        NEW_ICON,
        OPEN_ICON,
        UNLINK_ICON,
        PINNED_ICON,
        UNPINNED_ICON,
        GIZMO_ICON,
        OVERLAY_ICON,
        SYNC_SELECT_ICON,
        UV_VERTEX_ICON,
        UV_EDGE_ICON,
        UV_FACE_ICON,
        MESH_VERTEX_ICON,
        MESH_EDGE_ICON,
        MESH_FACE_ICON,
        ISLAND_ICON,
        STICKY_ICON,
        SNAP_OFF_ICON,
        SNAP_ON_ICON,
        SNAP_INCREMENT_ICON,
        SNAP_GRID_ICON,
        SNAP_VERTEX_ICON,
        DUPLICATE_ICON,
        PROPORTIONAL_OFF_ICON,
        PROPORTIONAL_ON_ICON,
        UV_MAP_ICON,
        ZOOM_ICON,
        FRAME_ALL_ICON,
        PANEL_OPEN_ICON,
        NUMBER_LEFT_ARROW_ICON,
        NUMBER_RIGHT_ARROW_ICON,
        VIEW_MODE_ICON,
        PAINT_MODE_ICON,
        RENDER_RESULT_ICON,
    ];

    icons.extend(ShownChannels::ALL.iter().map(|channels| channels.icon()));
    icons.extend(SELECT_MODES.into_iter().map(select_mode_icon));
    icons.extend(OTHER_ICONS);
    icons.extend(tool_icons());
    icons.sort_unstable();
    icons.dedup();

    icons
}
