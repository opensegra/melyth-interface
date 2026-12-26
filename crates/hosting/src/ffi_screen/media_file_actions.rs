use std::path::PathBuf;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::preferences::defaults::regular_font_slot;
use melyth_actions::actions_asset::asset_action::AssetAction;
use melyth_actions::actions_asset::brush_asset_action::BrushAssetAction;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_curves::curves_actions::CurveAction;
use melyth_actions::actions_nodes::nodes_actions::NodeAction;
use melyth_actions::actions_physics::rigid_body_action::RigidBodyAction;
use melyth_actions::actions_script::extension_action::ExtensionAction;
use melyth_actions::actions_script::script_action::ScriptAction;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::data::FileAction;
use melyth_actions::data::data_actions::data_action::DataAction;
use melyth_actions::data::file_actions::image_open_settings::ImageOpenSettings;
use melyth_actions::grease_pencil_modifier_action::GreasePencilModifierAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::interface::preset_actions::PresetAction;
use melyth_actions::object::object_add_actions::image_plane_settings::{ImagePlaneMaterial, ImagePlanePlacement};
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::sound_action::SoundAction;
use melyth_actions_core::uv::uv_action::UvAction;
use melyth_engine_session::engine_session_error::EngineSessionError;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::region::strip_tab_reading::scene_frames_per_second;
use melyth_interface::view_state::media_file_operation::MediaFileOperation;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::file_select_actions::library_parts;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StripPlace {
    pub frame_start: Option<i32>,
    pub keeps_selection: bool,
}

impl StripPlace {
    fn replaces_selection(self) -> Option<bool> {
        self.keeps_selection.then_some(false)
    }
}

fn image_open_action(paths: &[String], relative_path: bool) -> Option<Action> {
    if paths.is_empty() {
        return None;
    }

    Some(Action::File(FileAction::OpenImage {
        paths: paths.iter().map(PathBuf::from).collect(),
        settings: ImageOpenSettings { relative_path, ..ImageOpenSettings::default() },
    }))
}

fn movie_strip_action(filepath: String, place: StripPlace) -> Action {
    Action::Sequencer(SequencerAction::MovieStripAdd {
        filepath,
        sound: None,
        use_framerate: None,
        adjust_playback_rate: None,
        fit_method: None,
        frame_start: place.frame_start,
        channel: None,
        replace_sel: place.replaces_selection(),
        overlap: None,
        overlap_shuffle_override: None,
        skip_locked_or_muted_channels: None,
    })
}

fn sound_strip_action(filepath: String, place: StripPlace) -> Action {
    Action::Sequencer(SequencerAction::SoundStripAdd {
        filepath,
        mono: None,
        cache: None,
        frame_start: place.frame_start,
        channel: None,
        replace_sel: place.replaces_selection(),
        overlap: None,
        overlap_shuffle_override: None,
        skip_locked_or_muted_channels: None,
    })
}

fn image_strip_action(paths: &[String]) -> Option<Action> {
    let (directory, _, files) = library_parts(paths);

    Some(Action::Sequencer(SequencerAction::ImageStripAdd {
        directory: directory?,
        files,
        length: None,
        fit_method: None,
        use_placeholders: None,
        source_size: None,
        frame_start: None,
        channel: None,
        replace_sel: None,
        overlap: None,
        overlap_shuffle_override: None,
        skip_locked_or_muted_channels: None,
    }))
}

fn sound_action(operation: &MediaFileOperation, filepath: String) -> Option<Action> {
    let sound_action = match operation {
        MediaFileOperation::OpenSound => SoundAction::Open { filepath, cache: None, mono: None, speaker: None },
        MediaFileOperation::OpenMonoSound => {
            SoundAction::OpenMono { filepath, cache: None, mono: Some(true), speaker: None }
        }
        MediaFileOperation::MixdownSound => SoundAction::Mixdown {
            filepath,
            accuracy: None,
            container: None,
            codec: None,
            channels: None,
            format: None,
            mixrate: None,
            bitrate: None,
            split_channels: None,
        },
        MediaFileOperation::SoundToSamples => SoundAction::SoundToSamples {
            filepath,
            low: None,
            high: None,
            attack: None,
            release: None,
            threshold: None,
            use_accumulate: None,
            use_additive: None,
            use_square: None,
            sthreshold: None,
            channels: None,
        },
        _ => return None,
    };

    Some(Action::Sound(sound_action))
}

fn object_action(operation: &MediaFileOperation, paths: &[String]) -> Option<Action> {
    let listed = paths.to_vec();

    match operation {
        MediaFileOperation::AddEmptyImage { background } => Some(Action::ObjectAdd(ObjectAddAction::AddEmptyImage {
            paths: listed,
            image: None,
            background: *background,
            perspective_view: None,
            name: None,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
        })),
        MediaFileOperation::ImportImagePlanes => Some(Action::ObjectAdd(ObjectAddAction::ImportImagesAsMeshPlanes {
            paths: listed,
            placement: ImagePlanePlacement::default(),
            material: ImagePlaneMaterial::default(),
            location_metres: None,
        })),
        _ => None,
    }
}

fn preference_action(operation: &MediaFileOperation, paths: &[String]) -> Option<Action> {
    let filepath = paths.first().cloned()?;

    match operation {
        MediaFileOperation::InstallTheme => Some(Action::Preset(PresetAction::InstallTheme { path: filepath })),
        MediaFileOperation::InstallAddon => Some(Action::Extension(ExtensionAction::AddonInstall {
            filepath,
            overwrite: None,
            enable_on_install: None,
        })),
        MediaFileOperation::InstallAppTemplate => {
            Some(Action::Extension(ExtensionAction::AppTemplateInstall { filepath, overwrite: None }))
        }
        MediaFileOperation::InstallExtension => Some(Action::Extension(ExtensionAction::PackageInstallFiles {
            filepath,
            repo: None,
            enable_on_install: None,
            overwrite: None,
        })),
        MediaFileOperation::InstallStudioLights { kind } => {
            Some(Action::Interface(InterfaceAction::InstallStudioLights {
                paths: paths.iter().map(PathBuf::from).collect(),
                kind: *kind,
            }))
        }
        MediaFileOperation::SaveSystemReport => {
            Some(Action::Interface(InterfaceAction::SaveSystemInfo { path: PathBuf::from(filepath), host: Vec::new() }))
        }
        _ => None,
    }
}

fn written_file_action(operation: &MediaFileOperation, filepath: String) -> Option<Action> {
    match operation {
        MediaFileOperation::ExportSubtitles => Some(Action::Sequencer(SequencerAction::ExportSubtitles { filepath })),
        MediaFileOperation::SaveViewerImage => Some(Action::Node(NodeAction::SaveViewerImage { filepath })),
        MediaFileOperation::SaveTextAs => Some(Action::Text(TextAction::SaveAs { filepath })),
        MediaFileOperation::ExportKeyingSet => Some(Action::Script(ScriptAction::KeyingSetExport { filepath })),
        MediaFileOperation::ExportRigidBodyWorld => Some(Action::RigidBody(RigidBodyAction::WorldExport { filepath })),
        MediaFileOperation::ExportUvLayout => Some(Action::Uv(UvAction::ExportLayout {
            filepath,
            export_all: None,
            export_tiles: None,
            modified: None,
            mode: None,
            size: None,
            opacity: None,
        })),
        _ => None,
    }
}

fn opened_pointer_action(operator: OperatorId, pointer: &str, paths: &[String], relative_path: bool) -> Option<Action> {
    let first = paths.first().cloned()?;

    match operator {
        OperatorId::IMAGE_OPEN => image_open_action(paths.get(..1)?, relative_path),
        OperatorId::CLIP_OPEN => media_file_action(&MediaFileOperation::OpenClip, paths, relative_path),
        OperatorId::SOUND_OPEN_MONO => sound_action(&MediaFileOperation::OpenMonoSound, first),
        OperatorId::FONT_OPEN => {
            let slot = pointer.rsplit('.').next()?.to_owned();

            Some(Action::Curve(CurveAction::OpenFont { path: first, slot }))
        }
        _ => None,
    }
}

pub fn media_file_action(operation: &MediaFileOperation, paths: &[String], relative_path: bool) -> Option<Action> {
    let first = paths.first().cloned()?;
    let (directory, _, files) = library_parts(paths);

    match operation {
        MediaFileOperation::OpenImages => image_open_action(paths, relative_path),
        MediaFileOperation::OpenIntoPointer { operator, pointer } => {
            opened_pointer_action(*operator, pointer, paths, relative_path)
        }
        MediaFileOperation::ReplaceImage { image } => {
            Some(Action::File(FileAction::ReplaceImage { image: *image, path: first }))
        }
        MediaFileOperation::SaveImageAs { image, copy } => {
            Some(Action::File(FileAction::SaveImageAs { image: *image, path: first, copy: *copy }))
        }
        MediaFileOperation::OpenClip => Some(Action::Clip(ClipAction::Open {
            filepath: first,
            directory,
            files: Some(files),
            relative_path: Some(relative_path),
        })),
        MediaFileOperation::AddMovieStrip => Some(movie_strip_action(first, StripPlace::default())),
        MediaFileOperation::AddSoundStrip => Some(sound_strip_action(first, StripPlace::default())),
        MediaFileOperation::AddImageStrip => image_strip_action(paths),
        MediaFileOperation::ChangeStripPath => Some(Action::Sequencer(SequencerAction::ChangePath {
            filepath: Some(first),
            directory,
            files: Some(files),
            use_placeholders: None,
        })),
        MediaFileOperation::OpenFont => {
            Some(Action::Curve(CurveAction::OpenFont { path: first, slot: regular_font_slot() }))
        }
        MediaFileOperation::PasteTextFile => Some(Action::Curve(CurveAction::PasteTextFile { filepath: first })),
        MediaFileOperation::ImportVolume => Some(Action::File(FileAction::ImportVolume {
            paths: paths.iter().map(PathBuf::from).collect(),
            use_sequence_detection: true,
            relative_path,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
        })),
        MediaFileOperation::FindMissingFiles => {
            Some(Action::File(FileAction::FindMissingFiles { directory: PathBuf::from(first), find_all: false }))
        }
        MediaFileOperation::LoadBrushPreview => {
            Some(Action::BrushAsset(BrushAssetAction::LoadBrushAssetPreview { filepath: first }))
        }
        MediaFileOperation::InstallAssetBundle => {
            Some(Action::Asset(AssetAction::InstallAssetBundle { library_name: None, filepath: first }))
        }
        MediaFileOperation::RunPythonFile => Some(Action::Script(ScriptAction::PythonFileRun { filepath: first })),
        MediaFileOperation::OpenFreestyleModule { module } => Some(Action::Data(DataAction::OpenFreestyleModule {
            filepath: first,
            module_index: Some(*module),
            make_internal: None,
        })),
        MediaFileOperation::ImportGreasePencilSvg => {
            Some(Action::GreasePencilModifier(GreasePencilModifierAction::GreasePencilImportSvg {
                filepath: first,
                scale: None,
                use_scene_unit: false,
            }))
        }
        MediaFileOperation::OpenSound
        | MediaFileOperation::OpenMonoSound
        | MediaFileOperation::MixdownSound
        | MediaFileOperation::SoundToSamples => sound_action(operation, first),
        MediaFileOperation::AddEmptyImage { .. } | MediaFileOperation::ImportImagePlanes => {
            object_action(operation, paths)
        }
        MediaFileOperation::InstallTheme
        | MediaFileOperation::InstallAddon
        | MediaFileOperation::InstallAppTemplate
        | MediaFileOperation::InstallExtension
        | MediaFileOperation::InstallStudioLights { .. }
        | MediaFileOperation::SaveSystemReport => preference_action(operation, paths),
        MediaFileOperation::ExportSubtitles
        | MediaFileOperation::SaveViewerImage
        | MediaFileOperation::ExportUvLayout
        | MediaFileOperation::SaveTextAs
        | MediaFileOperation::ExportKeyingSet
        | MediaFileOperation::ExportRigidBodyWorld => written_file_action(operation, first),
        MediaFileOperation::ImportKeymap | MediaFileOperation::ExportKeymap => None,
    }
}

fn placed_strip_action(operation: &MediaFileOperation, filepath: &str, place: StripPlace) -> Option<Action> {
    match operation {
        MediaFileOperation::AddMovieStrip => Some(movie_strip_action(filepath.to_owned(), place)),
        MediaFileOperation::AddSoundStrip => Some(sound_strip_action(filepath.to_owned(), place)),
        _ => None,
    }
}

fn place_after_active_strip(melyth: &MelythEngine) -> StripPlace {
    let snapshot = melyth.engine.published_snapshot();
    let frames_per_second = scene_frames_per_second(&*snapshot);
    let active = snapshot.sequence_editor().and_then(|editor| editor.strip(editor.active_strip?));
    let frame_start = active.map(|strip| strip.right_handle(frames_per_second));

    StripPlace { frame_start, keeps_selection: true }
}

fn applied_creations(melyth: &mut MelythEngine, action: Action) -> Result<Vec<u64>, EngineSessionError> {
    let created = melyth.engine.apply_action(action)?.created().to_vec();

    melyth.note_unpublished_change();

    Ok(created)
}

pub fn applied_media_files(
    melyth: &mut MelythEngine,
    operation: &MediaFileOperation,
    paths: &[String],
    relative_path: bool,
) -> Result<Vec<u64>, EngineSessionError> {
    let mut created = Vec::new();
    let mut place = StripPlace::default();

    match operation {
        MediaFileOperation::AddMovieStrip | MediaFileOperation::AddSoundStrip => {
            for filepath in paths {
                if let Some(action) = placed_strip_action(operation, filepath, place) {
                    created.extend(applied_creations(melyth, action)?);
                    place = place_after_active_strip(melyth);
                }
            }
        }
        MediaFileOperation::InstallExtension => {
            for chosen in paths.chunks(1) {
                if let Some(action) = media_file_action(operation, chosen, relative_path) {
                    created.extend(applied_creations(melyth, action)?);
                }
            }
        }
        _ => {
            if let Some(action) = media_file_action(operation, paths, relative_path) {
                created = applied_creations(melyth, action)?;
            }
        }
    }

    Ok(created)
}
