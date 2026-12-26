use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::melyth_brush_shelf::{brush_shelf_content, brush_shelf_spec};
use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::popup::viewport_shelf::viewport_shelf_content;
use melyth_interface::screen::melyth_popup_hosted::spec_rect;
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface_draw::point_rect::PointRect;

use crate::ffi_editor_snapshots::melyth_brush_shelf::{apply_brush_shelf_command, prepare_viewport_shelf};
use crate::ffi_host::melyth_engine::MelythEngine;

pub fn brush_shelf_popover_spec(
    melyth: &mut MelythEngine,
    hosts: &mut ScreenHosts,
    anchor: PointRect,
    confine: PointRect,
) -> Option<PopupSpec> {
    prepare_viewport_shelf(&mut melyth.engine);

    let snapshot = melyth.engine.published_snapshot();
    let content = brush_shelf_content(&*snapshot)?;
    let view = hosts.shelf_view(&content.id, content.default_preview_size as f32).clone();

    Some(PopupSpec {
        anchor: spec_rect(anchor),
        confine: spec_rect(confine),
        placement: PopupPlacement::CentredOnAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::AssetShelf(brush_shelf_spec(&*snapshot, &content, &view)),
    })
}

pub fn applied_brush_shelf_pick(melyth: &mut MelythEngine, hosts: &mut ScreenHosts, pick: &ShelfPick) -> bool {
    let Some(content) = viewport_shelf_content(&*melyth.engine.published_snapshot()) else { return false };

    let preview_points = content.default_preview_size as f32;
    let mut moved = hosts.shelf_view(&content.id, preview_points).clone();
    let applied = apply_brush_shelf_command(&mut melyth.engine, pick, &mut moved);

    *hosts.shelf_view(&content.id, preview_points) = moved;
    hosts.note_shelf_view_changed();

    applied
}
