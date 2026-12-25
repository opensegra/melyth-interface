use melyth_actions::mask::mask_action::MaskSelectMode;
use melyth_actions::annotation_action::AnnotateMode;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MaskEditorTool {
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaskModalKind {
    Move,
    Rotate,
    Scale,
}

impl MaskEditorTool {
    pub const ALL: [Self; 13] = [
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
        }
    }

    pub fn icon(self) -> &'static str {
        match self {
            Self::Tweak => "ops.generic.select",
            Self::SelectBox => "ops.generic.select_box",
            Self::SelectCircle => "ops.generic.select_circle",
            Self::SelectLasso => "ops.generic.select_lasso",
            Self::Cursor => "ops.generic.cursor",
            Self::Move => "ops.transform.translate",
            Self::Rotate => "ops.transform.rotate",
            Self::Scale => "ops.transform.resize",
            Self::Transform => "ops.transform.transform",
            Self::Annotate => "ops.gpencil.draw",
            Self::AnnotateLine => "ops.gpencil.draw.line",
            Self::AnnotatePolygon => "ops.gpencil.draw.poly",
            Self::AnnotateEraser => "ops.gpencil.draw.eraser",
        }
    }

    pub fn keymap(self) -> &'static str {
        match self {
            Self::Tweak => "Image Editor Tool: Mask, Tweak",
            Self::SelectBox => "Image Editor Tool: Mask, Select Box",
            Self::SelectCircle => "Image Editor Tool: Mask, Select Circle",
            Self::SelectLasso => "Image Editor Tool: Mask, Select Lasso",
            Self::Cursor => "Image Editor Tool: Mask, Cursor",
            Self::Move => "Image Editor Tool: Mask, Move",
            Self::Rotate => "Image Editor Tool: Mask, Rotate",
            Self::Scale => "Image Editor Tool: Mask, Scale",
            Self::Transform => "Image Editor Tool: Mask, Transform",
            Self::Annotate => "Generic Tool: Annotate",
            Self::AnnotateLine => "Generic Tool: Annotate Line",
            Self::AnnotatePolygon => "Generic Tool: Annotate Polygon",
            Self::AnnotateEraser => "Generic Tool: Annotate Eraser",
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
        }
    }

    pub fn from_title(title: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|tool| tool.title() == title)
    }

    pub fn modal_kind(self) -> Option<MaskModalKind> {
        match self {
            Self::Tweak | Self::Move => Some(MaskModalKind::Move),
            Self::Rotate => Some(MaskModalKind::Rotate),
            Self::Scale | Self::Transform => Some(MaskModalKind::Scale),
            _ => None,
        }
    }
}

pub fn mask_select_mode(subtracts: bool, extends: bool) -> MaskSelectMode {
    if subtracts {
        MaskSelectMode::Sub
    } else if extends {
        MaskSelectMode::Add
    } else {
        MaskSelectMode::Set
    }
}
