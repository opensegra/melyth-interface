use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::panels::modifier_widget_keys::{CACHE_FILE_OPEN, CACHE_LAYER_ADD};
use melyth_interface::region::cache_file_cards::{cache_file_user, shown_cache_file};
use melyth_interface::region::melyth_region_file_open::{CACHE_FILE_EXTENSIONS, FileOpenRequest, FileOpenTarget};
use melyth_interface::region::properties_editor::PropertiesEditor;

pub fn file_open_request(
    engine: &dyn SnapshotReads,
    editor: &PropertiesEditor,
    operation: &PressedOperation,
) -> Option<FileOpenRequest> {
    let PressedOperation::FileOpen { kind, stack, index } = operation else { return None };
    let place = (*stack, *index);

    let (title, target) = match kind.as_str() {
        CACHE_FILE_OPEN => (
            "Open Cache File",
            FileOpenTarget::OpenCacheFile { user: cache_file_user(engine, editor.content(), place)? },
        ),
        CACHE_LAYER_ADD => (
            "Add Layer",
            FileOpenTarget::AddCacheFileLayer { cache_file: shown_cache_file(engine, editor.content(), place)? },
        ),
        _ => return None,
    };

    Some(FileOpenRequest { operator: operation.control_id(), title, extensions: &CACHE_FILE_EXTENSIONS, target })
}
