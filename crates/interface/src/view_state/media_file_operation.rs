use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::rigging::studio_light_library::StudioLightKind;
use melyth_foundation::file_browser_view::file_browser_entry::FileKind;

const PICTURE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg", "exr", "hdr", "tif", "tiff", "bmp", "tga", "webp"];
const MIXDOWN_EXTENSIONS: &[&str] = &["flac", "wav", "mp3", "ogg", "aac", "ac3", "mp2", "mka"];
const LAYOUT_EXTENSIONS: &[&str] = &["png", "svg", "eps"];
const SYSTEM_REPORT_NAME: &str = "system-info.txt";
const KEYMAP_FILE_NAME: &str = "keymap.json";
const ELEMENT_MARK: char = '[';
const POINTER_OPENERS: [OperatorId; 4] =
    [OperatorId::IMAGE_OPEN, OperatorId::CLIP_OPEN, OperatorId::SOUND_OPEN_MONO, OperatorId::FONT_OPEN];
const BACKGROUND_CHOICE: &str = "background";
const MATCAP_CHOICE: &str = "matcap";
const WORLD_CHOICE: &str = "world";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaFileOperation {
    OpenImages,
    ReplaceImage { image: u64 },
    SaveImageAs { image: u64, copy: bool },
    OpenClip,
    OpenSound,
    OpenMonoSound,
    MixdownSound,
    OpenFont,
    PasteTextFile,
    AddMovieStrip,
    AddImageStrip,
    AddSoundStrip,
    ChangeStripPath,
    ExportSubtitles,
    OpenIntoPointer { operator: OperatorId, pointer: String },
    AddEmptyImage { background: bool },
    ImportImagePlanes,
    ImportVolume,
    SaveViewerImage,
    ExportUvLayout,
    SaveTextAs,
    LoadBrushPreview,
    InstallAssetBundle,
    FindMissingFiles,
    InstallTheme,
    InstallAddon,
    InstallAppTemplate,
    InstallExtension,
    InstallStudioLights { kind: StudioLightKind },
    RunPythonFile,
    ExportKeyingSet,
    OpenFreestyleModule { module: usize },
    SoundToSamples,
    ImportGreasePencilSvg,
    ExportRigidBodyWorld,
    SaveSystemReport,
    ImportKeymap,
    ExportKeymap,
}

fn studio_light_kind(choice: &OperatorChoice) -> StudioLightKind {
    match choice.first_name() {
        Some(MATCAP_CHOICE) => StudioLightKind::Matcap,
        Some(WORLD_CHOICE) => StudioLightKind::World,
        _ => StudioLightKind::Studio,
    }
}

impl MediaFileOperation {
    pub fn of_operator(operator: OperatorId, choice: &OperatorChoice) -> Option<MediaFileOperation> {
        match operator {
            OperatorId::SEQUENCER_CHANGE_PATH => return Some(MediaFileOperation::ChangeStripPath),
            OperatorId::PREFERENCES_STUDIOLIGHT_INSTALL => {
                return Some(MediaFileOperation::InstallStudioLights { kind: studio_light_kind(choice) });
            }
            OperatorId::OBJECT_EMPTY_IMAGE_ADD => {
                let background = choice.first_name() == Some(BACKGROUND_CHOICE);

                return Some(MediaFileOperation::AddEmptyImage { background });
            }
            OperatorId::SCENE_FREESTYLE_MODULE_OPEN => {
                let module = choice.text().parse().unwrap_or_default();

                return Some(MediaFileOperation::OpenFreestyleModule { module });
            }
            _ => {}
        }

        let pointer = choice.text();

        if POINTER_OPENERS.contains(&operator) && pointer.contains(ELEMENT_MARK) {
            return Some(MediaFileOperation::OpenIntoPointer { operator, pointer });
        }
        if choice.free_text().is_some() {
            return None;
        }

        match operator {
            OperatorId::IMAGE_OPEN => Some(MediaFileOperation::OpenImages),
            OperatorId::CLIP_OPEN => Some(MediaFileOperation::OpenClip),
            OperatorId::SOUND_OPEN => Some(MediaFileOperation::OpenSound),
            OperatorId::SOUND_OPEN_MONO => Some(MediaFileOperation::OpenMonoSound),
            OperatorId::SOUND_MIXDOWN => Some(MediaFileOperation::MixdownSound),
            OperatorId::FONT_OPEN => Some(MediaFileOperation::OpenFont),
            OperatorId::FONT_TEXT_PASTE_FROM_FILE => Some(MediaFileOperation::PasteTextFile),
            OperatorId::SEQUENCER_MOVIE_STRIP_ADD => Some(MediaFileOperation::AddMovieStrip),
            OperatorId::SEQUENCER_IMAGE_STRIP_ADD => Some(MediaFileOperation::AddImageStrip),
            OperatorId::SEQUENCER_SOUND_STRIP_ADD => Some(MediaFileOperation::AddSoundStrip),
            OperatorId::SEQUENCER_EXPORT_SUBTITLES => Some(MediaFileOperation::ExportSubtitles),
            OperatorId::IMAGE_IMPORT_AS_MESH_PLANES => Some(MediaFileOperation::ImportImagePlanes),
            OperatorId::OBJECT_VOLUME_IMPORT => Some(MediaFileOperation::ImportVolume),
            OperatorId::NODE_NW_SAVE_VIEWER => Some(MediaFileOperation::SaveViewerImage),
            OperatorId::UV_EXPORT_LAYOUT => Some(MediaFileOperation::ExportUvLayout),
            OperatorId::TEXT_SAVE_AS => Some(MediaFileOperation::SaveTextAs),
            OperatorId::BRUSH_ASSET_LOAD_PREVIEW => Some(MediaFileOperation::LoadBrushPreview),
            OperatorId::ASSET_BUNDLE_INSTALL => Some(MediaFileOperation::InstallAssetBundle),
            OperatorId::FILE_FIND_MISSING_FILES => Some(MediaFileOperation::FindMissingFiles),
            OperatorId::PREFERENCES_THEME_INSTALL => Some(MediaFileOperation::InstallTheme),
            OperatorId::PREFERENCES_ADDON_INSTALL => Some(MediaFileOperation::InstallAddon),
            OperatorId::PREFERENCES_APP_TEMPLATE_INSTALL => Some(MediaFileOperation::InstallAppTemplate),
            OperatorId::EXTENSIONS_PACKAGE_INSTALL_FILES => Some(MediaFileOperation::InstallExtension),
            OperatorId::SCRIPT_PYTHON_FILE_RUN => Some(MediaFileOperation::RunPythonFile),
            OperatorId::ANIM_KEYING_SET_EXPORT => Some(MediaFileOperation::ExportKeyingSet),
            OperatorId::GRAPH_SOUND_TO_SAMPLES => Some(MediaFileOperation::SoundToSamples),
            OperatorId::WM_GREASE_PENCIL_IMPORT_SVG => Some(MediaFileOperation::ImportGreasePencilSvg),
            OperatorId::RIGIDBODY_WORLD_EXPORT => Some(MediaFileOperation::ExportRigidBodyWorld),
            OperatorId::WM_SYSINFO => Some(MediaFileOperation::SaveSystemReport),
            OperatorId::PREFERENCES_KEYCONFIG_IMPORT => Some(MediaFileOperation::ImportKeymap),
            OperatorId::PREFERENCES_KEYCONFIG_EXPORT => Some(MediaFileOperation::ExportKeymap),
            _ => None,
        }
    }

    pub fn operator(&self) -> OperatorId {
        match self {
            MediaFileOperation::OpenImages => OperatorId::IMAGE_OPEN,
            MediaFileOperation::ReplaceImage { .. } => OperatorId::IMAGE_REPLACE,
            MediaFileOperation::SaveImageAs { .. } => OperatorId::IMAGE_SAVE_AS,
            MediaFileOperation::OpenClip => OperatorId::CLIP_OPEN,
            MediaFileOperation::OpenSound => OperatorId::SOUND_OPEN,
            MediaFileOperation::OpenMonoSound => OperatorId::SOUND_OPEN_MONO,
            MediaFileOperation::MixdownSound => OperatorId::SOUND_MIXDOWN,
            MediaFileOperation::OpenFont => OperatorId::FONT_OPEN,
            MediaFileOperation::PasteTextFile => OperatorId::FONT_TEXT_PASTE_FROM_FILE,
            MediaFileOperation::AddMovieStrip => OperatorId::SEQUENCER_MOVIE_STRIP_ADD,
            MediaFileOperation::AddImageStrip => OperatorId::SEQUENCER_IMAGE_STRIP_ADD,
            MediaFileOperation::AddSoundStrip => OperatorId::SEQUENCER_SOUND_STRIP_ADD,
            MediaFileOperation::ChangeStripPath => OperatorId::SEQUENCER_CHANGE_PATH,
            MediaFileOperation::ExportSubtitles => OperatorId::SEQUENCER_EXPORT_SUBTITLES,
            MediaFileOperation::OpenIntoPointer { operator, .. } => *operator,
            MediaFileOperation::AddEmptyImage { .. } => OperatorId::OBJECT_EMPTY_IMAGE_ADD,
            MediaFileOperation::ImportImagePlanes => OperatorId::IMAGE_IMPORT_AS_MESH_PLANES,
            MediaFileOperation::ImportVolume => OperatorId::OBJECT_VOLUME_IMPORT,
            MediaFileOperation::SaveViewerImage => OperatorId::NODE_NW_SAVE_VIEWER,
            MediaFileOperation::ExportUvLayout => OperatorId::UV_EXPORT_LAYOUT,
            MediaFileOperation::SaveTextAs => OperatorId::TEXT_SAVE_AS,
            MediaFileOperation::LoadBrushPreview => OperatorId::BRUSH_ASSET_LOAD_PREVIEW,
            MediaFileOperation::InstallAssetBundle => OperatorId::ASSET_BUNDLE_INSTALL,
            MediaFileOperation::FindMissingFiles => OperatorId::FILE_FIND_MISSING_FILES,
            MediaFileOperation::InstallTheme => OperatorId::PREFERENCES_THEME_INSTALL,
            MediaFileOperation::InstallAddon => OperatorId::PREFERENCES_ADDON_INSTALL,
            MediaFileOperation::InstallAppTemplate => OperatorId::PREFERENCES_APP_TEMPLATE_INSTALL,
            MediaFileOperation::InstallExtension => OperatorId::EXTENSIONS_PACKAGE_INSTALL_FILES,
            MediaFileOperation::InstallStudioLights { .. } => OperatorId::PREFERENCES_STUDIOLIGHT_INSTALL,
            MediaFileOperation::RunPythonFile => OperatorId::SCRIPT_PYTHON_FILE_RUN,
            MediaFileOperation::ExportKeyingSet => OperatorId::ANIM_KEYING_SET_EXPORT,
            MediaFileOperation::OpenFreestyleModule { .. } => OperatorId::SCENE_FREESTYLE_MODULE_OPEN,
            MediaFileOperation::SoundToSamples => OperatorId::GRAPH_SOUND_TO_SAMPLES,
            MediaFileOperation::ImportGreasePencilSvg => OperatorId::WM_GREASE_PENCIL_IMPORT_SVG,
            MediaFileOperation::ExportRigidBodyWorld => OperatorId::RIGIDBODY_WORLD_EXPORT,
            MediaFileOperation::SaveSystemReport => OperatorId::WM_SYSINFO,
            MediaFileOperation::ImportKeymap => OperatorId::PREFERENCES_KEYCONFIG_IMPORT,
            MediaFileOperation::ExportKeymap => OperatorId::PREFERENCES_KEYCONFIG_EXPORT,
        }
    }

    pub fn saves(&self) -> bool {
        matches!(
            self,
            MediaFileOperation::SaveImageAs { .. }
                | MediaFileOperation::MixdownSound
                | MediaFileOperation::ExportSubtitles
                | MediaFileOperation::SaveViewerImage
                | MediaFileOperation::ExportUvLayout
                | MediaFileOperation::SaveTextAs
                | MediaFileOperation::ExportKeyingSet
                | MediaFileOperation::ExportRigidBodyWorld
                | MediaFileOperation::SaveSystemReport
                | MediaFileOperation::ExportKeymap
        )
    }

    pub fn picks_directory(&self) -> bool {
        *self == MediaFileOperation::FindMissingFiles
    }

    pub fn allows_multiple(&self) -> bool {
        matches!(
            self,
            MediaFileOperation::OpenImages
                | MediaFileOperation::OpenClip
                | MediaFileOperation::AddMovieStrip
                | MediaFileOperation::AddImageStrip
                | MediaFileOperation::AddSoundStrip
                | MediaFileOperation::ChangeStripPath
                | MediaFileOperation::AddEmptyImage { .. }
                | MediaFileOperation::ImportImagePlanes
                | MediaFileOperation::ImportVolume
                | MediaFileOperation::InstallExtension
                | MediaFileOperation::InstallStudioLights { .. }
        )
    }

    pub fn offers_relative_path(&self) -> bool {
        matches!(
            self,
            MediaFileOperation::OpenImages
                | MediaFileOperation::OpenClip
                | MediaFileOperation::OpenIntoPointer { operator: OperatorId::IMAGE_OPEN | OperatorId::CLIP_OPEN, .. }
                | MediaFileOperation::ImportVolume
        )
    }

    pub fn extensions(&self) -> &'static [&'static str] {
        match self {
            MediaFileOperation::SaveImageAs { .. } | MediaFileOperation::SaveViewerImage => PICTURE_EXTENSIONS,
            MediaFileOperation::MixdownSound => MIXDOWN_EXTENSIONS,
            MediaFileOperation::ExportSubtitles => &["srt"],
            MediaFileOperation::ExportUvLayout => LAYOUT_EXTENSIONS,
            MediaFileOperation::InstallAssetBundle
            | MediaFileOperation::InstallAppTemplate
            | MediaFileOperation::InstallExtension => &["zip"],
            MediaFileOperation::InstallAddon => &["py", "zip"],
            MediaFileOperation::InstallTheme => &["xml"],
            MediaFileOperation::InstallStudioLights { kind: StudioLightKind::Studio } => &["sl"],
            MediaFileOperation::ExportKeyingSet => &["py"],
            MediaFileOperation::ImportGreasePencilSvg => &["svg"],
            MediaFileOperation::ExportRigidBodyWorld => &["bullet"],
            MediaFileOperation::ImportKeymap | MediaFileOperation::ExportKeymap => &["json"],
            _ => &[],
        }
    }

    pub fn kinds(&self) -> Vec<FileKind> {
        match self {
            MediaFileOperation::OpenIntoPointer { operator: OperatorId::SOUND_OPEN_MONO, .. } => {
                MediaFileOperation::OpenMonoSound.kinds()
            }
            MediaFileOperation::OpenIntoPointer { operator: OperatorId::FONT_OPEN, .. } => {
                MediaFileOperation::OpenFont.kinds()
            }
            MediaFileOperation::OpenIntoPointer { .. } => MediaFileOperation::OpenImages.kinds(),
            MediaFileOperation::OpenImages
            | MediaFileOperation::ReplaceImage { .. }
            | MediaFileOperation::OpenClip
            | MediaFileOperation::AddEmptyImage { .. }
            | MediaFileOperation::ImportImagePlanes => vec![FileKind::Image, FileKind::Movie],
            MediaFileOperation::AddImageStrip
            | MediaFileOperation::LoadBrushPreview
            | MediaFileOperation::InstallStudioLights { kind: StudioLightKind::Matcap | StudioLightKind::World } => {
                vec![FileKind::Image]
            }
            MediaFileOperation::AddMovieStrip => vec![FileKind::Movie],
            MediaFileOperation::OpenSound
            | MediaFileOperation::OpenMonoSound
            | MediaFileOperation::AddSoundStrip
            | MediaFileOperation::SoundToSamples => vec![FileKind::Sound, FileKind::Movie],
            MediaFileOperation::ChangeStripPath => vec![FileKind::Image, FileKind::Movie, FileKind::Sound],
            MediaFileOperation::OpenFont => vec![FileKind::Font],
            MediaFileOperation::PasteTextFile | MediaFileOperation::SaveTextAs => {
                vec![FileKind::Text, FileKind::Script]
            }
            MediaFileOperation::RunPythonFile | MediaFileOperation::OpenFreestyleModule { .. } => {
                vec![FileKind::Script]
            }
            MediaFileOperation::ImportVolume => vec![FileKind::Volume],
            MediaFileOperation::SaveSystemReport => vec![FileKind::Text],
            _ => Vec::new(),
        }
    }

    pub fn starting_filename(&self) -> Option<&'static str> {
        match self {
            MediaFileOperation::SaveSystemReport => Some(SYSTEM_REPORT_NAME),
            MediaFileOperation::ExportKeymap => Some(KEYMAP_FILE_NAME),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn operation_of(operator: OperatorId, choice: &str) -> Option<MediaFileOperation> {
        MediaFileOperation::of_operator(operator, &OperatorChoice::parse_choice(choice))
    }

    #[test]
    fn a_picker_opens_a_file_into_its_pointer() {
        assert_eq!(
            operation_of(OperatorId::FONT_OPEN, "objects[\"Text\"].data.font_bold"),
            Some(MediaFileOperation::OpenIntoPointer {
                operator: OperatorId::FONT_OPEN,
                pointer: "objects[\"Text\"].data.font_bold".to_owned()
            })
        );
        assert_eq!(operation_of(OperatorId::FONT_OPEN, ""), Some(MediaFileOperation::OpenFont));
    }

    #[test]
    fn a_choice_names_the_kind_of_light_or_empty() {
        assert_eq!(
            operation_of(OperatorId::PREFERENCES_STUDIOLIGHT_INSTALL, "matcap"),
            Some(MediaFileOperation::InstallStudioLights { kind: StudioLightKind::Matcap })
        );
        assert_eq!(
            operation_of(OperatorId::PREFERENCES_STUDIOLIGHT_INSTALL, "world"),
            Some(MediaFileOperation::InstallStudioLights { kind: StudioLightKind::World })
        );
        assert_eq!(
            operation_of(OperatorId::OBJECT_EMPTY_IMAGE_ADD, "background"),
            Some(MediaFileOperation::AddEmptyImage { background: true })
        );
        assert_eq!(
            operation_of(OperatorId::OBJECT_EMPTY_IMAGE_ADD, ""),
            Some(MediaFileOperation::AddEmptyImage { background: false })
        );
    }

    #[test]
    fn a_named_file_needs_no_file_selector() {
        assert_eq!(operation_of(OperatorId::SCRIPT_PYTHON_FILE_RUN, "./presets/video.py"), None);
        assert_eq!(operation_of(OperatorId::SCRIPT_PYTHON_FILE_RUN, ""), Some(MediaFileOperation::RunPythonFile));
    }

    #[test]
    fn an_image_operator_waits_for_the_image_it_works_on() {
        assert_eq!(operation_of(OperatorId::IMAGE_REPLACE, ""), None);
        assert_eq!(operation_of(OperatorId::IMAGE_SAVE_AS, "copy"), None);
    }

    #[test]
    fn a_saving_operation_never_takes_several_files() {
        let saving = [
            MediaFileOperation::SaveImageAs { image: 1, copy: false },
            MediaFileOperation::MixdownSound,
            MediaFileOperation::ExportSubtitles,
            MediaFileOperation::SaveTextAs,
        ];

        assert!(saving.iter().all(|operation| operation.saves() && !operation.allows_multiple()));
    }
}
