use melyth_action_values::io::export::gltf::GltfExportSettings;
use melyth_action_values::io::export::{
    ALL_FBX_OBJECT_TYPES, FbxExportSettings, FbxObjectType, IoAxis, IoAxisRole, ObjExportSettings, PlyExportSettings,
    StlExportSettings,
};
use melyth_action_values::io::import::motion_capture::{MotionCaptureExportSettings, MotionCaptureImportSettings};
use melyth_action_values::io::import::{
    FbxImportSettings, FbxLegacyImportSettings, GltfImportSettings, ObjImportSettings, PlyImportSettings,
    StlImportSettings,
};
use melyth_action_values::rigging::alembic::{AlembicExportSettings, AlembicImportSettings};
use melyth_action_values::rigging::collection::exporter::ExporterSettings;
use melyth_action_values::rigging::usd_settings::{UsdExportSettings, UsdImportSettings};
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::view_state::file_select_operation::{FileSelectFormat, FileSelectOperation};

pub const FORMAT_SETTING_PREFIX: &str = "file_browser.format.";
pub const EXPORTER_SETTING_PREFIX: &str = "exporter.";
pub const OBJECT_TYPE_PREFIX: &str = "object_types.";
const AXIS_PAIRS: [(&str, &str); 3] = [
    ("forward_axis", "up_axis"),
    ("axis_forward", "axis_up"),
    ("export_global_forward_selection", "export_global_up_selection"),
];
const FRAME_RANGES: [(&str, &str); 3] = [("start_frame", "end_frame"), ("start", "end"), ("frame_start", "frame_end")];

#[derive(Clone, Debug, PartialEq)]
pub enum FileFormatSettings {
    ImportObj(ObjImportSettings),
    ExportObj(ObjExportSettings),
    ImportStl(StlImportSettings),
    ExportStl(StlExportSettings),
    ImportPly(PlyImportSettings),
    ExportPly(PlyExportSettings),
    ImportGltf(GltfImportSettings),
    ExportGltf(GltfExportSettings),
    ImportFbx(FbxImportSettings),
    ImportFbxLegacy(FbxLegacyImportSettings),
    ExportFbx(FbxExportSettings),
    ImportUsd(UsdImportSettings),
    ExportUsd(UsdExportSettings),
    ImportAlembic(AlembicImportSettings),
    ExportAlembic(AlembicExportSettings),
    ImportMotionCapture(MotionCaptureImportSettings),
    ExportMotionCapture(MotionCaptureExportSettings),
}

pub fn format_setting_path(field: &str) -> String {
    format!("{FORMAT_SETTING_PREFIX}{field}")
}

pub fn object_type_field(kind: FbxObjectType) -> String {
    let name = match kind.shown() {
        Some(ShownValue::Choice(name)) => name,
        _ => String::new(),
    };

    format!("{OBJECT_TYPE_PREFIX}{name}")
}

impl FileFormatSettings {
    pub fn of_operation(operation: &FileSelectOperation) -> Option<FileFormatSettings> {
        let settings = match operation {
            FileSelectOperation::Import(FileSelectFormat::Obj) => Self::ImportObj(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Obj) => Self::ExportObj(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::Stl) => Self::ImportStl(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Stl) => Self::ExportStl(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::Ply) => Self::ImportPly(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Ply) => Self::ExportPly(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::Gltf) => Self::ImportGltf(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Gltf) => Self::ExportGltf(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::Fbx) => Self::ImportFbx(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::FbxLegacy) => Self::ImportFbxLegacy(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Fbx) => Self::ExportFbx(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::Usd) => Self::ImportUsd(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Usd) => Self::ExportUsd(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::Alembic) => Self::ImportAlembic(Default::default()),
            FileSelectOperation::Export(FileSelectFormat::Alembic) => Self::ExportAlembic(Default::default()),
            FileSelectOperation::Import(FileSelectFormat::MotionCapture) => {
                Self::ImportMotionCapture(Default::default())
            }
            FileSelectOperation::Export(FileSelectFormat::MotionCapture) => {
                Self::ExportMotionCapture(Default::default())
            }
            _ => return None,
        };

        Some(settings)
    }

    pub fn of_exporter(export: &ExporterSettings) -> FileFormatSettings {
        match export {
            ExporterSettings::Obj(settings) => Self::ExportObj(settings.clone()),
            ExporterSettings::Stl(settings) => Self::ExportStl(settings.clone()),
            ExporterSettings::Ply(settings) => Self::ExportPly(settings.clone()),
            ExporterSettings::Fbx(settings) => Self::ExportFbx(settings.clone()),
            ExporterSettings::Usd(settings) => Self::ExportUsd(settings.clone()),
            ExporterSettings::Alembic(settings) => Self::ExportAlembic(settings.clone()),
            ExporterSettings::Gltf(settings) => Self::ExportGltf(settings.clone()),
        }
    }

    pub fn into_exporter(self) -> Option<ExporterSettings> {
        match self {
            Self::ExportObj(settings) => Some(ExporterSettings::Obj(settings)),
            Self::ExportStl(settings) => Some(ExporterSettings::Stl(settings)),
            Self::ExportPly(settings) => Some(ExporterSettings::Ply(settings)),
            Self::ExportFbx(settings) => Some(ExporterSettings::Fbx(settings)),
            Self::ExportUsd(settings) => Some(ExporterSettings::Usd(settings)),
            Self::ExportAlembic(settings) => Some(ExporterSettings::Alembic(settings)),
            Self::ExportGltf(settings) => Some(ExporterSettings::Gltf(settings)),
            _ => None,
        }
    }

    pub fn form_id(&self) -> &'static str {
        match self {
            Self::ImportObj(_) => "import.obj",
            Self::ExportObj(_) => "export.obj",
            Self::ImportStl(_) => "import.stl",
            Self::ExportStl(_) => "export.stl",
            Self::ImportPly(_) => "import.ply",
            Self::ExportPly(_) => "export.ply",
            Self::ImportGltf(_) => "import.gltf",
            Self::ExportGltf(_) => "export.gltf",
            Self::ImportFbx(_) => "import.fbx",
            Self::ImportFbxLegacy(_) => "import.fbx_legacy",
            Self::ExportFbx(_) => "export.fbx",
            Self::ImportUsd(_) => "import.usd",
            Self::ExportUsd(_) => "export.usd",
            Self::ImportAlembic(_) => "import.alembic",
            Self::ExportAlembic(_) => "export.alembic",
            Self::ImportMotionCapture(_) => "import.motion_capture",
            Self::ExportMotionCapture(_) => "export.motion_capture",
        }
    }

    pub fn fields(&self) -> &dyn FieldReflect {
        match self {
            Self::ImportObj(settings) => settings,
            Self::ExportObj(settings) => settings,
            Self::ImportStl(settings) => settings,
            Self::ExportStl(settings) => settings,
            Self::ImportPly(settings) => settings,
            Self::ExportPly(settings) => settings,
            Self::ImportGltf(settings) => settings,
            Self::ExportGltf(settings) => settings,
            Self::ImportFbx(settings) => settings,
            Self::ImportFbxLegacy(settings) => settings,
            Self::ExportFbx(settings) => settings,
            Self::ImportUsd(settings) => settings,
            Self::ExportUsd(settings) => settings,
            Self::ImportAlembic(settings) => settings,
            Self::ExportAlembic(settings) => settings,
            Self::ImportMotionCapture(settings) => settings,
            Self::ExportMotionCapture(settings) => settings,
        }
    }

    fn fields_mut(&mut self) -> &mut dyn FieldReflect {
        match self {
            Self::ImportObj(settings) => settings,
            Self::ExportObj(settings) => settings,
            Self::ImportStl(settings) => settings,
            Self::ExportStl(settings) => settings,
            Self::ImportPly(settings) => settings,
            Self::ExportPly(settings) => settings,
            Self::ImportGltf(settings) => settings,
            Self::ExportGltf(settings) => settings,
            Self::ImportFbx(settings) => settings,
            Self::ImportFbxLegacy(settings) => settings,
            Self::ExportFbx(settings) => settings,
            Self::ImportUsd(settings) => settings,
            Self::ExportUsd(settings) => settings,
            Self::ImportAlembic(settings) => settings,
            Self::ExportAlembic(settings) => settings,
            Self::ImportMotionCapture(settings) => settings,
            Self::ExportMotionCapture(settings) => settings,
        }
    }

    pub fn file_extension(&self) -> Option<&'static str> {
        match self {
            Self::ExportGltf(settings) => Some(settings.file_extension()),
            _ => None,
        }
    }

    pub fn writes_object_type(&self, kind: FbxObjectType) -> Option<bool> {
        match self {
            Self::ExportFbx(settings) => Some(settings.writes(kind)),
            _ => None,
        }
    }

    pub fn set_setting(&mut self, field: &str, shown: &ShownValue) -> bool {
        if field.starts_with(OBJECT_TYPE_PREFIX) {
            return self.set_object_type(field, shown);
        }
        if !self.fields_mut().set_field(field, shown) {
            return false;
        }

        self.keep_axes_apart(field);

        true
    }

    pub fn set_frame_range(&mut self, (first, last): (i32, i32)) {
        let fields = self.fields_mut();

        for (start, end) in FRAME_RANGES {
            if fields.field(start).is_some() && fields.field(end).is_some() {
                fields.set_field(start, &ShownValue::Whole(first.into()));
                fields.set_field(end, &ShownValue::Whole(last.into()));
            }
        }
    }

    fn set_object_type(&mut self, field: &str, shown: &ShownValue) -> bool {
        let Self::ExportFbx(settings) = self else { return false };
        let ShownValue::Flag(written) = shown else { return false };
        let Some(kind) = ALL_FBX_OBJECT_TYPES.into_iter().find(|kind| object_type_field(*kind) == field) else {
            return false;
        };

        settings.object_types.retain(|held| *held != kind);

        if *written {
            settings.object_types.push(kind);
        }

        true
    }

    fn axis_at(&self, field: &str) -> Option<IoAxis> {
        IoAxis::from_shown(&self.fields().field(field)?)
    }

    fn keep_axes_apart(&mut self, changed: &str) {
        let Some((forward, up)) = AXIS_PAIRS.into_iter().find(|(forward, up)| changed == *forward || changed == *up)
        else {
            return;
        };
        let (Some(forward_axis), Some(up_axis)) = (self.axis_at(forward), self.axis_at(up)) else { return };

        let role = if changed == forward { IoAxisRole::Forward } else { IoAxisRole::Up };
        let (forward_axis, up_axis) = IoAxis::kept_apart((forward_axis, up_axis), role);
        let fields = self.fields_mut();

        for (field, axis) in [(forward, forward_axis), (up, up_axis)] {
            if let Some(shown) = axis.shown() {
                fields.set_field(field, &shown);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exporting(format: FileSelectFormat) -> FileFormatSettings {
        FileFormatSettings::of_operation(&FileSelectOperation::Export(format))
            .unwrap_or_else(|| panic!("{format:?} has no export settings"))
    }

    #[test]
    fn a_changed_axis_moves_the_other_when_both_lie_along_one_line() {
        let mut settings = exporting(FileSelectFormat::Obj);
        let up = IoAxis::Y.shown().unwrap_or(ShownValue::Missing);

        assert!(settings.set_setting("forward_axis", &up));
        assert_eq!(settings.axis_at("forward_axis"), Some(IoAxis::Y));
        assert_eq!(settings.axis_at("up_axis"), Some(IoAxis::Z));
    }

    #[test]
    fn an_exporter_s_settings_return_unchanged() {
        for handler in ["obj", "stl", "ply", "fbx", "usd", "alembic", "gltf2"] {
            let export = ExporterSettings::for_handler(&format!("IO_FH_{handler}"))
                .unwrap_or_else(|| panic!("{handler} has no settings"));

            assert_eq!(FileFormatSettings::of_exporter(&export).into_exporter(), Some(export));
        }
    }

    #[test]
    fn an_object_type_is_written_only_while_it_is_on() {
        let mut settings = exporting(FileSelectFormat::Fbx);
        let kind = ALL_FBX_OBJECT_TYPES[0];

        assert!(settings.set_setting(&object_type_field(kind), &ShownValue::Flag(false)));
        assert_eq!(settings.writes_object_type(kind), Some(false));
        assert!(settings.set_setting(&object_type_field(kind), &ShownValue::Flag(true)));
        assert_eq!(settings.writes_object_type(kind), Some(true));
    }

    #[test]
    fn the_frame_range_of_the_scene_reaches_the_formats_that_write_frames() {
        let mut settings = exporting(FileSelectFormat::Obj);

        settings.set_frame_range((10, 40));

        assert_eq!(settings.fields().field("start_frame"), Some(ShownValue::Whole(10)));
        assert_eq!(settings.fields().field("end_frame"), Some(ShownValue::Whole(40)));
    }
}
