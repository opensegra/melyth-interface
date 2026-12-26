use crate::animation_editors::animation_editors_region::AnimationEditorsRegion;
use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::interface_screen::InterfaceScreen;
use crate::screen::part_region::{PartRegion, typed_part};
use crate::screen::part_regions::media_part::MediaPartRegion;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::timeline::timeline_region::TimelineRegion;
use crate::viewport_chrome::tool_slots::ToolEntry;
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_actions::keymap_requests::keymap_spaces::KeymapSpaces;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::screen_layout::editor_kind::EditorFamily;
use melyth_screen_values::screen_layout::editor_tool::ToolMember;
use melyth_screen_values::screen_layout::mode_keymaps::ActiveObjectData;
use melyth_screen_values::screen_layout::mode_keymaps::ModeKeymaps;
use melyth_screen_values::screen_layout::viewport_mode::EditedData;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_screen_values::workspace::pointer_keymaps::PointerKeymaps;
use std::collections::HashSet;

const MARKERS_KEYMAP: &str = KeymapSpaces::ANIMATION[0];
const EDIT_MODE: &str = "EDIT";
const STROKE_EDIT_CONTEXT: &str = "EDIT_GREASE_PENCIL";

pub fn active_object_data(engine: &dyn SnapshotReads) -> ActiveObjectData {
    let edited = match engine.active_object_type() {
        Some(ObjectType::GreasePencil) => return ActiveObjectData::GreasePencil,
        Some(ObjectType::Curve) => EditedData::Curve,
        Some(ObjectType::Surface) => EditedData::Surface,
        Some(ObjectType::PointCloud) => EditedData::PointCloud,
        Some(ObjectType::Lattice) => EditedData::Lattice,
        Some(ObjectType::Metaball) => EditedData::Metaball,
        Some(ObjectType::Text) => EditedData::Text,
        Some(ObjectType::HairCurves) => EditedData::HairCurves,
        Some(ObjectType::Armature) => EditedData::Armature,
        _ => EditedData::Mesh,
    };

    ActiveObjectData::Edited(edited)
}

pub fn engine_mode_identifier(engine: &dyn SnapshotReads, shown: ViewportMode) -> &'static str {
    engine.mode_facts().grease_pencil_mode.map_or_else(|| shown.engine_mode(), |mode| mode.identifier())
}

fn stroke_tool_keymap(tool: &str, engine_mode: &str) -> String {
    let context_mode = if engine_mode == EDIT_MODE { STROKE_EDIT_CONTEXT } else { engine_mode };
    let context = PointerKeymaps::context_title(context_mode);
    let in_context = format!("{}{context}, {tool}", PointerKeymaps::TOOL_KEYMAP_PREFIX);

    if KeymapSpaces::is_recorded_tool_keymap(&in_context) { in_context } else { PointerKeymaps::tool_keymap(tool) }
}

pub fn live_keymaps(
    family: Option<AreaFamily>,
    hovered: Option<&ScreenEditor>,
    engine_mode: &str,
    active: ActiveObjectData,
    tool: Option<&str>,
) -> HashSet<String> {
    let editor = hovered.map(ScreenEditor::family).or(family).and_then(AreaFamily::editor_family);
    let mut named: HashSet<String> = editor.map(EditorFamily::keymaps).unwrap_or_default().into_iter().collect();

    if family == Some(AreaFamily::Viewport)
        && let Some(tool) = tool
    {
        named.insert(match active {
            ActiveObjectData::Edited(edited) => PointerKeymaps::tool_keymap_in(
                tool,
                ViewportMode::from_engine_mode(engine_mode).unwrap_or(ViewportMode::Object),
                edited,
            ),
            ActiveObjectData::GreasePencil => stroke_tool_keymap(tool, engine_mode),
        });
    }

    ModeKeymaps::live(&named, engine_mode, active, tool)
}

fn is_over_markers(region: &dyn PartRegion) -> bool {
    typed_part::<AnimationEditorsRegion>(region)
        .map(AnimationEditorsRegion::pointer_is_over_markers)
        .or_else(|| typed_part::<TimelineRegion>(region).map(TimelineRegion::pointer_is_over_markers))
        .or_else(|| typed_part::<MediaPartRegion>(region).map(|media| media.region.pointer_is_over_markers()))
        .unwrap_or(false)
}

pub fn polled_keymaps(mut live: HashSet<String>, screen: &InterfaceScreen) -> HashSet<String> {
    let area = screen.hovered_area().and_then(|area_id| screen.shown_area(area_id));
    let image = area.and_then(|area| typed_part::<ImageEditorRegion>(area.region()));

    if !area.is_some_and(|area| is_over_markers(area.region())) {
        live.remove(MARKERS_KEYMAP);
    }
    if image.is_some_and(|image| !image.edits_masks()) {
        live.remove(KeymapSpaces::MASK_EDITING_KEYMAP);
    }
    if let Some(media) = area.and_then(|area| typed_part::<MediaPartRegion>(area.region())) {
        for unread in media.region.unread_keymaps() {
            live.remove(*unread);
        }
    }

    live
}

pub fn active_keymaps(family: Option<AreaFamily>, mode: ViewportMode, tool: Option<&str>) -> HashSet<String> {
    live_keymaps(family, None, mode.engine_mode(), ActiveObjectData::Edited(EditedData::Mesh), tool)
}

pub fn member_of(entry: &ToolEntry) -> ToolMember {
    ToolMember::new(&entry.title, &entry.icon, entry.arrives.as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trim_tool_reads_its_own_keymap_in_draw_mode() {
        assert_eq!(stroke_tool_keymap("Trim", "PAINT_GREASE_PENCIL"), "3D View Tool: Paint Grease Pencil, Trim");
        assert_eq!(stroke_tool_keymap("Pen", "EDIT"), "3D View Tool: Edit Grease Pencil, Pen");
        assert_eq!(stroke_tool_keymap("Cursor", "PAINT_GREASE_PENCIL"), PointerKeymaps::tool_keymap("Cursor"));
    }
}
