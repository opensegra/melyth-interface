#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VectorKind {
    #[default]
    Vector,
    Rotation,
    Whole,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ReferenceKind {
    #[default]
    Object,
    Collection,
    Material,
    Image,
    NodeTree,
    World,
    Texture,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum RowSetting {
    #[default]
    Absent,
    Flag(bool),
    Real(f64),
    Whole(i64),
    Reals {
        numbers: Vec<f64>,
        kind: VectorKind,
    },
    Colour([f32; 4]),
    Text(String),
    Choice(String),
    Reference {
        kind: ReferenceKind,
        id: Option<u64>,
    },
}

impl RowSetting {
    pub fn kind_word(&self) -> &'static str {
        match self {
            Self::Absent => "none",
            Self::Flag(_) => "boolean",
            Self::Real(_) => "float",
            Self::Whole(_) => "int",
            Self::Reals { kind: VectorKind::Vector, .. } => "vector",
            Self::Reals { kind: VectorKind::Rotation, .. } => "rotation",
            Self::Reals { kind: VectorKind::Whole, .. } => "int_vector",
            Self::Colour(_) => "rgba",
            Self::Text(_) => "string",
            Self::Choice(_) => "menu",
            Self::Reference { kind: ReferenceKind::Object, .. } => "object",
            Self::Reference { kind: ReferenceKind::Collection, .. } => "collection",
            Self::Reference { .. } => "data_block",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RowChoice {
    pub identifier: String,
    pub name: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub enum ShownNodeRowKind {
    Socket {
        socket: String,
        is_input: bool,
    },
    Property {
        name: String,
    },
    Panel {
        panel: String,
        expanded: bool,
    },
    #[default]
    Label,
    Widget,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DrawnRow {
    pub kind: ShownNodeRowKind,
    pub top: f32,
    pub height: f32,
    pub title: String,
    pub setting: RowSetting,
    pub subtype: Option<String>,
    pub choices: Vec<RowChoice>,
    pub minimum: Option<f64>,
    pub maximum: Option<f64>,
    pub inactive: bool,
    pub gizmo: Option<GizmoMark>,
    pub pinned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GizmoMark {
    Pin,
    Icon,
}
