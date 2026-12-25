use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_interface::region::path_key_quoting::quoted;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::panels::modifier_widget_keys::{
    CACHE_FILE_KEY, CACHE_FILE_OPEN, CACHE_LAYER_ADD, modifier_widget_key,
};
use melyth_interface::region::melyth_region_file_open::{CACHE_FILE_EXTENSIONS, FileOpenRequest, FileOpenTarget};
use melyth_interface::region::properties_editor::PropertiesEditor;

pub fn file_open_request(
    engine: &EngineSnapshot,
    editor: &PropertiesEditor,
    operation: &PressedOperation,
) -> Option<FileOpenRequest> {
    let PressedOperation::FileOpen { kind, index } = operation else { return None };

    let index = *index;
    let part = engine.active_part()?;
    let modifier = editor.content().modifiers.get(index)?.name.clone();

    let (title, target) = match kind.as_str() {
        CACHE_FILE_OPEN => ("Open Cache File", FileOpenTarget::OpenCacheFile { part: part.0, modifier }),
        CACHE_LAYER_ADD => {
            let root = editor.content().panel_root_of(&modifier_widget_key(index, CACHE_FILE_KEY))?;
            let cache_file = engine
                .data_block_rows(DataBlockKind::CacheFile)
                .into_iter()
                .find(|found| format!("cache_files[\"{}\"]", quoted(&found.name)) == root)?;

            ("Add Layer", FileOpenTarget::AddCacheFileLayer { cache_file: cache_file.id })
        }
        _ => return None,
    };

    Some(FileOpenRequest { operator: operation.control_id(), title, extensions: &CACHE_FILE_EXTENSIONS, target })
}
