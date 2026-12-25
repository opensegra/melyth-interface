use crate::node_editor::node_editor_snapshot::{DataBlockTemplate, ListedBlock, TextureTreeKind};
use crate::node_editor::node_row_snapshot::ReferenceKind;
use crate::view_state::node_editor_place::NodeEditorPlace;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::scripting::texture::node::group_id::TextureNodeGroupId;
use melyth_action_values::scripting::texture::node::tree::TextureNodeTree;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_foundation::data_block_store::Store;
use melyth_nodes_core::node_editor_display::drawn_tree::DrawnNodes;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::select_core::paint_brush_edits::PaintBrushReads;
use melyth_scripting_core::texture_node_drawing::texture_tree_drawing::texture_tree_drawing;

pub const WORLD_TAKES_NO_TEXTURE: &str =
    "Texture Type ▸ World takes no texture: the reference resolves a texture only from a brush or a line style.";
pub const BRUSH_HAS_NO_TEXTURE: &str = "The active brush has no texture.";
pub const LINE_STYLE_HAS_NO_TEXTURE: &str = "The active line style has no texture slot.";
pub const USE_NODES_IS_OFF: &str = "Turn Use Nodes on to draw this texture with its own node tree.";

pub fn brush_texture(engine: &(impl EngineReads + ?Sized)) -> Option<TextureId> {
    let sculpting = engine.project().active_paint_mode() == Some(PaintMode::Sculpt);
    let mode = if sculpting { PaintMode::Sculpt } else { PaintMode::TexturePaint };
    let named = engine.active_paint_brush(mode).texture?;

    engine.project().textures().iter().find(|texture| texture.name == named).map(|texture| texture.id)
}

pub fn line_style_texture(engine: &(impl EngineReads + ?Sized)) -> Option<TextureId> {
    let project = engine.project();
    let scene = project.active_scene()?;
    let line_style = scene.view_layers.get(scene.active_view_layer)?.freestyle.active()?.line_style?;
    let found = project.line_styles().by_id(line_style)?;
    let slot = found.active_texture_slot?;

    found.texture_slots.get(slot).and_then(|held| held.texture)
}

pub fn texture_of_place(engine: &(impl EngineReads + ?Sized), place: &NodeEditorPlace) -> Option<TextureId> {
    match place.texture_kind {
        TextureTreeKind::World => None,
        TextureTreeKind::Brush => brush_texture(engine),
        TextureTreeKind::LineStyle => line_style_texture(engine),
    }
}

pub fn texture_tree_of_place<'engine>(
    engine: &'engine (impl EngineReads + ?Sized),
    place: &NodeEditorPlace,
) -> Option<&'engine TextureNodeTree> {
    if let Some(group) = place.path.last() {
        return engine.project().texture_node_groups().by_id(TextureNodeGroupId(*group)).map(|held| &held.tree);
    }

    let texture = texture_of_place(engine, place)?;
    let found = engine.project().textures().by_id(texture)?;

    found.common.use_nodes.then_some(found.node_tree.as_ref()).flatten()
}

pub fn texture_node_drawing(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<DrawnNodes> {
    texture_tree_of_place(engine, place).map(texture_tree_drawing)
}

pub fn texture_use_nodes(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<bool> {
    let texture = texture_of_place(engine, place)?;

    engine.project().textures().by_id(texture).map(|held| held.common.use_nodes)
}

pub fn texture_data_block(engine: &EngineSnapshot, place: &NodeEditorPlace) -> DataBlockTemplate {
    let listed: Store<ListedBlock> = engine
        .project()
        .textures()
        .iter()
        .map(|texture| ListedBlock { id: texture.id.0, name: texture.name.clone(), fake_user: false })
        .collect();
    let current = texture_of_place(engine, place).and_then(|texture| listed.by_id(texture.0).cloned());

    DataBlockTemplate {
        kind: ReferenceKind::Texture,
        current,
        candidates: listed.into_vec(),
        new_arrives: None,
        locked: place.pinned || place.texture_kind == TextureTreeKind::World,
    }
}

pub fn texture_notice(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<String> {
    if place.texture_kind == TextureTreeKind::World {
        return Some(WORLD_TAKES_NO_TEXTURE.to_owned());
    }

    if texture_of_place(engine, place).is_none() {
        return Some(match place.texture_kind {
            TextureTreeKind::Brush => BRUSH_HAS_NO_TEXTURE.to_owned(),
            _ => LINE_STYLE_HAS_NO_TEXTURE.to_owned(),
        });
    }

    texture_use_nodes(engine, place).is_some_and(|uses| !uses).then(|| USE_NODES_IS_OFF.to_owned())
}
