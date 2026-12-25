use melyth_action_values::assets::library::data::block_key::DataBlockKey;
use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::operator_names::name_of;
use melyth_foundation::file_browser_view::file_browser_entry::FileKind;

use crate::region::melyth_region_file_open::FileOpenRequest;
use crate::view_state::media_file_operation::MediaFileOperation;
use crate::view_state::melyth_file_select::FileSelectState;

pub const PROJECT_EXTENSION: &str = "melyth";
const UNTITLED_NAME: &str = "untitled";
const BLEND_EXTENSION: &str = "blend";
const OBJ_EXTENSIONS: &[&str] = &["obj"];
const PLY_EXTENSIONS: &[&str] = &["ply"];
const STL_EXTENSIONS: &[&str] = &["stl"];
const USD_EXTENSIONS: &[&str] = &["usdc", "usda", "usd", "usdz"];
const ALEMBIC_EXTENSIONS: &[&str] = &["abc"];
const FBX_EXTENSIONS: &[&str] = &["fbx"];
const GLTF_EXTENSIONS: &[&str] = &["glb", "gltf"];
const MOTION_CAPTURE_EXTENSIONS: &[&str] = &["bvh"];
const SVG_EXTENSIONS: &[&str] = &["svg"];
const IMPORT_MOTION_CLIP_TITLE: &str = "Import Motion Clip";
const SCREENSHOT_TITLE: &str = "Save Screenshot";
const SCREENSHOT_NAME: &str = "screen";
const SCREENSHOT_EXTENSIONS: &[&str] = &["png"];
const SAVE_COPY_TITLE: &str = "Save Copy";
const DANCE_MUSIC_TITLE: &str = "Sync Dance to Music";
const PATTERN_SVG_TITLE: &str = "Export Pattern SVG";
const MUSIC_EXTENSIONS: &[&str] = &["wav", "mp3", "ogg", "flac", "aiff"];
const OPERATOR_PROPERTY_PREFIX: &str = "file_browser.operator.";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileSelectFormat {
    Obj,
    Ply,
    Stl,
    Usd,
    Alembic,
    Fbx,
    FbxLegacy,
    Gltf,
    MotionCapture,
    Svg,
}

impl FileSelectFormat {
    pub const ALL: [FileSelectFormat; 10] = [
        FileSelectFormat::Obj,
        FileSelectFormat::Ply,
        FileSelectFormat::Stl,
        FileSelectFormat::Usd,
        FileSelectFormat::Alembic,
        FileSelectFormat::Fbx,
        FileSelectFormat::FbxLegacy,
        FileSelectFormat::Gltf,
        FileSelectFormat::MotionCapture,
        FileSelectFormat::Svg,
    ];

    pub fn import_operator(self) -> OperatorId {
        match self {
            FileSelectFormat::Obj => OperatorId::WM_OBJ_IMPORT,
            FileSelectFormat::Ply => OperatorId::WM_PLY_IMPORT,
            FileSelectFormat::Stl => OperatorId::WM_STL_IMPORT,
            FileSelectFormat::Usd => OperatorId::WM_USD_IMPORT,
            FileSelectFormat::Alembic => OperatorId::WM_ALEMBIC_IMPORT,
            FileSelectFormat::Fbx => OperatorId::WM_FBX_IMPORT,
            FileSelectFormat::FbxLegacy => OperatorId::IMPORT_SCENE_FBX,
            FileSelectFormat::Gltf => OperatorId::IMPORT_SCENE_GLTF,
            FileSelectFormat::MotionCapture => OperatorId::IMPORT_ANIM_BVH,
            FileSelectFormat::Svg => OperatorId::IMPORT_CURVE_SVG,
        }
    }

    pub fn export_operator(self) -> Option<OperatorId> {
        match self {
            FileSelectFormat::Obj => Some(OperatorId::WM_OBJ_EXPORT),
            FileSelectFormat::Ply => Some(OperatorId::WM_PLY_EXPORT),
            FileSelectFormat::Stl => Some(OperatorId::WM_STL_EXPORT),
            FileSelectFormat::Usd => Some(OperatorId::WM_USD_EXPORT),
            FileSelectFormat::Alembic => Some(OperatorId::WM_ALEMBIC_EXPORT),
            FileSelectFormat::Fbx => Some(OperatorId::EXPORT_SCENE_FBX),
            FileSelectFormat::Gltf => Some(OperatorId::EXPORT_SCENE_GLTF),
            FileSelectFormat::MotionCapture => Some(OperatorId::EXPORT_ANIM_BVH),
            FileSelectFormat::FbxLegacy | FileSelectFormat::Svg => None,
        }
    }

    pub fn extensions(self) -> &'static [&'static str] {
        match self {
            FileSelectFormat::Obj => OBJ_EXTENSIONS,
            FileSelectFormat::Ply => PLY_EXTENSIONS,
            FileSelectFormat::Stl => STL_EXTENSIONS,
            FileSelectFormat::Usd => USD_EXTENSIONS,
            FileSelectFormat::Alembic => ALEMBIC_EXTENSIONS,
            FileSelectFormat::Fbx | FileSelectFormat::FbxLegacy => FBX_EXTENSIONS,
            FileSelectFormat::Gltf => GLTF_EXTENSIONS,
            FileSelectFormat::MotionCapture => MOTION_CAPTURE_EXTENSIONS,
            FileSelectFormat::Svg => SVG_EXTENSIONS,
        }
    }

    pub fn reads_many_files(self) -> bool {
        !matches!(self, FileSelectFormat::Usd | FileSelectFormat::MotionCapture)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileSelectOperation {
    OpenProject,
    RecoverAutoSave,
    SaveProjectAs,
    SaveProjectCopy,
    Link,
    Append,
    RelocateLibrary { library: String },
    RelocateLinkedBlock { target: DataBlockKey },
    Import(FileSelectFormat),
    Export(FileSelectFormat),
    OpenText,
    OpenCacheFile(FileOpenRequest),
    ImportMotionClip,
    ImportReferences,
    DanceMusic,
    ExportPatternSvg,
    SaveScreenshot,
    Media(MediaFileOperation),
}

impl FileSelectOperation {
    pub fn of_operator(operator: OperatorId) -> Option<FileSelectOperation> {
        let fixed = match operator {
            OperatorId::WM_OPEN_MAINFILE => Some(FileSelectOperation::OpenProject),
            OperatorId::WM_RECOVER_AUTO_SAVE => Some(FileSelectOperation::RecoverAutoSave),
            OperatorId::WM_SAVE_AS_MAINFILE => Some(FileSelectOperation::SaveProjectAs),
            OperatorId::WM_LINK => Some(FileSelectOperation::Link),
            OperatorId::WM_APPEND => Some(FileSelectOperation::Append),
            OperatorId::TEXT_OPEN => Some(FileSelectOperation::OpenText),
            _ => None,
        };

        fixed.or_else(|| {
            FileSelectFormat::ALL.into_iter().find_map(|format| {
                if format.import_operator() == operator {
                    return Some(FileSelectOperation::Import(format));
                }

                (format.export_operator() == Some(operator)).then_some(FileSelectOperation::Export(format))
            })
        })
    }

    pub fn operator(&self) -> Option<OperatorId> {
        match self {
            FileSelectOperation::OpenProject => Some(OperatorId::WM_OPEN_MAINFILE),
            FileSelectOperation::RecoverAutoSave => Some(OperatorId::WM_RECOVER_AUTO_SAVE),
            FileSelectOperation::SaveProjectAs => Some(OperatorId::WM_SAVE_AS_MAINFILE),
            FileSelectOperation::SaveProjectCopy => Some(OperatorId::WM_SAVE_AS_MAINFILE),
            FileSelectOperation::Link => Some(OperatorId::WM_LINK),
            FileSelectOperation::Append => Some(OperatorId::WM_APPEND),
            FileSelectOperation::RelocateLibrary { .. } => Some(OperatorId::WM_LIB_RELOCATE),
            FileSelectOperation::RelocateLinkedBlock { .. } => Some(OperatorId::WM_ID_LINKED_RELOCATE),
            FileSelectOperation::Import(format) => Some(format.import_operator()),
            FileSelectOperation::Export(format) => format.export_operator(),
            FileSelectOperation::OpenText => Some(OperatorId::TEXT_OPEN),
            FileSelectOperation::Media(media) => Some(media.operator()),
            FileSelectOperation::OpenCacheFile(_)
            | FileSelectOperation::ImportMotionClip
            | FileSelectOperation::ImportReferences
            | FileSelectOperation::DanceMusic
            | FileSelectOperation::ExportPatternSvg
            | FileSelectOperation::SaveScreenshot => None,
        }
    }

    pub fn title(&self) -> String {
        match self {
            FileSelectOperation::OpenCacheFile(request) => return request.title.to_owned(),
            FileSelectOperation::ImportMotionClip => return IMPORT_MOTION_CLIP_TITLE.to_owned(),
            FileSelectOperation::ImportReferences => return "Import References".to_owned(),
            FileSelectOperation::SaveProjectCopy => return SAVE_COPY_TITLE.to_owned(),
            FileSelectOperation::DanceMusic => return DANCE_MUSIC_TITLE.to_owned(),
            FileSelectOperation::SaveScreenshot => return SCREENSHOT_TITLE.to_owned(),
            FileSelectOperation::ExportPatternSvg => return PATTERN_SVG_TITLE.to_owned(),
            _ => {}
        }

        let idname = self.operator().map_or("", OperatorId::idname);

        name_of(idname).unwrap_or(idname).to_owned()
    }

    pub fn saves(&self) -> bool {
        if let FileSelectOperation::Media(media) = self {
            return media.saves();
        }

        matches!(
            self,
            FileSelectOperation::SaveProjectAs
                | FileSelectOperation::SaveProjectCopy
                | FileSelectOperation::Export(_)
                | FileSelectOperation::ExportPatternSvg
                | FileSelectOperation::SaveScreenshot
        )
    }

    pub fn allows_multiple(&self) -> bool {
        match self {
            FileSelectOperation::Link | FileSelectOperation::Append | FileSelectOperation::ImportReferences => true,
            FileSelectOperation::Import(format) => format.reads_many_files(),
            FileSelectOperation::Media(media) => media.allows_multiple(),
            _ => false,
        }
    }

    pub fn browses_library(&self) -> bool {
        matches!(
            self,
            FileSelectOperation::Link | FileSelectOperation::Append | FileSelectOperation::RelocateLinkedBlock { .. }
        )
    }

    pub fn shows_operator_properties(&self) -> bool {
        if let FileSelectOperation::Media(media) = self {
            return media.offers_relative_path();
        }

        matches!(
            self,
            FileSelectOperation::Link
                | FileSelectOperation::Append
                | FileSelectOperation::RelocateLibrary { .. }
                | FileSelectOperation::RelocateLinkedBlock { .. }
                | FileSelectOperation::Import(_)
                | FileSelectOperation::Export(_)
        )
    }

    pub fn extensions(&self) -> Vec<String> {
        let listed: &[&str] = match self {
            FileSelectOperation::OpenProject | FileSelectOperation::RelocateLibrary { .. } => {
                &[PROJECT_EXTENSION, BLEND_EXTENSION]
            }
            FileSelectOperation::SaveProjectAs
            | FileSelectOperation::SaveProjectCopy
            | FileSelectOperation::RecoverAutoSave => &[PROJECT_EXTENSION],
            FileSelectOperation::Import(format) | FileSelectOperation::Export(format) => format.extensions(),
            FileSelectOperation::OpenCacheFile(request) => request.extensions,
            FileSelectOperation::ImportMotionClip => MOTION_CAPTURE_EXTENSIONS,
            FileSelectOperation::ImportReferences => &["png", "jpg", "jpeg", "webp"],
            FileSelectOperation::DanceMusic => MUSIC_EXTENSIONS,
            FileSelectOperation::ExportPatternSvg => SVG_EXTENSIONS,
            FileSelectOperation::SaveScreenshot => SCREENSHOT_EXTENSIONS,
            FileSelectOperation::Media(media) => media.extensions(),
            FileSelectOperation::Link
            | FileSelectOperation::Append
            | FileSelectOperation::RelocateLinkedBlock { .. }
            | FileSelectOperation::OpenText => &[],
        };

        listed.iter().map(|extension| (*extension).to_owned()).collect()
    }

    pub fn kinds(&self) -> Vec<FileKind> {
        match self {
            FileSelectOperation::OpenText => vec![FileKind::Text, FileKind::Script],
            FileSelectOperation::Media(media) => media.kinds(),
            _ => Vec::new(),
        }
    }

    pub fn flags(&self) -> &'static [FileSelectFlag] {
        match self {
            FileSelectOperation::Link => &LINK_FLAGS,
            FileSelectOperation::Append => &APPEND_FLAGS,
            FileSelectOperation::RelocateLibrary { .. } | FileSelectOperation::RelocateLinkedBlock { .. } => {
                &RELOCATE_FLAGS
            }
            FileSelectOperation::Media(media) if media.offers_relative_path() => &RELOCATE_FLAGS,
            _ => &[],
        }
    }

    pub fn starting_filename(&self) -> String {
        if !self.saves() {
            return String::new();
        }
        if let FileSelectOperation::Media(media) = self
            && let Some(name) = media.starting_filename()
        {
            return name.to_owned();
        }

        match self.extensions().first() {
            Some(extension) if *self == FileSelectOperation::SaveScreenshot => format!("{SCREENSHOT_NAME}.{extension}"),
            Some(extension) => format!("{UNTITLED_NAME}.{extension}"),
            None => UNTITLED_NAME.to_owned(),
        }
    }

    pub fn select_state(&self, directory: Option<String>, filename: String) -> FileSelectState {
        FileSelectState {
            action_title: self.title(),
            saves: self.saves(),
            picks_directory: matches!(self, FileSelectOperation::Media(media) if media.picks_directory()),
            allows_multiple: self.allows_multiple(),
            extensions: self.extensions(),
            kinds: self.kinds(),
            filename,
            directory,
            browses_library: self.browses_library(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FileSelectFlag {
    RelativePath,
    Select,
    ActiveCollection,
    InstanceCollections,
    InstanceObjectData,
    FakeUser,
    LocalizeAll,
}

const LINK_FLAGS: [FileSelectFlag; 5] = [
    FileSelectFlag::RelativePath,
    FileSelectFlag::Select,
    FileSelectFlag::ActiveCollection,
    FileSelectFlag::InstanceCollections,
    FileSelectFlag::InstanceObjectData,
];

const RELOCATE_FLAGS: [FileSelectFlag; 1] = [FileSelectFlag::RelativePath];

const APPEND_FLAGS: [FileSelectFlag; 6] = [
    FileSelectFlag::Select,
    FileSelectFlag::ActiveCollection,
    FileSelectFlag::InstanceCollections,
    FileSelectFlag::InstanceObjectData,
    FileSelectFlag::FakeUser,
    FileSelectFlag::LocalizeAll,
];

impl FileSelectFlag {
    pub const ALL: [FileSelectFlag; 7] = [
        FileSelectFlag::RelativePath,
        FileSelectFlag::Select,
        FileSelectFlag::ActiveCollection,
        FileSelectFlag::InstanceCollections,
        FileSelectFlag::InstanceObjectData,
        FileSelectFlag::FakeUser,
        FileSelectFlag::LocalizeAll,
    ];

    pub fn identifier(self) -> &'static str {
        match self {
            FileSelectFlag::RelativePath => "relative_path",
            FileSelectFlag::Select => "autoselect",
            FileSelectFlag::ActiveCollection => "active_collection",
            FileSelectFlag::InstanceCollections => "instance_collections",
            FileSelectFlag::InstanceObjectData => "instance_object_data",
            FileSelectFlag::FakeUser => "set_fake",
            FileSelectFlag::LocalizeAll => "use_recursive",
        }
    }

    pub fn path(self) -> String {
        format!("{OPERATOR_PROPERTY_PREFIX}{}", self.identifier())
    }

    pub fn of_path(path: &str) -> Option<FileSelectFlag> {
        let identifier = path.strip_prefix(OPERATOR_PROPERTY_PREFIX)?;

        FileSelectFlag::ALL.into_iter().find(|flag| flag.identifier() == identifier)
    }

    pub fn label(self) -> &'static str {
        match self {
            FileSelectFlag::RelativePath => "Relative Path",
            FileSelectFlag::Select => "Select",
            FileSelectFlag::ActiveCollection => "Active Collection",
            FileSelectFlag::InstanceCollections => "Instance Collections",
            FileSelectFlag::InstanceObjectData => "Instance Object Data",
            FileSelectFlag::FakeUser => "Fake User",
            FileSelectFlag::LocalizeAll => "Localize All",
        }
    }

    pub fn tooltip(self) -> &'static str {
        match self {
            FileSelectFlag::RelativePath => "Select the file relative to the project file",
            FileSelectFlag::Select => "Select new objects",
            FileSelectFlag::ActiveCollection => "Put new objects on the active collection",
            FileSelectFlag::InstanceCollections => {
                "Create instances for collections, rather than adding them directly to the scene"
            }
            FileSelectFlag::InstanceObjectData => {
                "Create instances for object data which are not referenced by any objects"
            }
            FileSelectFlag::FakeUser => "Set \"Fake User\" for appended items (except objects and collections)",
            FileSelectFlag::LocalizeAll => {
                "Localize all appended data, including those indirectly linked from other libraries"
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileSelectProperties {
    pub relative_path: bool,
    pub select: bool,
    pub active_collection: bool,
    pub instance_collections: bool,
    pub instance_object_data: bool,
    pub fake_user: bool,
    pub localize_all: bool,
}

impl Default for FileSelectProperties {
    fn default() -> Self {
        Self {
            relative_path: true,
            select: true,
            active_collection: true,
            instance_collections: false,
            instance_object_data: true,
            fake_user: false,
            localize_all: true,
        }
    }
}

impl FileSelectProperties {
    pub fn of_operation(operation: &FileSelectOperation) -> Self {
        Self { instance_collections: *operation == FileSelectOperation::Link, ..Self::default() }
    }

    pub fn flag(&self, flag: FileSelectFlag) -> bool {
        match flag {
            FileSelectFlag::RelativePath => self.relative_path,
            FileSelectFlag::Select => self.select,
            FileSelectFlag::ActiveCollection => self.active_collection,
            FileSelectFlag::InstanceCollections => self.instance_collections,
            FileSelectFlag::InstanceObjectData => self.instance_object_data,
            FileSelectFlag::FakeUser => self.fake_user,
            FileSelectFlag::LocalizeAll => self.localize_all,
        }
    }

    pub fn set_flag(&mut self, flag: FileSelectFlag, shown: bool) {
        let field = match flag {
            FileSelectFlag::RelativePath => &mut self.relative_path,
            FileSelectFlag::Select => &mut self.select,
            FileSelectFlag::ActiveCollection => &mut self.active_collection,
            FileSelectFlag::InstanceCollections => &mut self.instance_collections,
            FileSelectFlag::InstanceObjectData => &mut self.instance_object_data,
            FileSelectFlag::FakeUser => &mut self.fake_user,
            FileSelectFlag::LocalizeAll => &mut self.localize_all,
        };

        *field = shown;
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileSelectRequest {
    pub operation: FileSelectOperation,
    pub directory: Option<String>,
    pub filename: String,
    pub frame_range: Option<(i32, i32)>,
}

impl FileSelectRequest {
    pub fn of_operation(operation: FileSelectOperation) -> Self {
        let filename = operation.starting_filename();

        Self { operation, directory: None, filename, frame_range: None }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileSelectReply {
    Executed { operation: FileSelectOperation, paths: Vec<String>, applied: bool, created: Vec<u64> },
    Cancelled,
}
