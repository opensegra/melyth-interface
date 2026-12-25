use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::operations::row_operation::MENU_PREFIX;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ImageMenuName {
    ImageMtView,
    ImageMtViewZoom,
    InfoMtArea,
    ImageMtImage,
    ImageMtImageInvert,
    ImageMtImageTransform,
    ImageMtSelect,
    UvSelectLasso,
    UvSelectSimilar,
    ImageMtSelectAllByTrait,
    ImageMtSelectLinked,
    ImageMtUvs,
    UvMoveOnAxis,
    ImageMtUvsTransform,
    ImageMtUvsMirror,
    ImageMtUvsSnap,
    ImageMtUvsMerge,
    ImageMtUvsSplit,
    ImageMtUvsUnwrap,
    ImageMtUvsAlign,
    ImageMtUvsShowhide,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImageMenuLine {
    Item {
        item: ImageMenuItem,
        label: &'static str,
        arrives: Option<&'static str>,
        icon: Option<&'static str>,
        toggle: bool,
    },
    Submenu {
        menu: ImageMenuName,
        label: &'static str,
        arrives: Option<&'static str>,
        icon: Option<&'static str>,
    },
    Separator,
}

impl ImageMenuName {
    pub const ALL: [ImageMenuName; 21] = [
        ImageMenuName::ImageMtView,
        ImageMenuName::ImageMtViewZoom,
        ImageMenuName::InfoMtArea,
        ImageMenuName::ImageMtImage,
        ImageMenuName::ImageMtImageInvert,
        ImageMenuName::ImageMtImageTransform,
        ImageMenuName::ImageMtSelect,
        ImageMenuName::UvSelectLasso,
        ImageMenuName::UvSelectSimilar,
        ImageMenuName::ImageMtSelectAllByTrait,
        ImageMenuName::ImageMtSelectLinked,
        ImageMenuName::ImageMtUvs,
        ImageMenuName::UvMoveOnAxis,
        ImageMenuName::ImageMtUvsTransform,
        ImageMenuName::ImageMtUvsMirror,
        ImageMenuName::ImageMtUvsSnap,
        ImageMenuName::ImageMtUvsMerge,
        ImageMenuName::ImageMtUvsSplit,
        ImageMenuName::ImageMtUvsUnwrap,
        ImageMenuName::ImageMtUvsAlign,
        ImageMenuName::ImageMtUvsShowhide,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            ImageMenuName::ImageMtView => "IMAGE_MT_view",
            ImageMenuName::ImageMtViewZoom => "IMAGE_MT_view_zoom",
            ImageMenuName::InfoMtArea => "INFO_MT_area",
            ImageMenuName::ImageMtImage => "IMAGE_MT_image",
            ImageMenuName::ImageMtImageInvert => "IMAGE_MT_image_invert",
            ImageMenuName::ImageMtImageTransform => "IMAGE_MT_image_transform",
            ImageMenuName::ImageMtSelect => "IMAGE_MT_select",
            ImageMenuName::UvSelectLasso => "uv.select_lasso",
            ImageMenuName::UvSelectSimilar => "uv.select_similar",
            ImageMenuName::ImageMtSelectAllByTrait => "IMAGE_MT_select_all_by_trait",
            ImageMenuName::ImageMtSelectLinked => "IMAGE_MT_select_linked",
            ImageMenuName::ImageMtUvs => "IMAGE_MT_uvs",
            ImageMenuName::UvMoveOnAxis => "uv.move_on_axis",
            ImageMenuName::ImageMtUvsTransform => "IMAGE_MT_uvs_transform",
            ImageMenuName::ImageMtUvsMirror => "IMAGE_MT_uvs_mirror",
            ImageMenuName::ImageMtUvsSnap => "IMAGE_MT_uvs_snap",
            ImageMenuName::ImageMtUvsMerge => "IMAGE_MT_uvs_merge",
            ImageMenuName::ImageMtUvsSplit => "IMAGE_MT_uvs_split",
            ImageMenuName::ImageMtUvsUnwrap => "IMAGE_MT_uvs_unwrap",
            ImageMenuName::ImageMtUvsAlign => "IMAGE_MT_uvs_align",
            ImageMenuName::ImageMtUvsShowhide => "IMAGE_MT_uvs_showhide",
        }
    }

    pub fn popup_id(self) -> String {
        format!("{MENU_PREFIX}{}", self.id())
    }

    pub const fn title(self) -> &'static str {
        match self {
            ImageMenuName::ImageMtView => "View",
            ImageMenuName::ImageMtViewZoom => "Zoom",
            ImageMenuName::InfoMtArea => "Area",
            ImageMenuName::ImageMtImage => "Image",
            ImageMenuName::ImageMtImageInvert => "Invert",
            ImageMenuName::ImageMtImageTransform => "Transform",
            ImageMenuName::ImageMtSelect => "Select",
            ImageMenuName::UvSelectLasso => "Lasso Select",
            ImageMenuName::UvSelectSimilar => "Select Similar",
            ImageMenuName::ImageMtSelectAllByTrait => "Select All by Trait",
            ImageMenuName::ImageMtSelectLinked => "Select Linked",
            ImageMenuName::ImageMtUvs => "UV",
            ImageMenuName::UvMoveOnAxis => "Move on Axis",
            ImageMenuName::ImageMtUvsTransform => "Transform",
            ImageMenuName::ImageMtUvsMirror => "Mirror",
            ImageMenuName::ImageMtUvsSnap => "Snap",
            ImageMenuName::ImageMtUvsMerge => "Merge",
            ImageMenuName::ImageMtUvsSplit => "Split",
            ImageMenuName::ImageMtUvsUnwrap => "Unwrap",
            ImageMenuName::ImageMtUvsAlign => "Align",
            ImageMenuName::ImageMtUvsShowhide => "Show/Hide Faces",
        }
    }

    pub const fn lines(self) -> &'static [ImageMenuLine] {
        match self {
            ImageMenuName::ImageMtView => &IMAGE_MT_VIEW,
            ImageMenuName::ImageMtViewZoom => &IMAGE_MT_VIEW_ZOOM,
            ImageMenuName::InfoMtArea => &INFO_MT_AREA,
            ImageMenuName::ImageMtImage => &IMAGE_MT_IMAGE,
            ImageMenuName::ImageMtImageInvert => &IMAGE_MT_IMAGE_INVERT,
            ImageMenuName::ImageMtImageTransform => &IMAGE_MT_IMAGE_TRANSFORM,
            ImageMenuName::ImageMtSelect => &IMAGE_MT_SELECT,
            ImageMenuName::UvSelectLasso => &UV_SELECT_LASSO,
            ImageMenuName::UvSelectSimilar => &UV_SELECT_SIMILAR,
            ImageMenuName::ImageMtSelectAllByTrait => &IMAGE_MT_SELECT_ALL_BY_TRAIT,
            ImageMenuName::ImageMtSelectLinked => &IMAGE_MT_SELECT_LINKED,
            ImageMenuName::ImageMtUvs => &IMAGE_MT_UVS,
            ImageMenuName::UvMoveOnAxis => &UV_MOVE_ON_AXIS,
            ImageMenuName::ImageMtUvsTransform => &IMAGE_MT_UVS_TRANSFORM,
            ImageMenuName::ImageMtUvsMirror => &IMAGE_MT_UVS_MIRROR,
            ImageMenuName::ImageMtUvsSnap => &IMAGE_MT_UVS_SNAP,
            ImageMenuName::ImageMtUvsMerge => &IMAGE_MT_UVS_MERGE,
            ImageMenuName::ImageMtUvsSplit => &IMAGE_MT_UVS_SPLIT,
            ImageMenuName::ImageMtUvsUnwrap => &IMAGE_MT_UVS_UNWRAP,
            ImageMenuName::ImageMtUvsAlign => &IMAGE_MT_UVS_ALIGN,
            ImageMenuName::ImageMtUvsShowhide => &IMAGE_MT_UVS_SHOWHIDE,
        }
    }
}

#[rustfmt::skip]
static IMAGE_MT_VIEW: [ImageMenuLine; 22] = [
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowRegionToolbar, label: "Toolbar", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowRegionUi, label: "Sidebar", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowRegionToolHeader, label: "Tool Settings", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowRegionAssetShelf, label: "Asset Shelf", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowRegionHud, label: "Adjust Last Operation", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::PropertyUseRealtimeUpdate, label: "Realtime Updates", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowMetadata, label: "Show Metadata", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewSelected, label: "Frame Selected", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewAll, label: "Frame All", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewCenterCursor, label: "Center View to Cursor", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtViewZoom, label: "Zoom", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageRenderBorder, label: "Render Region", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageClearRenderBorder, label: "Clear Render Region", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageCycleRenderSlot, label: "Render Slot Cycle Next", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageCycleRenderSlotReverse, label: "Render Slot Cycle Previous", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::PropertyShowUvLocalView, label: "Show Same Material", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Submenu { menu: ImageMenuName::InfoMtArea, label: "Area", arrives: None, icon: None },
];

#[rustfmt::skip]
static IMAGE_MT_VIEW_ZOOM: [ImageMenuLine; 12] = [
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio18, label: "Zoom 1:8", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio14, label: "Zoom 1:4", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio12, label: "Zoom 1:2", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio11, label: "Zoom 1:1", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio21, label: "Zoom 2:1", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio41, label: "Zoom 4:1", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomRatio81, label: "Zoom 8:1", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomIn, label: "Zoom In", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomOut, label: "Zoom Out", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewAllFitView, label: "Zoom to Fit", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageViewZoomBorder, label: "Zoom Region...", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static INFO_MT_AREA: [ImageMenuLine; 10] = [
    ImageMenuLine::Item { item: ImageMenuItem::ScreenRegionQuadview, label: "Toggle Quad View", arrives: Some("#2300"), icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ScreenAreaSplit, label: "Horizontal Split", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ScreenAreaSplitVertical, label: "Vertical Split", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ScreenScreenFullArea, label: "Maximize Area", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ScreenScreenFullAreaUseHidePanels, label: "Focus Mode", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ScreenAreaDupli, label: "Duplicate Area into New Window", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ScreenAreaClose, label: "Close Area", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_IMAGE: [ImageMenuLine; 25] = [
    ImageMenuLine::Item { item: ImageMenuItem::ImageNew, label: "New...", arrives: None, icon: Some("FILE_NEW"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageOpen, label: "Open...", arrives: None, icon: Some("FILE_FOLDER"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageReadViewlayers, label: "Open Cached Render", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageReplace, label: "Replace...", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageReload, label: "Reload", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageExternalEdit, label: "Edit Externally", arrives: Some("#2783"), icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageClipboardCopy, label: "Copy", arrives: Some("#2783"), icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageClipboardPaste, label: "Paste", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageSave, label: "Save", arrives: None, icon: Some("FILE_TICK"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageSaveAs, label: "Save As...", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageSaveAsCopy, label: "Save a Copy...", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageSaveSequence, label: "Save Sequence", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageSaveAllModified, label: "Save All Images", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtImageInvert, label: "Invert", arrives: None, icon: None },
    ImageMenuLine::Item { item: ImageMenuItem::ImageResize, label: "Resize", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtImageTransform, label: "Transform", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageUnpack, label: "Unpack", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImagePack, label: "Pack", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::PaletteExtractFromImage, label: "Extract Palette", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_IMAGE_INVERT: [ImageMenuLine; 6] = [
    ImageMenuLine::Item { item: ImageMenuItem::ImageInvertInvertBInvertGInvertR, label: "Invert Image Colors", arrives: None, icon: Some("IMAGE_RGB"), toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageInvertInvertR, label: "Invert Red Channel", arrives: None, icon: Some("RGB_RED"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageInvertInvertG, label: "Invert Green Channel", arrives: None, icon: Some("RGB_GREEN"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageInvertInvertB, label: "Invert Blue Channel", arrives: None, icon: Some("RGB_BLUE"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageInvertInvertA, label: "Invert Alpha Channel", arrives: None, icon: Some("IMAGE_ALPHA"), toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_IMAGE_TRANSFORM: [ImageMenuLine; 6] = [
    ImageMenuLine::Item { item: ImageMenuItem::ImageFlipUseFlipX, label: "Flip Horizontally", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageFlipUseFlipY, label: "Flip Vertically", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::ImageRotateOrthogonal, label: "Rotate 90° Clockwise", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageRotateOrthogonal270, label: "Rotate 90° Counter-Clockwise", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::ImageRotateOrthogonal180, label: "Rotate 180°", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_SELECT: [ImageMenuLine; 17] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectAllSelect, label: "All", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectAllDeselect, label: "None", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectAllInvert, label: "Invert", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectBox, label: "Box Select", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectBoxPinned, label: "Box Select Pinned", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectCircle, label: "Circle Select", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Submenu { menu: ImageMenuName::UvSelectLasso, label: "Lasso Select", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectMore, label: "More", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectLess, label: "Less", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Submenu { menu: ImageMenuName::UvSelectSimilar, label: "Select Similar", arrives: None, icon: None },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtSelectLinked, label: "Select Linked", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSplit, label: "Select Split", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtSelectAllByTrait, label: "Select All by Trait", arrives: None, icon: None },
];

#[rustfmt::skip]
static UV_SELECT_LASSO: [ImageMenuLine; 3] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectLasso, label: "Set", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectLassoAdd, label: "Extend", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectLassoSub, label: "Subtract", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static UV_SELECT_SIMILAR: [ImageMenuLine; 10] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarPin, label: "Pinned", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarLength, label: "Length", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarLength3d, label: "Length 3D", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarArea, label: "Area", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarArea3d, label: "Area 3D", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarMaterial, label: "Material", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarObject, label: "Object", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarSides, label: "Polygon Sides", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarWinding, label: "Winding", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSimilarFace, label: "Amount of Faces in Island", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_SELECT_ALL_BY_TRAIT: [ImageMenuLine; 4] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectTile, label: "Tile", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectPinned, label: "Pinned", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectOverlap, label: "Overlap", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectByWinding, label: "Winding", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_SELECT_LINKED: [ImageMenuLine; 2] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectLinked, label: "Linked", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvShortestPathSelect, label: "Shortest Path", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS: [ImageMenuLine; 41] = [
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsTransform, label: "Transform", arrives: None, icon: None },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsMirror, label: "Mirror", arrives: None, icon: None },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsSnap, label: "Snap", arrives: None, icon: None },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyLockBounds, label: "Constrain to Image Bounds", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Separator,
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsMerge, label: "Merge", arrives: None, icon: None },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsSplit, label: "Split", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvRipMove, label: "Rip Move UVs", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::PropertyUseLiveUnwrap, label: "Live Unwrap", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsUnwrap, label: "Unwrap", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvPin, label: "Pin", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvPinClear, label: "Unpin", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvPinInvert, label: "Invert Pins", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvMarkSeam, label: "Mark Seam", arrives: None, icon: Some("EDGE_SEAM"), toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvMarkSeamClear, label: "Clear Seam", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSeamsFromIslands, label: "Seams from Islands", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvPackIslands, label: "Pack Islands", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvAverageIslandsScale, label: "Average Islands Scale", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvArrangeIslands, label: "Arrange/Align Islands", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvCustomRegionSet, label: "Set User Region", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::PropertyUseUvCustomRegion, label: "Custom Region", arrives: None, icon: None, toggle: true },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvMinimizeStretch, label: "Minimize Stretch", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvStitch, label: "Stitch", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsAlign, label: "Align", arrives: None, icon: None },
    ImageMenuLine::Item { item: ImageMenuItem::UvAlignRotation, label: "Align Rotation", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Submenu { menu: ImageMenuName::UvMoveOnAxis, label: "Move on Axis", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvCopy, label: "Copy UVs", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvPaste, label: "Paste UVs", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Submenu { menu: ImageMenuName::ImageMtUvsShowhide, label: "Show/Hide Faces", arrives: None, icon: None },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvReset, label: "Reset", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvExportLayout, label: "Export UV Layout", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static UV_MOVE_ON_AXIS: [ImageMenuLine; 3] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvMoveOnAxisDynamic, label: "Dynamic", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvMoveOnAxisPixel, label: "Pixel", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvMoveOnAxis, label: "UDIM", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_TRANSFORM: [ImageMenuLine; 10] = [
    ImageMenuLine::Item { item: ImageMenuItem::TransformTranslate, label: "Move", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::TransformRotate, label: "Rotate", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::TransformResize, label: "Resize", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::TransformShear, label: "Shear", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::TransformVertSlide, label: "Vertex Slide", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::TransformEdgeSlide, label: "Edge Slide", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvRandomizeUvTransform, label: "Randomize", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_MIRROR: [ImageMenuLine; 4] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvCopyMirroredFaces, label: "Copy Mirrored UV Coords", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::TransformMirrorConstraintAxis0, label: "X Axis", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::TransformMirrorConstraintAxis1, label: "Y Axis", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_SNAP: [ImageMenuLine; 8] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapSelected, label: "Selected to Pixels", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapSelectedCursor, label: "Selected to Cursor", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapSelectedCursorOffset, label: "Selected to Cursor (Offset)", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapSelectedAdjacentUnselected, label: "Selected to Adjacent Unselected", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapCursor, label: "Cursor to Pixels", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapCursorSelected, label: "Cursor to Selected", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapCursorOrigin, label: "Cursor to Origin", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_MERGE: [ImageMenuLine; 4] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvWeld, label: "At Center", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSnapSelectedCursor, label: "At Cursor", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvRemoveDoubles, label: "By Distance", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_SPLIT: [ImageMenuLine; 1] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvSelectSplit, label: "Selection", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_UNWRAP: [ImageMenuLine; 11] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvUnwrapAngleBased, label: "Unwrap Angle Based", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvUnwrap, label: "Unwrap Conformal", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvUnwrapMinimumStretch, label: "Unwrap Minimum Stretch", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvSmartProject, label: "Smart UV Project...", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvLightmapPack, label: "Lightmap Pack...", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvFollowActiveQuads, label: "Follow Active Quads...", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Separator,
    ImageMenuLine::Item { item: ImageMenuItem::UvCubeProject, label: "Cube Projection", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvCylinderProject, label: "Cylinder Projection", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvSphereProject, label: "Sphere Projection", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_ALIGN: [ImageMenuLine; 6] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvAlignAlignS, label: "Straighten", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvAlignAlignT, label: "Straighten X", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvAlignAlignU, label: "Straighten Y", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvAlign, label: "Align Auto", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvAlignAlignX, label: "Align Vertically", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvAlignAlignY, label: "Align Horizontally", arrives: None, icon: None, toggle: false },
];

#[rustfmt::skip]
static IMAGE_MT_UVS_SHOWHIDE: [ImageMenuLine; 3] = [
    ImageMenuLine::Item { item: ImageMenuItem::UvReveal, label: "Reveal Hidden", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvHide, label: "Hide Selected", arrives: None, icon: None, toggle: false },
    ImageMenuLine::Item { item: ImageMenuItem::UvHideUnselected, label: "Hide Unselected", arrives: None, icon: None, toggle: false },
];
