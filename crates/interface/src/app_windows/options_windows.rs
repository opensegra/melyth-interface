pub mod alembic_options;
pub mod collection_exporters_options;
pub mod fbx_options;
pub mod file_options;
pub mod gltf_export_options;
pub mod gltf_import_options;
pub mod image_options;
pub mod library_options;
pub mod mesh_export_options;
pub mod mesh_import_options;
pub mod motion_capture_options;
pub mod option_rows;
pub mod usd_options;

use alembic_options::{alembic_export_layout, alembic_import_layout};
use collection_exporters_options::collection_exporters_layout;
use fbx_options::{fbx_export_layout, fbx_import_layout, fbx_legacy_import_layout};
use file_options::{find_missing_files_layout, open_project_layout};
use gltf_export_options::gltf_export_layout;
use gltf_import_options::gltf_import_layout;
use image_options::image_export_layout;
use library_options::{append_layout, link_layout};
use mesh_export_options::{obj_export_layout, ply_export_layout, stl_export_layout};
use mesh_import_options::{obj_import_layout, ply_import_layout, stl_import_layout};
use motion_capture_options::{motion_capture_export_layout, motion_capture_import_layout};
use usd_options::{usd_export_layout, usd_import_layout};

use crate::app_windows::form_definition::FormDefinition;

pub static OPTIONS_WINDOWS: [(&str, FormDefinition); 23] = [
    ("import.obj", FormDefinition::plain(obj_import_layout)),
    ("export.obj", FormDefinition::plain(obj_export_layout)),
    ("import.stl", FormDefinition::plain(stl_import_layout)),
    ("export.stl", FormDefinition::plain(stl_export_layout)),
    ("import.ply", FormDefinition::plain(ply_import_layout)),
    ("export.ply", FormDefinition::plain(ply_export_layout)),
    ("import.gltf", FormDefinition::plain(gltf_import_layout)),
    ("export.gltf", FormDefinition::plain(gltf_export_layout)),
    ("import.fbx", FormDefinition::plain(fbx_import_layout)),
    ("import.fbx_legacy", FormDefinition::plain(fbx_legacy_import_layout)),
    ("export.fbx", FormDefinition::plain(fbx_export_layout)),
    ("import.usd", FormDefinition::plain(usd_import_layout)),
    ("export.usd", FormDefinition::plain(usd_export_layout)),
    ("import.alembic", FormDefinition::plain(alembic_import_layout)),
    ("export.alembic", FormDefinition::plain(alembic_export_layout)),
    ("import.motion_capture", FormDefinition::plain(motion_capture_import_layout)),
    ("export.motion_capture", FormDefinition::plain(motion_capture_export_layout)),
    ("export.image", FormDefinition::plain(image_export_layout)),
    ("collection_exporters", FormDefinition::plain(collection_exporters_layout)),
    ("file.open", FormDefinition::plain(open_project_layout)),
    ("file.find_missing", FormDefinition::plain(find_missing_files_layout)),
    ("library.link", FormDefinition::plain(link_layout)),
    ("library.append", FormDefinition::plain(append_layout)),
];
