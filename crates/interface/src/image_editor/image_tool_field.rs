#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageToolField {
    UvSticky,
    UvSyncSelect,
    UvSelectIsland,
    UvUseSnap,
    UvSnapIncrement,
    UvSnapGrid,
    UvSnapVertex,
    UvSnapRotationIncrementDegrees,
    UvSnapRotationPrecisionDegrees,
    UvShowSameImage,
    UvUseCustomRegion,
    UvCustomRegion,
    PivotPoint,
    ProportionalEditFalloff,
    SnapTarget,
    UseProportionalEdit,
    UseProportionalConnected,
    ProportionalSize,
    UseSnapTranslate,
    UseSnapRotate,
    UseSnapScale,
}

impl ImageToolField {
    pub const fn reflect_path(self) -> &'static str {
        match self {
            Self::UvSticky => "uv.sticky",
            Self::UvSyncSelect => "uv.sync_select",
            Self::UvSelectIsland => "uv.select_island",
            Self::UvUseSnap => "uv.use_snap",
            Self::UvSnapIncrement => "uv.snap_increment",
            Self::UvSnapGrid => "uv.snap_grid",
            Self::UvSnapVertex => "uv.snap_vertex",
            Self::UvSnapRotationIncrementDegrees => "uv.snap_rotation_increment_degrees",
            Self::UvSnapRotationPrecisionDegrees => "uv.snap_rotation_precision_degrees",
            Self::UvShowSameImage => "uv.show_same_image",
            Self::UvUseCustomRegion => "uv.use_custom_region",
            Self::UvCustomRegion => "uv.custom_region",
            Self::PivotPoint => "transform_pivot_point",
            Self::ProportionalEditFalloff => "proportional_edit_falloff",
            Self::SnapTarget => "snap_target",
            Self::UseProportionalEdit => "use_proportional_edit",
            Self::UseProportionalConnected => "use_proportional_connected",
            Self::ProportionalSize => "proportional_distance",
            Self::UseSnapTranslate => "use_snap_translate",
            Self::UseSnapRotate => "use_snap_rotate",
            Self::UseSnapScale => "use_snap_scale",
        }
    }
}
