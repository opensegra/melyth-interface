pub const CACHE_FILE_EXTENSIONS: [&str; 5] = ["abc", "usd", "usda", "usdc", "usdz"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileOpenTarget {
    OpenCacheFile { part: u64, modifier: String },
    AddCacheFileLayer { cache_file: u64 },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOpenRequest {
    pub operator: String,
    pub title: &'static str,
    pub extensions: &'static [&'static str],
    pub target: FileOpenTarget,
}
