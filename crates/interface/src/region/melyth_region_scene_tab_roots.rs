use melyth_action_values::io::export::property::PropertyPath;
const SCENE_TAB_FAMILIES: [&str; 4] = ["render", "output", "scene", "viewLayer"];
const WORLD_FAMILY: &str = "world";
const NAME_ATTRIBUTE: &str = "name";
pub const ACTIVE_LINE_SET: &str = "scene.view_layer.freestyle_settings.linesets.active";

const SCENE_OWNERS: [(&str, &str); 28] = [
    ("Scene", "scene"),
    ("RenderSettings", "scene.render"),
    ("BakeSettings", "scene.render.bake"),
    ("FFmpegSettings", "scene.render.ffmpeg"),
    ("ImageFormatSettings", "scene.render.image_settings"),
    ("CyclesRenderSettings", "scene.cycles"),
    ("CyclesCurveRenderSettings", "scene.cycles_curves"),
    ("SceneEEVEE", "scene.eevee"),
    ("SceneGpencil", "scene.grease_pencil_settings"),
    ("RaytraceEEVEE", "scene.eevee.ray_tracing_options"),
    ("UnitSettings", "scene.unit_settings"),
    ("ColorManagedViewSettings", "scene.view_settings"),
    ("ColorManagedDisplaySettings", "scene.display_settings"),
    ("ColorManagedSequencerColorspaceSettings", "scene.sequencer_colorspace_settings"),
    ("ColorManagedInputColorspaceSettings", "scene.render.image_settings.linear_colorspace_settings"),
    ("SceneHydra", "scene.hydra"),
    ("SceneDisplay", "scene.display"),
    ("View3DShading", "scene.display.shading"),
    ("ViewLayer", "scene.view_layer"),
    ("ViewLayerEEVEE", "scene.view_layer.eevee"),
    ("CyclesRenderLayerSettings", "scene.view_layer.cycles"),
    ("FreestyleSettings", "scene.view_layer.freestyle_settings"),
    ("KeyingSetsAll", "scene.keying_sets_all"),
    ("KeyingSets", "scene.keying_sets"),
    ("KeyingSet", "scene.keying_sets.active"),
    ("KeyingSetPaths", "scene.keying_sets.active.paths"),
    ("KeyingSetPath", "scene.keying_sets.active.paths.active"),
    ("PreferencesEdit", "Preferences.edit"),
];

const LINE_SET_OWNERS: [(&str, &str); 2] = [("FreestyleLineSet", ""), ("FreestyleLineStyle", ".linestyle")];

const WORLD_OWNERS: [(&str, &str); 4] = [
    ("World", ""),
    ("WorldMistSettings", ".mist_settings"),
    ("WorldLighting", ".light_settings"),
    ("CyclesWorldSettings", ".cycles"),
];

pub fn scene_tab_owner_roots(world_name_path: Option<&str>) -> Vec<(String, String)> {
    let mut roots = Vec::new();

    for family in SCENE_TAB_FAMILIES {
        for (owner, root) in SCENE_OWNERS {
            roots.push((format!("{family}:{owner}"), root.to_owned()));
        }

        for (owner, suffix) in LINE_SET_OWNERS {
            roots.push((format!("{family}:{owner}"), format!("{ACTIVE_LINE_SET}{suffix}")));
        }
    }

    if let Some(world) = world_name_path.and_then(parse_named_owner).map(|owner| owner.to_string()) {
        for (owner, suffix) in WORLD_OWNERS {
            roots.push((format!("{WORLD_FAMILY}:{owner}"), format!("{world}{suffix}")));
        }
    }

    roots
}

fn parse_named_owner(path: &str) -> Option<PropertyPath> {
    let mut owner = PropertyPath::parse(path).ok()?;

    if owner.attributes.last().map(String::as_str) != Some(NAME_ATTRIBUTE) {
        return None;
    }

    owner.attributes.pop();

    Some(owner)
}
