use crate::interface_region_content::melyth_region_properties::melyth_region_brush_subject::add_brush_card;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::data_browsers::collection_exporter_content::add_collection_exporters;
use melyth_interface::data_browsers::collection_importer_content::add_collection_importer;
use melyth_interface::panels::active_part_panel_context::{active_part_panel_states, scene_panel_states};
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::animated_action_rows::add_action_rows;
use melyth_interface::region::brush_texture_rows::add_brush_textures;
use melyth_interface::region::constraint_cards::add_constraint_cards;
use melyth_interface::region::custom_property_owners::shown_property_owners;
use melyth_interface::region::custom_property_reading::custom_properties_content;
use melyth_interface::region::image_form_content::{add_texture_image, empty_image_roots, output_colour_roots};
use melyth_interface::region::line_style_content::add_freestyle_content;
use melyth_interface::region::melyth_region_content::{
    COLLECTION_FLAG_ROWS, HIDDEN_ROWS, TEXTURE_OWNERS, WORLD_FAMILY, active_collection_name, add_part_content,
    armature_edit_tool_table, grease_pencil_tool_table, paint_owner_roots, paint_settings_name, part_facts_of, roots,
    scene_facts_of, viewport_mode_of,
};
use melyth_interface::region::melyth_region_data_blocks::add_data_block_choices;
use melyth_interface::region::melyth_region_key_states::add_decorators;
use melyth_interface::region::melyth_region_lists::engine_lists_of;
use melyth_interface::region::melyth_region_modifier_content::add_modifier_content;
use melyth_interface::region::melyth_region_node_modifier::add_node_modifier_content;
use melyth_interface::region::melyth_region_node_view::add_node_views;
use melyth_interface::region::melyth_region_physics_content::{add_physics_content, particle_owner_roots};
use melyth_interface::region::melyth_region_physics_lists::add_physics_card_lists;
use melyth_interface::region::melyth_region_previews::{PropertiesPreview, preview_picture_id};
use melyth_interface::region::melyth_region_scene_tab_roots::scene_tab_owner_roots;
use melyth_interface::region::melyth_region_texture_users::{TextureTab, add_texture_users};
use melyth_interface::region::melyth_region_widgets::{add_widget_content, paint_mode_of};
use melyth_interface::region::paint_curve_requests::add_paint_curves;
use melyth_interface::region::palette_requests::add_palette;
use melyth_interface::region::path_key_quoting::quoted;
use melyth_interface::region::pointer_pickers::{DATA_POINTER, TEXTURE_POINTER, add_pointer_pickers};
use melyth_interface::region::repeated_row_content::add_repeated_rows;
use melyth_interface::region::scene_curve_content::add_scene_curves;
use melyth_interface::region::shape_key_rows::shape_key_owner_roots;
use melyth_interface::region::strip_modifier_content::add_strip_modifier_content;
use melyth_interface::region::strip_tab_content::add_strip_tab_content;
use melyth_interface::region::stroke_brush_owner::{stroke_owner_roots, stroke_paint_root};
use melyth_interface::region::stroke_layer_reading::stroke_layer_reads;
use melyth_interface::region::unified_paint_owner::unified_row_roots;

pub fn properties_content_of(
    engine: &dyn SnapshotReads,
    part: Option<PartId>,
    chosen_texture_user: Option<&str>,
) -> PropertiesContent {
    let mode = viewport_mode_of(engine);
    let object = part.and_then(|id| engine.object_facts(id));
    let tool_table = grease_pencil_tool_table(engine)
        .or_else(|| armature_edit_tool_table(mode, object.as_ref()))
        .unwrap_or_else(|| mode.tool_panels_key());
    let mut content = PropertiesContent {
        tables: vec![("tool".to_owned(), tool_table.to_owned())].into(),
        hidden_rows: HIDDEN_ROWS.iter().map(|row| (*row).to_owned()).collect(),
        ..PropertiesContent::default()
    };
    let scene = engine.scene_facts();
    let physics = engine.physics_facts(part);
    let TextureTab { texture, slot_roots } =
        add_texture_users(engine, mode, part, physics.part.as_ref(), chosen_texture_user, &mut content);
    let engine_lists = engine_lists_of(engine, part, mode, physics.part.as_ref());

    if let Some(lists) = part.map(|id| engine.part_lists(id)) {
        content.stroke_layers = lists.stroke_layers;
        content.bone_collections = lists.bone_collections;
    }
    if let Some(lists) = &content.stroke_layers {
        let reads = stroke_layer_reads(lists).into_iter().map(|(path, shown)| (path.to_owned(), shown));

        content.local_values.extend(reads);
    }

    add_modifier_content(engine, part, mode, &mut content);
    add_node_modifier_content(engine, part, &mut content);

    let brush_subject = add_brush_card(engine, mode, &mut content);

    if let Some(settings) = paint_settings_name(mode) {
        content.row_roots = unified_row_roots(engine, &format!("scene.tool_settings.{settings}"));
    }
    if let Some(paint) = engine.mode_facts().grease_pencil_mode.and_then(stroke_paint_root) {
        content.row_roots = unified_row_roots(engine, paint);
    }

    add_decorators(engine, object.as_ref(), &mut content);

    add_physics_content(&physics, &mut content);
    add_physics_card_lists(physics.part.as_ref(), &mut content);
    add_node_views(engine, part, &mut content);
    add_data_block_choices(engine, (part, object.as_ref()), scene.as_ref(), &mut content);
    add_palette(engine, None, &mut content);
    add_brush_textures(engine, None, &mut content);
    if let Some(paint_mode) = paint_mode_of(mode) {
        add_paint_curves(engine, paint_mode, &mut content);
    }

    let facts = object.as_ref().map(part_facts_of);
    let recorded = active_part_panel_states(facts.as_ref(), mode, engine.mode_facts().mesh_select_mode);
    let scene_states = scene_panel_states(scene.as_ref().map(scene_facts_of).as_ref());

    content.states = PanelStateContext::of_recorded(
        recorded.base,
        &recorded.deviations,
        &scene_states,
        texture.as_ref().map(|shown| shown.subject.clone()),
    );
    if let Some(subject) = brush_subject {
        content.states = std::mem::take(&mut content.states).with_subject(subject);
    }

    add_collection_exporters(engine, &mut content);
    add_collection_importer(engine, &mut content);
    add_widget_content(engine, mode, None, texture.as_ref().map(|shown| shown.id), &mut content);
    add_scene_curves(engine, mode, part, &mut content);

    let mut owner_roots: Vec<(&str, String)> = vec![
        ("ToolSettings", "scene.tool_settings".to_owned()),
        ("DisplaySafeAreas", "scene.safe_areas".to_owned()),
        ("PreferencesExperimental", "Preferences.experimental".to_owned()),
        ("SceneRenderView", "scene.render.views.active".to_owned()),
        ("ParticleEdit", "scene.tool_settings.particle_edit".to_owned()),
        ("ParticleBrush", "scene.tool_settings.particle_edit.brush".to_owned()),
    ];

    owner_roots.extend(output_colour_roots(engine));
    if let Some(settings) = paint_settings_name(mode) {
        owner_roots.extend(paint_owner_roots(settings));
    }
    if engine.active_object_type() == Some(ObjectType::GreasePencil) {
        owner_roots.extend(stroke_owner_roots(engine.mode_facts().grease_pencil_mode));
    }
    if let Some(collection) = active_collection_name(engine) {
        let root = format!("collections[\"{}\"]", quoted(&collection));

        content.data_block_names.push(("collection".to_owned(), format!("{root}.name")));
        content
            .bare_paths
            .extend(COLLECTION_FLAG_ROWS.iter().map(|flag| (format!("collection:{flag}"), format!("{root}.{flag}"))));
        owner_roots.push(("collection:LayerCollection", root.clone()));
        owner_roots.push(("collection:Collection", root));
    }
    owner_roots.extend(slot_roots);
    if let Some(shown) = &texture {
        let root = format!("textures[\"{}\"]", quoted(&shown.name));

        content.data_block_names.push(("texture".to_owned(), format!("{root}.name")));
        content.pictures.push(("texture".to_owned(), preview_picture_id(PropertiesPreview::Texture(shown.id))));
        owner_roots.extend(add_texture_image(engine, &root, &mut content));
        owner_roots.extend(TEXTURE_OWNERS.iter().map(|owner| (*owner, root.clone())));
    }
    if let Some(found) = &object {
        let object_data = format!("objects[\"{}\"].data", quoted(&found.name));

        content.pointers.push((DATA_POINTER.to_owned(), object_data.clone()));
        add_part_content(found, &mut content, &mut owner_roots);
        owner_roots.extend(empty_image_roots(engine, found));
        owner_roots.push(("CameraStereoData", format!("{object_data}.stereo")));
        owner_roots.extend(part.map(|id| shape_key_owner_roots(engine, id)).unwrap_or_default());
    }

    if let Some(found) = physics.part.as_ref() {
        owner_roots.extend(particle_owner_roots(found));
    }
    if let Some(user) = content.chosen_texture_user.clone() {
        content.pointers.push((TEXTURE_POINTER.to_owned(), user));
    }

    content.owner_roots = roots(&owner_roots);
    content.owner_roots.extend(scene_tab_owner_roots(content.data_block_name_of(WORLD_FAMILY)));
    content.add_lists(engine_lists);
    add_freestyle_content(engine, &mut content);
    add_strip_tab_content(engine, &mut content);
    add_strip_modifier_content(engine, &mut content);
    add_pointer_pickers(engine, &mut content);
    add_constraint_cards(engine, &mut content);
    if let Some(found) = &object {
        add_repeated_rows(engine, found, &mut content);
    }

    let owners =
        shown_property_owners(engine, (part, object.as_ref()), scene.as_ref(), texture.as_ref().map(|shown| shown.id));

    add_action_rows(engine, &owners, &mut content);
    content.custom_properties = custom_properties_content(engine, owners);

    content
}
