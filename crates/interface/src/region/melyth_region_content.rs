use crate::panels::properties_content::{ListContent, PropertiesContent, StackEntry};
use crate::region::melyth_region_previews::{PropertiesPreview, preview_picture_id};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyValue;
use crate::region::path_key_quoting::quoted;
use melyth_foundation::names::variant_names::variant_name;
use melyth_operators::properties_data_core::active_part_panel_context::{
    ActivePartPanelFacts, PanelObjectKind, ScenePanelFacts,
};
use melyth_operators::properties_data_core::itasc_panel_state::ItascPanelState;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

pub const WORLD_FAMILY: &str = "world";

pub const OBJECT_DATA_OWNERS: [&str; 20] = [
    "Mesh",
    "Camera",
    "Light",
    "PointLight",
    "SpotLight",
    "AreaLight",
    "SunLight",
    "Curve",
    "SurfaceCurve",
    "TextCurve",
    "Lattice",
    "MetaBall",
    "Curves",
    "Volume",
    "Armature",
    "LightProbe",
    "LightProbeSphere",
    "LightProbePlane",
    "LightProbeVolume",
    "PointCloud",
];

pub const TEXTURE_OWNERS: [&str; 11] = [
    "Texture",
    "BlendTexture",
    "CloudsTexture",
    "DistortedNoiseTexture",
    "ImageTexture",
    "MagicTexture",
    "MarbleTexture",
    "MusgraveTexture",
    "StucciTexture",
    "VoronoiTexture",
    "WoodTexture",
];

pub const PAINT_MODE_OWNERS: [&str; 4] = ["Paint", "Sculpt", "VertexPaint", "ImagePaint"];

pub const HIDDEN_ROWS: [&str; 1] = ["MaterialSlot.link"];

pub const COLLECTION_FLAG_ROWS: [&str; 3] = ["exclude", "holdout", "indirect_only"];

pub const OBJECT_MOTION_PATH_PANELS: [&str; 2] = ["OBJECT_PT_motion_paths", "OBJECT_PT_motion_paths_display"];

pub const ARMATURE_MOTION_PATH_PANELS: [&str; 2] = ["DATA_PT_motion_paths", "DATA_PT_motion_paths_display"];

pub const GREASE_PENCIL_MATERIAL_TAB: &str = "material.grease_pencil";

pub const GREASE_PENCIL_DATA_PANELS: [&str; 4] = [
    "DATA_PT_grease_pencil_onion_skinning",
    "DATA_PT_grease_pencil_onion_skinning_custom_colors",
    "DATA_PT_grease_pencil_onion_skinning_display",
    "DATA_PT_grease_pencil_settings",
];

pub const GREASE_PENCIL_LAYER_PANELS: [&str; 1] = ["DATA_PT_grease_pencil_layers"];

pub const GREASE_PENCIL_LAYER_GROUP_PANELS: [&str; 1] = ["DATA_PT_grease_pencil_layer_group_display"];

pub const GREASE_PENCIL_STYLE_PANELS: [&str; 4] = [
    "MATERIAL_PT_gpencil_strokecolor",
    "MATERIAL_PT_gpencil_random",
    "MATERIAL_PT_gpencil_fillcolor",
    "MATERIAL_PT_gpencil_settings",
];

pub fn viewport_mode_of(engine: &EngineSnapshot) -> ViewportMode {
    let project = engine.project();

    if !project.editing().is_empty() {
        ViewportMode::Edit
    } else if !project.weight_painting().is_empty() {
        ViewportMode::WeightPaint
    } else if !project.sculpting().is_empty() {
        ViewportMode::Sculpt
    } else if !project.vertex_painting().is_empty() {
        ViewportMode::VertexPaint
    } else if !project.texture_painting().is_empty() {
        ViewportMode::TexturePaint
    } else if !project.posing().is_empty() {
        ViewportMode::Pose
    } else if !project.curves_sculpting().is_empty() {
        ViewportMode::SculptCurves
    } else {
        ViewportMode::Object
    }
}

pub fn grease_pencil_tool_table(engine: &EngineSnapshot) -> Option<&'static str> {
    let moded = engine.project().grease_pencil_mode().as_ref()?;
    let named = variant_name(&moded.mode)?;

    ViewportMode::grease_pencil_tool_panels_key(&named)
}

pub fn paint_settings_name(mode: ViewportMode) -> Option<&'static str> {
    match mode {
        ViewportMode::Sculpt => Some("sculpt"),
        ViewportMode::VertexPaint => Some("vertex_paint"),
        ViewportMode::WeightPaint => Some("weight_paint"),
        ViewportMode::TexturePaint => Some("image_paint"),
        ViewportMode::Object | ViewportMode::Edit | ViewportMode::Pose | ViewportMode::SculptCurves => None,
    }
}

pub fn panel_kind_of(engine: &EngineSnapshot, part_id: PartId) -> Option<PanelObjectKind> {
    let found = engine.project().parts().by_id(part_id)?;
    let kind = &found.kind;

    let panel_kind = if kind.is_mesh() {
        PanelObjectKind::Mesh
    } else if kind.is_empty() {
        PanelObjectKind::Empty { displays_image: found.is_image_empty() }
    } else if kind.camera().is_some() {
        PanelObjectKind::Camera
    } else if kind.light().is_some() {
        PanelObjectKind::Light
    } else if kind.is_curve() {
        PanelObjectKind::Curve
    } else if kind.is_text() {
        PanelObjectKind::Text
    } else if kind.curve().is_some() {
        PanelObjectKind::Surface
    } else if kind.is_point_cloud() {
        PanelObjectKind::PointCloud
    } else if kind.is_lattice() {
        PanelObjectKind::Lattice
    } else if kind.is_metaball() {
        PanelObjectKind::Metaball
    } else if kind.is_hair_curves() {
        PanelObjectKind::HairCurves
    } else if kind.is_volume() {
        PanelObjectKind::Volume
    } else if kind.is_armature() {
        PanelObjectKind::Armature
    } else {
        PanelObjectKind::LightProbe
    };

    Some(panel_kind)
}

pub fn part_facts_of(engine: &EngineSnapshot, part_id: PartId) -> Option<ActivePartPanelFacts> {
    let project = engine.project();
    let part = project.parts().by_id(part_id)?;
    let kind = &part.kind;
    let curve = kind.curve().and_then(|id| project.curve(id));

    Some(ActivePartPanelFacts {
        kind: panel_kind_of(engine, part_id)?,
        has_parent: part.parent.is_some(),
        rotation_mode: variant_name(&part.rotation.mode).unwrap_or_default(),
        light_type: kind.light().and_then(|id| project.light(id)).and_then(|light| variant_name(&light.light_type)),
        camera_type: kind
            .camera()
            .and_then(|id| project.camera(id))
            .and_then(|camera| variant_name(&camera.camera_type)),
        curve_bevel_mode: curve
            .and_then(|found| variant_name(&found.settings.bevel_mode))
            .map(|mode| mode.to_uppercase()),
        curve_dimensions: curve.map(|found| if found.settings.is_3d { "3D" } else { "2D" }.to_owned()),
        probe_type: kind
            .light_probe()
            .and_then(|id| project.light_probe(id))
            .and_then(|probe| variant_name(&probe.probe_type))
            .map(|probe_type| probe_type.to_uppercase()),
        itasc: part.pose.as_deref().and_then(ItascPanelState::of),
    })
}

pub fn scene_facts_of(engine: &EngineSnapshot) -> Option<ScenePanelFacts> {
    let scene = engine.project().active_scene()?;
    let is_on = |owner: &str, identifier: &str| {
        matches!(scene.render.value(owner, identifier), Some(PropertyValue::Boolean(true)))
    };

    Some(ScenePanelFacts {
        render_engine: variant_name(&scene.render_engine).unwrap_or_default(),
        writes_movie: matches!(
            scene.render.value("ImageFormatSettings", "media_type"),
            Some(PropertyValue::Choice(media)) if media == "VIDEO"
        ),
        uses_freestyle: is_on("RenderSettings", "use_freestyle"),
        uses_multiview: is_on("RenderSettings", "use_multiview"),
    })
}

pub fn roots(entries: &[(&str, String)]) -> Vec<(String, String)> {
    entries.iter().map(|(key, root)| ((*key).to_owned(), root.clone())).collect()
}

pub fn stack_entry(name: &str, type_identifier: &str, struct_name: &str, stack_path: String) -> StackEntry {
    StackEntry {
        name: name.to_owned(),
        type_identifier: type_identifier.to_owned(),
        struct_name: struct_name.to_owned(),
        path: format!("{stack_path}[\"{}\"]", quoted(name)),
    }
}

pub fn add_part_content(
    engine: &EngineSnapshot,
    part_id: PartId,
    content: &mut PropertiesContent,
    owner_roots: &mut Vec<(&str, String)>,
) {
    let project = engine.project();
    let Some(part) = project.parts().by_id(part_id) else { return };

    let object = format!("objects[\"{}\"]", quoted(&part.name));
    let object_data = format!("{object}.data");

    content.tables.push(("data".to_owned(), part.kind.data_tab().to_owned()));
    content
        .data_block_names
        .extend([("object".to_owned(), format!("{object}.name")), ("data".to_owned(), format!("{object_data}.name"))]);
    owner_roots.extend([
        ("Object", object.clone()),
        ("ObjectDisplay", format!("{object}.display")),
        ("CyclesObjectSettings", format!("{object}.cycles")),
        ("Pose", format!("{object}.pose")),
        ("Itasc", format!("{object}.pose.ik_param")),
        ("CameraDOFSettings", format!("{object_data}.dof")),
        ("VolumeDisplay", format!("{object_data}.display")),
        ("VolumeRender", format!("{object_data}.render")),
        ("MetaElement", format!("{object_data}.elements.active")),
    ]);
    owner_roots.extend(OBJECT_DATA_OWNERS.iter().map(|owner| (*owner, object_data.clone())));
    content.panel_roots.extend(
        OBJECT_MOTION_PATH_PANELS
            .iter()
            .map(|panel| ((*panel).to_owned(), format!("{object}.motion_path_settings")))
            .chain(
                ARMATURE_MOTION_PATH_PANELS
                    .iter()
                    .map(|panel| ((*panel).to_owned(), format!("{object}.pose.motion_path_settings"))),
            ),
    );
    if let Some(light) = part.kind.light() {
        content.pictures.push(("data".to_owned(), preview_picture_id(PropertiesPreview::Light(light.0))));
    }
    if part.kind.grease_pencil().is_some() {
        add_grease_pencil_content(&object_data, content, owner_roots);
    }

    for (pointer, linked) in [
        ("light_linking.receiver_collection", part.light_linking.receivers),
        ("light_linking.blocker_collection", part.light_linking.blockers),
    ] {
        if let Some(collection) = linked.and_then(|id| project.collections().by_id(id)) {
            content
                .data_block_names
                .push((pointer.to_owned(), format!("collections[\"{}\"].name", quoted(&collection.name))));
        }
    }

    if let Some(collection) = project.collections().iter().find(|collection| collection.objects.contains(&part_id)) {
        let root = format!("collections[\"{}\"]", quoted(&collection.name));

        content.bare_paths.push(("object:name".to_owned(), format!("{root}.name")));
        owner_roots.push(("object:Collection", root));
    }

    let key_owner = part
        .mesh
        .and_then(|mesh| project.mesh(mesh))
        .filter(|mesh| mesh.shape_keys.is_some())
        .map(|mesh| mesh.name.clone());

    if let Some(owner_name) = key_owner {
        owner_roots.push(("Key", format!("shape_keys[\"{}\"]", quoted(&owner_name))));
    }

    content.modifiers = part
        .modifiers
        .iter()
        .map(|modifier| {
            stack_entry(
                &modifier.name,
                modifier.settings.type_identifier(),
                modifier.settings.struct_name(),
                format!("{object}.modifiers"),
            )
        })
        .collect();
    content.object_constraints = part
        .constraints
        .iter()
        .map(|constraint| {
            stack_entry(
                &constraint.name,
                constraint.settings.type_identifier(),
                constraint.settings.struct_name(),
                format!("{object}.constraints"),
            )
        })
        .collect();

    let slots: Vec<String> = (0..part.material_slots.len())
        .map(|slot| {
            project
                .slot_material(part, slot)
                .and_then(|id| project.material(id))
                .map(|material| material.name.clone())
                .unwrap_or_default()
        })
        .collect();
    let active_material = project.active_material(part);

    if let Some(material) = active_material.and_then(|id| project.materials().by_id(id)) {
        let root = format!("materials[\"{}\"]", quoted(&material.name));

        content.data_block_names.push(("material".to_owned(), format!("{root}.name")));
        content.pictures.push(("material".to_owned(), preview_picture_id(PropertiesPreview::Material(material.id.0))));
        owner_roots.extend([
            ("Material", root.clone()),
            ("CyclesMaterialSettings", format!("{root}.cycles")),
            ("material:MaterialLineArt", format!("{root}.lineart")),
            ("material:MaterialGPencilStyle", format!("{root}.grease_pencil")),
        ]);

        let style_root = format!("{root}.grease_pencil");

        content
            .panel_roots
            .extend(GREASE_PENCIL_STYLE_PANELS.iter().map(|panel| ((*panel).to_owned(), style_root.clone())));
    }

    content.add_list((
        "material_slots".to_owned(),
        ListContent { active: (!slots.is_empty()).then_some(part.active_material_index), rows: slots, arrival: None },
    ));

    add_bone_content(engine, part_id, &object, content, owner_roots);
}

pub fn add_grease_pencil_content(
    object_data: &str,
    content: &mut PropertiesContent,
    owner_roots: &mut Vec<(&str, String)>,
) {
    let active_layer = format!("{object_data}.layers.active");
    let active_group = format!("{object_data}.layer_groups.active");

    content.tables.push(("material".to_owned(), GREASE_PENCIL_MATERIAL_TAB.to_owned()));
    owner_roots.extend([
        ("data:GreasePencil", object_data.to_owned()),
        ("data:GreasePencilTreeNode", active_layer.clone()),
        ("data:GreasePencilLayer", active_layer.clone()),
        ("data:GreasePencilLayerGroup", active_group.clone()),
    ]);
    content.panel_roots.extend(
        GREASE_PENCIL_DATA_PANELS
            .iter()
            .map(|panel| ((*panel).to_owned(), object_data.to_owned()))
            .chain(GREASE_PENCIL_LAYER_PANELS.iter().map(|panel| ((*panel).to_owned(), active_layer.clone())))
            .chain(GREASE_PENCIL_LAYER_GROUP_PANELS.iter().map(|panel| ((*panel).to_owned(), active_group.clone()))),
    );
}

pub fn add_bone_content(
    engine: &EngineSnapshot,
    part_id: PartId,
    object: &str,
    content: &mut PropertiesContent,
    owner_roots: &mut Vec<(&str, String)>,
) {
    let project = engine.project();
    let Some(part) = project.parts().by_id(part_id) else { return };
    let Some(armature) = project.armature_of(part.id) else { return };

    let armature_root = format!("armatures[\"{}\"]", quoted(&armature.name));

    if let Some(collection) = armature.active_collection.and_then(|index| armature.collections.get(index as usize)) {
        let collection_root = format!("{armature_root}.collections_all[\"{}\"]", quoted(&collection.name));

        content.bare_paths.push(("bone:is_solo".to_owned(), format!("{collection_root}.is_solo")));
        owner_roots.push(("BoneCollection", collection_root));
    }

    let Some(bone) = armature.active_bone.and_then(|index| armature.bones.get(index as usize)) else { return };

    let bone_root = format!("{armature_root}.bones[\"{}\"]", quoted(&bone.name));
    let pose_bone_root = format!("{object}.pose.bones[\"{}\"]", quoted(&bone.name));

    owner_roots.extend([
        ("Bone", bone_root.clone()),
        ("BoneColor", format!("{bone_root}.color")),
        ("EditBone", format!("{armature_root}.edit_bones[\"{}\"]", quoted(&bone.name))),
        ("PoseBone", pose_bone_root.clone()),
    ]);

    let channel = part.pose.as_deref().and_then(|pose| pose.channels.iter().find(|channel| channel.name == bone.name));

    if let Some(channel) = channel {
        content.bone_constraints = channel
            .constraints
            .iter()
            .map(|constraint| {
                stack_entry(
                    &constraint.name,
                    constraint.settings.type_identifier(),
                    constraint.settings.struct_name(),
                    format!("{pose_bone_root}.constraints"),
                )
            })
            .collect();
    }
}
