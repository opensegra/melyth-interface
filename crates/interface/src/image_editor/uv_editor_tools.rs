use melyth_actions_core::uv::uv_action::{UvSculptTool, UvSelectOperation};
use melyth_actions::annotation_action::AnnotateMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UvEditorTool {
    Tweak,
    #[default]
    SelectBox,
    SelectCircle,
    SelectLasso,
    Cursor,
    Move,
    Rotate,
    Scale,
    Transform,
    Annotate,
    AnnotateLine,
    AnnotatePolygon,
    AnnotateEraser,
    RipRegion,
    Grab,
    Relax,
    Pinch,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UvModalKind {
    Move,
    Rotate,
    Scale,
    Shear,
    VertexSlide,
    EdgeSlide,
}

impl UvEditorTool {
    pub const ALL: [Self; 17] = [
        Self::Tweak,
        Self::SelectBox,
        Self::SelectCircle,
        Self::SelectLasso,
        Self::Cursor,
        Self::Move,
        Self::Rotate,
        Self::Scale,
        Self::Transform,
        Self::Annotate,
        Self::AnnotateLine,
        Self::AnnotatePolygon,
        Self::AnnotateEraser,
        Self::RipRegion,
        Self::Grab,
        Self::Relax,
        Self::Pinch,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Tweak => "Tweak",
            Self::SelectBox => "Select Box",
            Self::SelectCircle => "Select Circle",
            Self::SelectLasso => "Select Lasso",
            Self::Cursor => "Cursor",
            Self::Move => "Move",
            Self::Rotate => "Rotate",
            Self::Scale => "Scale",
            Self::Transform => "Transform",
            Self::Annotate => "Annotate",
            Self::AnnotateLine => "Annotate Line",
            Self::AnnotatePolygon => "Annotate Polygon",
            Self::AnnotateEraser => "Annotate Eraser",
            Self::RipRegion => "Rip Region",
            Self::Grab => "Grab",
            Self::Relax => "Relax",
            Self::Pinch => "Pinch",
        }
    }

    pub fn annotate_mode(self) -> Option<AnnotateMode> {
        match self {
            Self::Annotate => Some(AnnotateMode::Draw),
            Self::AnnotateLine => Some(AnnotateMode::DrawStraight),
            Self::AnnotatePolygon => Some(AnnotateMode::DrawPoly),
            Self::AnnotateEraser => Some(AnnotateMode::Eraser),
            _ => None,
        }
    }

    pub fn idname(self) -> &'static str {
        match self {
            Self::Tweak => "builtin.select",
            Self::SelectBox => "builtin.select_box",
            Self::SelectCircle => "builtin.select_circle",
            Self::SelectLasso => "builtin.select_lasso",
            Self::Cursor => "builtin.cursor",
            Self::Move => "builtin.move",
            Self::Rotate => "builtin.rotate",
            Self::Scale => "builtin.scale",
            Self::Transform => "builtin.transform",
            Self::Annotate => "builtin.annotate",
            Self::AnnotateLine => "builtin.annotate_line",
            Self::AnnotatePolygon => "builtin.annotate_polygon",
            Self::AnnotateEraser => "builtin.annotate_eraser",
            Self::RipRegion => "builtin.rip_region",
            Self::Grab => "sculpt.uv_sculpt_grab",
            Self::Relax => "sculpt.uv_sculpt_relax",
            Self::Pinch => "sculpt.uv_sculpt_pinch",
        }
    }

    pub fn from_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.title() == title)
    }

    pub fn keymap(self) -> &'static str {
        match self {
            Self::Tweak => "Image Editor Tool: Uv, Tweak",
            Self::SelectBox => "Image Editor Tool: Uv, Select Box",
            Self::SelectCircle => "Image Editor Tool: Uv, Select Circle",
            Self::SelectLasso => "Image Editor Tool: Uv, Select Lasso",
            Self::Cursor => "Image Editor Tool: Uv, Cursor",
            Self::Move => "Image Editor Tool: Uv, Move",
            Self::Rotate => "Image Editor Tool: Uv, Rotate",
            Self::Scale => "Image Editor Tool: Uv, Scale",
            Self::Transform => "Image Editor Tool: Uv, Transform",
            Self::Annotate => "Generic Tool: Annotate",
            Self::AnnotateLine => "Generic Tool: Annotate Line",
            Self::AnnotatePolygon => "Generic Tool: Annotate Polygon",
            Self::AnnotateEraser => "Generic Tool: Annotate Eraser",
            Self::RipRegion => "Image Editor Tool: Uv, Rip Region",
            Self::Grab => "Image Editor Tool: Uv, Grab",
            Self::Relax => "Image Editor Tool: Uv, Relax",
            Self::Pinch => "Image Editor Tool: Uv, Pinch",
        }
    }

    pub fn sculpt_brush(self) -> Option<UvSculptTool> {
        match self {
            Self::Grab => Some(UvSculptTool::Grab),
            Self::Relax => Some(UvSculptTool::Relax),
            Self::Pinch => Some(UvSculptTool::Pinch),
            _ => None,
        }
    }

    pub fn modal_kind(self) -> Option<UvModalKind> {
        match self {
            Self::Tweak | Self::Move | Self::Transform | Self::RipRegion => Some(UvModalKind::Move),
            Self::Rotate => Some(UvModalKind::Rotate),
            Self::Scale => Some(UvModalKind::Scale),
            _ => None,
        }
    }

    pub fn selects_by_region(self) -> bool {
        matches!(self, Self::SelectBox | Self::SelectCircle | Self::SelectLasso)
    }
}

pub const SELECT_MODES: [UvSelectOperation; 5] = [
    UvSelectOperation::Set,
    UvSelectOperation::Add,
    UvSelectOperation::Subtract,
    UvSelectOperation::Difference,
    UvSelectOperation::Intersect,
];

pub fn select_mode_title(mode: UvSelectOperation) -> &'static str {
    match mode {
        UvSelectOperation::Set => "Set",
        UvSelectOperation::Add => "Extend",
        UvSelectOperation::Subtract => "Subtract",
        UvSelectOperation::Difference => "Difference",
        UvSelectOperation::Intersect => "Intersect",
    }
}

pub fn select_mode_icon(mode: UvSelectOperation) -> &'static str {
    match mode {
        UvSelectOperation::Set => "SELECT_SET",
        UvSelectOperation::Add => "SELECT_EXTEND",
        UvSelectOperation::Subtract => "SELECT_SUBTRACT",
        UvSelectOperation::Difference => "SELECT_DIFFERENCE",
        UvSelectOperation::Intersect => "SELECT_INTERSECT",
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OneShotSelect {
    #[default]
    None,
    Box,
    BoxPinned,
    Circle,
    Lasso(UvSelectOperation),
    CustomRegion,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoxPurpose {
    Zoom,
    RenderRegion,
}
