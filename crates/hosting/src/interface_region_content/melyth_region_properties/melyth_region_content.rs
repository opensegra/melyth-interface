use crate::interface_region_content::melyth_region_properties::melyth_region_brush_subject::add_brush_card;
use crate::interface_region_content::unified_paint_owner::unified_row_roots;
use melyth_action_values::document::part::id::PartId;
use melyth_interface::region::path_key_quoting::quoted;
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::melyth_region_content::{
    COLLECTION_FLAG_ROWS, HIDDEN_ROWS, PAINT_MODE_OWNERS, TEXTURE_OWNERS, WORLD_FAMILY, add_part_content,
    grease_pencil_tool_table, paint_settings_name, part_facts_of, roots, scene_facts_of, viewport_mode_of,
};
use melyth_interface::region::melyth_region_data_blocks::add_data_block_choices;
use melyth_interface::region::melyth_region_key_states::add_decorators;
use melyth_interface::region::melyth_region_lists::engine_lists_of;
use melyth_interface::region::melyth_region_modifier_content::add_modifier_content;
use melyth_interface::region::melyth_region_node_modifier::add_node_modifier_content;
use melyth_interface::region::melyth_region_node_view::add_node_views;
use melyth_interface::region::melyth_region_physics_content::add_physics_content;
use melyth_interface::region::melyth_region_physics_lists::add_physics_card_lists;
use melyth_interface::region::melyth_region_previews::{PropertiesPreview, preview_picture_id};
use melyth_interface::region::melyth_region_scene_tab_roots::scene_tab_owner_roots;
use melyth_interface::region::melyth_region_texture_users::add_texture_users;
use melyth_interface::region::melyth_region_widgets::add_widget_content;
use melyth_interface::panels::active_part_panel_context::{active_part_panel_states, scene_panel_states};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn properties_content_of(
    engine: &EngineSnapshot,
    part: Option<PartId>,
    chosen_texture_user: Option<&str>,
) -> PropertiesContent {
    let mode = viewport_mode_of(engine);
    let tool_table = grease_pencil_tool_table(engine).unwrap_or_else(|| mode.tool_panels_key());
    let mut content = PropertiesContent {
        tables: vec![("tool".to_owned(), tool_table.to_owned())].into(),
        hidden_rows: HIDDEN_ROWS.iter().map(|row| (*row).to_owned()).collect(),
        ..PropertiesContent::default()
    };
    let physics = engine.physics_facts(part);
    let texture = add_texture_users(engine, mode, part, chosen_texture_user, &mut content);
    let engine_lists = engine_lists_of(engine, part, mode, physics.part.as_ref());

    add_modifier_content(engine, part, mode, &mut content);
    add_node_modifier_content(engine, part, &mut content);

    let brush_subject = add_brush_card(engine, mode, &mut content);

    if let Some(settings) = paint_settings_name(mode) {
        content.row_roots = unified_row_roots(engine, &format!("scene.tool_settings.{settings}"));
    }

    add_decorators(engine, part, &mut content);

    add_physics_content(&physics, &mut content);
    add_physics_card_lists(physics.part.as_ref(), &mut content);
    add_node_views(engine, part, &mut content);
    add_data_block_choices(engine, part, &mut content);

    let project = engine.project();
    let facts = part.and_then(|found| part_facts_of(engine, found));
    let recorded = active_part_panel_states(facts.as_ref(), mode, project.mesh_select_mode());
    let scene_states = scene_panel_states(scene_facts_of(engine).as_ref());

    content.states = PanelStateContext::of_recorded(
        recorded.base,
        &recorded.deviations,
        &scene_states,
        texture.as_ref().map(|shown| shown.subject.clone()),
    );
    if let Some(subject) = brush_subject {
        content.states = std::mem::take(&mut content.states).with_subject(subject);
    }

    add_widget_content(engine, mode, texture.as_ref().map(|shown| shown.id), &mut content);

    let mut owner_roots: Vec<(&str, String)> = vec![
        ("ToolSettings", "scene.tool_settings".to_owned()),
        ("DisplaySafeAreas", "scene.safe_areas".to_owned()),
        ("SceneRenderView", "scene.render.views.active".to_owned()),
    ];

    if let Some(settings) = paint_settings_name(mode) {
        let paint = format!("scene.tool_settings.{settings}");

        owner_roots.extend(PAINT_MODE_OWNERS.iter().map(|owner| (*owner, paint.clone())));
        owner_roots.extend([
            ("texture:TextureSlot", format!("{paint}.brush.texture_slot")),
            ("Brush", format!("{paint}.brush")),
            ("BrushTextureSlot", format!("{paint}.brush.texture_slot")),
            ("UnifiedPaintSettings", format!("{paint}.unified_paint_settings")),
            ("MeshAutomaskingSettings", format!("{paint}.mesh_automasking_settings")),
        ]);
    }
    if let Some(collection) = project.active_collection_id().and_then(|id| project.collections().by_id(id)) {
        let root = format!("collections[\"{}\"]", quoted(&collection.name));

        content.data_block_names.push(("collection".to_owned(), format!("{root}.name")));
        content
            .bare_paths
            .extend(COLLECTION_FLAG_ROWS.iter().map(|flag| (format!("collection:{flag}"), format!("{root}.{flag}"))));
        owner_roots.push(("collection:Collection", root));
    }
    if let Some(shown) = &texture {
        let root = format!("textures[\"{}\"]", quoted(&shown.name));

        content.data_block_names.push(("texture".to_owned(), format!("{root}.name")));
        content.pictures.push(("texture".to_owned(), preview_picture_id(PropertiesPreview::Texture(shown.id))));
        owner_roots.extend(TEXTURE_OWNERS.iter().map(|owner| (*owner, root.clone())));
    }
    if let Some(part) = part {
        add_part_content(engine, part, &mut content, &mut owner_roots);
        if let Some(found) = project.parts().by_id(part) {
            let object_data = format!("objects[\"{}\"].data", quoted(&found.name));

            owner_roots.push(("CameraStereoData", format!("{object_data}.stereo")));
        }
    }

    content.owner_roots = roots(&owner_roots);
    content.owner_roots.extend(scene_tab_owner_roots(content.data_block_name_of(WORLD_FAMILY)));
    content.add_lists(engine_lists);

    content
}
