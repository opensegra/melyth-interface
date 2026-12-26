use crate::panels::active_part_panel_context::{ActivePartPanelFacts, PanelObjectKind, ScenePanelFacts};
use crate::panels::itasc_panel_state::ItascPanelState;
use crate::panels::properties_content::{ListContent, PropertiesContent, StackEntry};
use crate::region::gltf_variant_rows::GLTF_ADD_ON_ROOT;
use crate::region::melyth_region_previews::{PropertiesPreview, preview_picture_id};
use crate::region::path_key_quoting::quoted;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::rigging::object::kind::{ObjectMode, ObjectType};
use melyth_engine_session::object_facts::{ArmatureFacts, ObjectFacts, StackRow};
use melyth_engine_session::scene_facts::SceneFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::names::variant_names::variant_name;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

pub const WORLD_FAMILY: &str = "world";

const ARMATURE_EDIT_TOOL_TABLE: &str = "tool.armature_edit";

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

pub const IMAGE_PAINT_SETTINGS: &str = "image_paint";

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

pub fn viewport_mode_of(engine: &dyn SnapshotReads) -> ViewportMode {
    match engine.mode_facts().mode {
        ObjectMode::Edit => ViewportMode::Edit,
        ObjectMode::WeightPaint => ViewportMode::WeightPaint,
        ObjectMode::Sculpt => ViewportMode::Sculpt,
        ObjectMode::VertexPaint => ViewportMode::VertexPaint,
        ObjectMode::TexturePaint => ViewportMode::TexturePaint,
        ObjectMode::Pose => ViewportMode::Pose,
        ObjectMode::SculptCurves => ViewportMode::SculptCurves,
        ObjectMode::Object
        | ObjectMode::SculptGreasePencil
        | ObjectMode::PaintGreasePencil
        | ObjectMode::WeightGreasePencil
        | ObjectMode::VertexGreasePencil => ViewportMode::Object,
    }
}

pub fn active_collection_name(engine: &dyn SnapshotReads) -> Option<String> {
    let collection = engine.active_collection()?;

    engine.data_block_name(DataBlockKey { kind: DataBlockKind::Collection, id: collection.0 })
}

pub fn grease_pencil_tool_table(engine: &dyn SnapshotReads) -> Option<&'static str> {
    let mode = engine.mode_facts().grease_pencil_mode?;

    ViewportMode::grease_pencil_tool_panels_key(mode.identifier())
}

pub fn armature_edit_tool_table(mode: ViewportMode, object: Option<&ObjectFacts>) -> Option<&'static str> {
    let edits_an_armature = mode == ViewportMode::Edit && object.is_some_and(|found| found.armature.is_some());

    edits_an_armature.then_some(ARMATURE_EDIT_TOOL_TABLE)
}

pub fn paint_settings_name(mode: ViewportMode) -> Option<&'static str> {
    match mode {
        ViewportMode::Sculpt => Some("sculpt"),
        ViewportMode::VertexPaint => Some("vertex_paint"),
        ViewportMode::WeightPaint => Some("weight_paint"),
        ViewportMode::TexturePaint => Some(IMAGE_PAINT_SETTINGS),
        ViewportMode::SculptCurves => Some("curves_sculpt"),
        ViewportMode::Object | ViewportMode::Edit | ViewportMode::Pose => None,
    }
}

pub fn paint_owner_roots(settings: &str) -> Vec<(&'static str, String)> {
    let paint = format!("scene.tool_settings.{settings}");
    let mut owner_roots: Vec<(&str, String)> = PAINT_MODE_OWNERS.iter().map(|owner| (*owner, paint.clone())).collect();

    owner_roots.extend([
        ("Brush", format!("{paint}.brush")),
        ("BrushCurvesSculptSettings", format!("{paint}.brush.curves_sculpt_settings")),
        ("BrushTextureSlot", format!("{paint}.brush.texture_slot")),
        ("UnifiedPaintSettings", format!("{paint}.unified_paint_settings")),
        ("MeshAutomaskingSettings", format!("{paint}.mesh_automasking_settings")),
    ]);

    owner_roots
}

fn panel_kind_of(object: &ObjectFacts) -> PanelObjectKind {
    match object.kind.object_type() {
        ObjectType::Mesh => PanelObjectKind::Mesh,
        ObjectType::Empty => PanelObjectKind::Empty { displays_image: object.displays_image },
        ObjectType::Camera => PanelObjectKind::Camera,
        ObjectType::Light => PanelObjectKind::Light,
        ObjectType::Curve => PanelObjectKind::Curve,
        ObjectType::Text => PanelObjectKind::Text,
        ObjectType::Surface => PanelObjectKind::Surface,
        ObjectType::PointCloud => PanelObjectKind::PointCloud,
        ObjectType::Lattice => PanelObjectKind::Lattice,
        ObjectType::Metaball => PanelObjectKind::Metaball,
        ObjectType::HairCurves => PanelObjectKind::HairCurves,
        ObjectType::Volume => PanelObjectKind::Volume,
        ObjectType::Armature => PanelObjectKind::Armature,
        ObjectType::LightProbe | ObjectType::GreasePencil | ObjectType::Speaker => PanelObjectKind::LightProbe,
    }
}

pub fn part_facts_of(object: &ObjectFacts) -> ActivePartPanelFacts {
    ActivePartPanelFacts {
        kind: panel_kind_of(object),
        has_parent: object.has_parent,
        rotation_mode: variant_name(&object.rotation_mode).unwrap_or_default(),
        light_type: object.light_type.and_then(|light_type| variant_name(&light_type)),
        camera_type: object.camera_type.and_then(|camera_type| variant_name(&camera_type)),
        curve_bevel_mode: object
            .curve
            .and_then(|curve| variant_name(&curve.bevel_mode))
            .map(|mode| mode.to_uppercase()),
        curve_dimensions: object.curve.map(|curve| if curve.is_3d { "3D" } else { "2D" }.to_owned()),
        probe_type: object
            .probe_type
            .and_then(|probe_type| variant_name(&probe_type))
            .map(|probe_type| probe_type.to_uppercase()),
        itasc: object.itasc.as_ref().map(ItascPanelState::of),
    }
}

pub fn scene_facts_of(scene: &SceneFacts) -> ScenePanelFacts {
    ScenePanelFacts {
        render_engine: variant_name(&scene.render_engine).unwrap_or_default(),
        writes_movie: scene.writes_movie,
        uses_freestyle: scene.uses_freestyle,
        uses_multiview: scene.uses_multiview,
    }
}

pub fn roots(entries: &[(&str, String)]) -> Vec<(String, String)> {
    entries.iter().map(|(key, root)| ((*key).to_owned(), root.clone())).collect()
}

fn stack_entries(rows: &[StackRow], stack_path: &str) -> Vec<StackEntry> {
    rows.iter()
        .map(|row| StackEntry {
            name: row.name.clone(),
            type_identifier: row.type_identifier.clone(),
            struct_name: row.struct_name.clone(),
            path: format!("{stack_path}[\"{}\"]", quoted(&row.name)),
        })
        .collect()
}

pub fn add_part_content(part: &ObjectFacts, content: &mut PropertiesContent, owner_roots: &mut Vec<(&str, String)>) {
    let object = format!("objects[\"{}\"]", quoted(&part.name));
    let object_data = format!("{object}.data");

    content.tables.push(("data".to_owned(), part.kind.data_tab().to_owned()));
    content
        .data_block_names
        .extend([("object".to_owned(), format!("{object}.name")), ("data".to_owned(), format!("{object_data}.name"))]);
    owner_roots.extend([
        ("Object", object.clone()),
        ("AddonPreferences", GLTF_ADD_ON_ROOT.to_owned()),
        ("ObjectDisplay", format!("{object}.display")),
        ("ObjectLineArt", format!("{object}.lineart")),
        ("CyclesObjectSettings", format!("{object}.cycles")),
        ("Pose", format!("{object}.pose")),
        ("Itasc", format!("{object}.pose.ik_param")),
        ("CameraDOFSettings", format!("{object_data}.dof")),
        ("CyclesLightSettings", format!("{object_data}.cycles")),
        ("TextCharacterFormat", format!("{object_data}.edit_format")),
        ("VolumeDisplay", format!("{object_data}.display")),
        ("VolumeRender", format!("{object_data}.render")),
        ("MetaElement", format!("{object_data}.elements.active")),
        ("Spline", format!("{object_data}.splines.active")),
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
        ("light_linking.receiver_collection", &part.receiver_collection),
        ("light_linking.blocker_collection", &part.blocker_collection),
    ] {
        if let Some(collection) = linked {
            content
                .data_block_names
                .push((pointer.to_owned(), format!("collections[\"{}\"].name", quoted(collection))));
        }
    }

    if let Some(collection) = &part.collection {
        let root = format!("collections[\"{}\"]", quoted(collection));

        content.bare_paths.push(("object:name".to_owned(), format!("{root}.name")));
        owner_roots.push(("object:Collection", root));
    }

    content.modifiers = stack_entries(&part.modifiers, &format!("{object}.modifiers"));
    content.shader_effects = stack_entries(&part.shader_effects, &format!("{object}.shader_effects"));
    content.object_constraints = stack_entries(&part.constraints, &format!("{object}.constraints"));

    if let Some(material) = &part.active_material {
        let root = format!("materials[\"{}\"]", quoted(&material.name));

        content.data_block_names.push(("material".to_owned(), format!("{root}.name")));
        content.pictures.push(("material".to_owned(), preview_picture_id(PropertiesPreview::Material(material.id))));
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
        ListContent {
            active: part.material_slots.active,
            rows: part.material_slots.names.clone(),
            arrival: None,
            checks: Vec::new(),
            icons: Vec::new(),
        },
    ));

    if let Some(armature) = &part.armature {
        add_bone_content(armature, &object, content, owner_roots);
    }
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

fn add_bone_content(
    armature: &ArmatureFacts,
    object: &str,
    content: &mut PropertiesContent,
    owner_roots: &mut Vec<(&str, String)>,
) {
    let armature_root = format!("armatures[\"{}\"]", quoted(&armature.name));

    if let Some(collection) = &armature.active_collection {
        let collection_root = format!("{armature_root}.collections_all[\"{}\"]", quoted(collection));

        content.bare_paths.push(("bone:is_solo".to_owned(), format!("{collection_root}.is_solo")));
        owner_roots.push(("BoneCollection", collection_root));
    }

    let Some(bone) = &armature.active_bone else { return };

    let bone_root = format!("{armature_root}.bones[\"{}\"]", quoted(&bone.name));
    let pose_bone_root = format!("{object}.pose.bones[\"{}\"]", quoted(&bone.name));

    owner_roots.extend([
        ("Bone", bone_root.clone()),
        ("BoneColor", format!("{bone_root}.color")),
        ("EditBone", format!("{armature_root}.edit_bones[\"{}\"]", quoted(&bone.name))),
        ("PoseBone", pose_bone_root.clone()),
    ]);
    content.bone_constraints = stack_entries(&bone.constraints, &format!("{pose_bone_root}.constraints"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mask_texture_rows_reach_the_mask_slot_and_the_texture_rows_the_colour_slot() {
        use crate::panels::content_panels::rooted_row_path;

        let content = PropertiesContent {
            owner_roots: roots(&paint_owner_roots(IMAGE_PAINT_SETTINGS)),
            ..PropertiesContent::default()
        };
        let rooted = |path: &str| rooted_row_path(&content, "tool", None, path);

        assert_eq!(
            rooted("Brush.mask_texture_slot.angle").as_deref(),
            Some("scene.tool_settings.image_paint.brush.mask_texture_slot.angle")
        );
        assert_eq!(
            rooted("Brush.texture_slot.offset").as_deref(),
            Some("scene.tool_settings.image_paint.brush.texture_slot.offset")
        );
    }
}
