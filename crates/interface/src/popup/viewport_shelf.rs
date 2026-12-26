use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::melyth_brush_shelf::{brush_shelf_content, brush_shelf_spec};
use crate::popup::melyth_shelf_spec::shelf_spec_of;
use crate::popup::shelf_listing::listed_shelf_entries;
use crate::popup::shelf_view::ShelfView;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

pub const POSE_SHELF: &str = "VIEW3D_AST_pose_library";
const POSE_ACTION: &str = "Applying a pose";
const POSE_PREVIEW_POINTS: f64 = 64.0;

pub fn pose_shelf_content() -> AssetShelfContent {
    AssetShelfContent {
        id: POSE_SHELF.to_owned(),
        entries: Vec::new(),
        active_name: None,
        arrives: String::new(),
        is_shown_at_first: false,
        action: POSE_ACTION.to_owned(),
        default_preview_size: POSE_PREVIEW_POINTS,
        drag_prefix: None,
    }
}

pub fn is_shelf_shown_at_first(shelf: &str) -> bool {
    shelf != POSE_SHELF
}

pub fn viewport_shelf_content(engine: &dyn SnapshotReads) -> Option<AssetShelfContent> {
    if engine.mode_facts().mode == ObjectMode::Pose {
        return Some(pose_shelf_content());
    }

    brush_shelf_content(engine)
}

pub fn viewport_shelf_spec(
    engine: &dyn SnapshotReads,
    content: &AssetShelfContent,
    view: &ShelfView,
) -> AssetShelfSpec {
    if content.id != POSE_SHELF {
        return brush_shelf_spec(engine, content, view);
    }

    let mut spec = shelf_spec_of(engine, content, None, view);

    spec.list_assets(listed_shelf_entries(engine));

    spec
}
