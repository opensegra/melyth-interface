use crate::node_editor::node_editor_snapshot::{DataBlockTemplate, ListedBlock, TextureTreeKind};
use crate::node_editor::node_row_snapshot::ReferenceKind;
use crate::view_state::node_editor_place::NodeEditorPlace;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::scripting::texture::node::group_id::TextureNodeGroupId;
use melyth_action_values::scripting::texture::node::tree::TextureNodeTree;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_foundation::data_block_store::Store;
use melyth_action_values::node_editor::drawn_tree::DrawnNodes;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::rigging::object::kind::ObjectMode;

pub const WORLD_TAKES_NO_TEXTURE: &str =
    "Texture Type ▸ World takes no texture: the reference resolves a texture only from a brush or a line style.";
pub const BRUSH_HAS_NO_TEXTURE: &str = "The active brush has no texture.";
pub const LINE_STYLE_HAS_NO_TEXTURE: &str = "The active line style has no texture slot.";
pub const USE_NODES_IS_OFF: &str = "Turn Use Nodes on to draw this texture with its own node tree.";

pub fn brush_texture(engine: &(impl SnapshotReads + ?Sized)) -> Option<TextureId> {
    let sculpting = engine.mode_facts().mode == ObjectMode::Sculpt;
    let mode = if sculpting { PaintMode::Sculpt } else { PaintMode::TexturePaint };
    let named = engine.active_brush(mode)?.texture?;

    engine.textures().into_iter().find(|texture| texture.name == named).map(|texture| texture.id)
}

pub fn texture_of_place(engine: &(impl SnapshotReads + ?Sized), place: &NodeEditorPlace) -> Option<TextureId> {
    match place.texture_kind {
        TextureTreeKind::World => None,
        TextureTreeKind::Brush => brush_texture(engine),
        TextureTreeKind::LineStyle => engine.active_line_style_texture(),
    }
}

pub fn texture_tree_of_place<'engine>(
    engine: &'engine (impl SnapshotReads + ?Sized),
    place: &NodeEditorPlace,
) -> Option<&'engine TextureNodeTree> {
    if let Some(group) = place.path.last() {
        return engine.texture_node_group(TextureNodeGroupId(*group)).map(|held| &held.tree);
    }

    let texture = texture_of_place(engine, place)?;
    let found = engine.texture(texture)?;

    found.common.use_nodes.then_some(found.node_tree.as_ref()).flatten()
}

pub fn texture_node_drawing(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<DrawnNodes> {
    texture_tree_of_place(engine, place).map(|tree| engine.texture_tree_drawing(tree))
}

pub fn texture_use_nodes(engine: &EngineSnapshot, place: &NodeEditorPlace) -> Option<bool> {
    let texture = texture_of_place(engine, place)?;

    engine.texture(texture).map(|held| held.common.use_nodes)
}

pub fn texture_data_block(engine: &EngineSnapshot, place: &NodeEditorPlace) -> DataBlockTemplate {
    let listed: Store<ListedBlock> = engine
        .textures()
        .into_iter()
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
