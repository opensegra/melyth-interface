use crate::image_editor::image_editor_region::ImageEditorRegion;
use crate::screen::area_family::AreaFamily;
use crate::screen::interface_screen::InterfaceScreen;
use crate::screen::part_region::typed_part;
use crate::screen::screen_area_tree::ScreenEditor;
use crate::viewport_chrome::tool_slots::ToolEntry;
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_actions::keymap_requests::keymap_spaces::KeymapSpaces;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::editor_kind::EditorFamily;
use melyth_screen_values::screen_layout::editor_tool::ToolMember;
use melyth_screen_values::screen_layout::mode_keymaps::ActiveObjectData;
use melyth_screen_values::screen_layout::mode_keymaps::ModeKeymaps;
use melyth_screen_values::screen_layout::viewport_mode::EditedData;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;
use melyth_screen_values::workspace::pointer_keymaps::PointerKeymaps;
use std::collections::HashSet;

pub fn active_object_data(engine: &EngineSnapshot) -> ActiveObjectData {
    let active = engine.project().active_part().and_then(|id| engine.project().part(id));
    let edited = match active.map(|part| part.kind.object_type()) {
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

pub fn engine_mode_identifier(engine: &EngineSnapshot, shown: ViewportMode) -> &'static str {
    engine.project().active_grease_pencil_mode().map_or_else(|| shown.engine_mode(), |mode| mode.identifier())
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
            ActiveObjectData::GreasePencil => PointerKeymaps::tool_keymap(tool),
        });
    }

    ModeKeymaps::live(&named, engine_mode, active, tool)
}

pub fn polled_keymaps(mut live: HashSet<String>, screen: &InterfaceScreen) -> HashSet<String> {
    let area = screen.hovered_area().and_then(|area_id| screen.shown_area(area_id));
    let image = area.and_then(|area| typed_part::<ImageEditorRegion>(area.region()));

    if image.is_some_and(|image| !image.edits_masks()) {
        live.remove(KeymapSpaces::MASK_EDITING_KEYMAP);
    }

    live
}

pub fn active_keymaps(family: Option<AreaFamily>, mode: ViewportMode, tool: Option<&str>) -> HashSet<String> {
    live_keymaps(family, None, mode.engine_mode(), ActiveObjectData::Edited(EditedData::Mesh), tool)
}

pub fn member_of(entry: &ToolEntry) -> ToolMember {
    ToolMember::new(&entry.title, &entry.icon, entry.arrives.as_deref())
}
