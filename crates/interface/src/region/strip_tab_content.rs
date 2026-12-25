use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::{ACTIVE_STRIP, active_strip_of, pointed_name, shown_scene_path};

pub const STRIP_CAMERAS: &str = "strip_cameras";

const FAMILIES: [&str; 2] = ["strip", "stripModifier"];
const FEWEST_CAMERAS: i32 = 2;

const STRIP_OWNERS: [&str; 20] = [
    "Strip",
    "AddStrip",
    "CompositorStrip",
    "ColorStrip",
    "WipeStrip",
    "GlowStrip",
    "SpeedControlStrip",
    "MulticamStrip",
    "TextStrip",
    "GaussianBlurStrip",
    "ColorMixStrip",
    "SceneStrip",
    "MetaStrip",
    "MaskStrip",
    "MovieClipStrip",
    "ImageStrip",
    "MovieStrip",
    "SoundStrip",
    "EffectStrip",
    "AdjustmentStrip",
];

const STRIP_PARTS: [(&str, &str); 4] = [
    ("StripTransform", "transform"),
    ("StripCrop", "crop"),
    ("ColorManagedInputColorspaceSettings", "colorspace_settings"),
    ("Stereo3dFormat", "stereo_3d_format"),
];

fn strip_owner_roots(sound: Option<&str>, shown_scene: Option<&str>) -> Vec<(String, String)> {
    let render_root = shown_scene.map_or_else(|| "scene.render".to_owned(), |scene| format!("{scene}.render"));
    let mut roots = Vec::new();

    for family in FAMILIES {
        let family_owner = |owner: &str| format!("{family}:{owner}");

        roots.extend(STRIP_OWNERS.iter().map(|owner| (family_owner(owner), ACTIVE_STRIP.to_owned())));
        roots.extend(STRIP_PARTS.iter().map(|(owner, part)| (family_owner(owner), format!("{ACTIVE_STRIP}.{part}"))));
        roots.push((family_owner("RenderSettings"), render_root.clone()));
        roots.extend(sound.map(|name| (family_owner("Sound"), format!("sounds[\"{}\"]", quoted(name)))));
    }

    roots
}

fn camera_rows(strip: &Strip) -> Option<ListContent> {
    if strip.kind != StripKind::Multicam || strip.channel <= FEWEST_CAMERAS {
        return None;
    }

    let rows: Vec<String> = (1..strip.channel).map(|camera| camera.to_string()).collect();
    let active = usize::try_from(strip.multicam_source - 1).ok().filter(|index| *index < rows.len());

    Some(ListContent { rows, active, arrival: None, checks: Vec::new() })
}

pub fn add_strip_tab_content(engine: &dyn SnapshotReads, content: &mut PropertiesContent) {
    let Some(strip) = active_strip_of(engine) else { return };

    let sound = pointed_name(engine, "sound");
    let shown_scene = shown_scene_path(engine, strip);

    content.owner_roots.extend(strip_owner_roots(sound.as_deref(), shown_scene.as_deref()));

    if let Some(cameras) = camera_rows(strip) {
        content.add_lists(vec![(STRIP_CAMERAS.to_owned(), cameras)]);
    }
}

pub fn camera_cut_action(row: usize) -> Option<Action> {
    let camera = i32::try_from(row).ok()?.checked_add(1)?;

    Some(Action::Sequencer(SequencerAction::SplitMulticam { camera: Some(camera) }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::sequencer::strip::id::StripId;

    #[test]
    fn a_camera_strip_lists_the_channels_below_it() {
        let mut strip = Strip::new(StripId(1), StripKind::Multicam, 1, 4);

        strip.multicam_source = 2;

        let cameras = camera_rows(&strip).unwrap_or_else(|| panic!("channel 4 has cameras"));

        assert_eq!(cameras.rows, ["1", "2", "3"]);
        assert_eq!(cameras.active, Some(1));

        strip.channel = 2;

        assert!(camera_rows(&strip).is_none());
    }

    #[test]
    fn the_sound_rows_need_a_sound() {
        let silent = strip_owner_roots(None, None);
        let sounding = strip_owner_roots(Some("a \"b\""), None);
        let root_of = |roots: &[(String, String)]| {
            roots.iter().find(|(owner, _)| owner == "strip:Sound").map(|(_, root)| root.clone())
        };

        assert_eq!(root_of(&silent), None);
        assert_eq!(root_of(&sounding).as_deref(), Some("sounds[\"a \\\"b\\\"\"]"));
    }

    #[test]
    fn the_render_rows_belong_to_the_scene_of_the_strip() {
        let root_of = |shown: Option<&str>| {
            let roots = strip_owner_roots(None, shown);

            roots.into_iter().find(|(owner, _)| owner == "strip:RenderSettings").map(|(_, root)| root)
        };

        assert_eq!(root_of(None).as_deref(), Some("scene.render"));
        assert_eq!(root_of(Some("scenes[\"Set\"]")).as_deref(), Some("scenes[\"Set\"].render"));
    }
}
