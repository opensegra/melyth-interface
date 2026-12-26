use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::asset_catalog::metadata::AssetImportMethod;
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq)]
pub enum DragPayload {
    Named(String),
    Asset(Arc<DraggedAsset>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct DraggedAsset {
    pub name: String,
    pub id_type: AssetIdType,
    pub source: DraggedAssetSource,
}

#[derive(Clone, Debug, PartialEq)]
pub enum DraggedAssetSource {
    ThisProject { data_block: u64 },
    Library { path: String, import_method: AssetImportMethod, uses_instance: bool },
}

pub fn library_file_of(asset_path: &str, asset_name: &str) -> Option<String> {
    let group_path = asset_path.strip_suffix(asset_name)?.strip_suffix('/')?;

    group_path.rsplit_once('/').map(|(file, _)| file.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_library_file_ends_before_the_group_even_when_the_name_holds_a_slash() {
        assert_eq!(library_file_of("/lib/props.melyth/Object/Chair", "Chair").as_deref(), Some("/lib/props.melyth"));
        assert_eq!(library_file_of("/lib/props.melyth/Object/A/B", "A/B").as_deref(), Some("/lib/props.melyth"));
        assert_eq!(library_file_of("/lib/props.melyth/Object/Chair", "Table"), None);
    }
}
