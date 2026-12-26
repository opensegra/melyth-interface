use melyth_foundation::names::name_words::words_after;

pub const FALLOFF_CURVE_KEY: &str = "falloff";
pub const PROFILE_KEY: &str = "profile";
pub const PROJECTORS_KEY: &str = "projectors";
pub const CACHE_FILE_KEY: &str = "cache_file";
pub const CACHE_LAYERS_KEY: &str = "cache_layers";
pub const CACHE_FILE_RELOAD: &str = "cache_file_reload";
pub const CACHE_FILE_UNLINK: &str = "cache_file_unlink";
pub const CACHE_LAYER_REMOVE: &str = "cache_file_layer_remove";
pub const CACHE_LAYER_MOVE: &str = "cache_file_layer_move";
pub const CACHE_FILE_OPEN: &str = "cache_file";
pub const CACHE_LAYER_ADD: &str = "cache_layer";

const MODIFIER_KEY_PREFIX: &str = "modifier.";

pub fn modifier_widget_key(index: usize, name: &str) -> String {
    format!("{MODIFIER_KEY_PREFIX}{index}.{name}")
}

pub fn modifier_ramp_key(root: &str, name: &str) -> String {
    format!("{root}.{name}")
}

pub fn modifier_index_of_key(key: &str, name: &str) -> Option<usize> {
    let (index, keyed_name) = words_after(key, &["modifier"], '.')?.split_once('.')?;

    (keyed_name == name).then(|| index.parse().ok()).flatten()
}
