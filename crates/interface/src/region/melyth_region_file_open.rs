use melyth_action_values::rigging::cache_file_users::CacheFileUser;

pub const CACHE_FILE_EXTENSIONS: [&str; 5] = ["abc", "usd", "usda", "usdc", "usdz"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOpenTarget {
    OpenCacheFile { user: CacheFileUser },
    AddCacheFileLayer { cache_file: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOpenRequest {
    pub operator: String,
    pub title: &'static str,
    pub extensions: &'static [&'static str],
    pub target: FileOpenTarget,
}
