use melyth_action_values::document::reference::ReferenceId;
use melyth_connection_values::joint_side::JointSide;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::layout_tree::ChoiceOption;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PixelPoint {
    pub x: f32,
    pub y: f32,
}

impl PixelPoint {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn plus(self, other: PixelPoint) -> PixelPoint {
        PixelPoint::new(self.x + other.x, self.y + other.y)
    }

    pub fn minus(self, other: PixelPoint) -> PixelPoint {
        PixelPoint::new(self.x - other.x, self.y - other.y)
    }

    pub fn scaled(self, factor: f32) -> PixelPoint {
        PixelPoint::new(self.x * factor, self.y * factor)
    }

    pub fn length(self) -> f32 {
        self.x.hypot(self.y)
    }

    pub fn is_zero(self) -> bool {
        self.x == 0.0 && self.y == 0.0
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OutlinePoint {
    pub anchor: PixelPoint,
    pub handle_in: PixelPoint,
    pub handle_out: PixelPoint,
    pub mirrored: bool,
}

impl OutlinePoint {
    pub fn corner(anchor: PixelPoint) -> Self {
        Self { anchor, handle_in: PixelPoint::default(), handle_out: PixelPoint::default(), mirrored: true }
    }

    pub fn smooth(anchor: PixelPoint, out: PixelPoint) -> Self {
        Self { anchor, handle_in: out.scaled(-1.0), handle_out: out, mirrored: true }
    }

    pub fn is_corner(&self) -> bool {
        self.handle_in.is_zero() && self.handle_out.is_zero()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlineShown {
    pub points: Vec<OutlinePoint>,
    pub closed: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceModeShown {
    pub id: String,
    pub title: String,
    pub icon: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GuidesShown {
    pub top: f32,
    pub bottom: f32,
    pub center: f32,
    pub height_metres: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceShown {
    pub id: u64,
    pub name: String,
    pub view_id: String,
    pub view_label: String,
    pub width_pixels: f32,
    pub height_pixels: f32,
    pub picture: PictureId,
    pub background_hidden: bool,
    pub guides: Option<GuidesShown>,
    pub aligned: bool,
    pub top_or_bottom: bool,
    pub height_metres: f64,
    pub offset_u: f64,
    pub offset_v: f64,
    pub flip: bool,
}

impl ReferenceShown {
    pub fn label(&self) -> String {
        format!("{} · {}", self.name, self.view_label)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JointCheckShown {
    pub placed_views: usize,
    pub seen_views: usize,
    pub solved: bool,
    pub height_disagreement_cm: Option<f32>,
    pub view_error_px: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct JointShown {
    pub name: String,
    pub title: String,
    pub side: JointSide,
    pub parent: Option<String>,
    pub mark: Option<PixelPoint>,
    pub placed: bool,
    pub width: Option<[PixelPoint; 2]>,
    pub check: Option<JointCheckShown>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct JointRequestShown {
    pub joint: String,
    pub reference: u64,
    pub prompt: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CageHandleShown {
    pub bone: String,
    pub ring: usize,
    pub side: String,
    pub at: PixelPoint,
    pub centre: PixelPoint,
}

#[derive(Clone, Debug, PartialEq)]
pub struct CageShown {
    pub bone: String,
    pub title: String,
    pub section_title: String,
    pub rings_along: Vec<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLineShown {
    pub position_pixels: f32,
    pub index: i64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridShown {
    pub spacing_pixels: f32,
    pub origin: PixelPoint,
    pub rows: Vec<GridLineShown>,
    pub columns: Vec<GridLineShown>,
    pub width_pixels: f32,
    pub height_pixels: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartShown {
    pub id: u64,
    pub name: String,
    pub is_mesh: bool,
    pub icon: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutlineStatus {
    pub label: String,
    pub closed: Option<bool>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ViewAlignment {
    pub label: String,
    pub top_or_bottom: bool,
    pub aligned: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReferenceEditorSnapshot {
    pub modes: Store<ReferenceModeShown>,
    pub references: Store<ReferenceShown>,
    pub view_choices: Vec<ChoiceOption>,
    pub part: Option<PartShown>,
    pub outline: Option<OutlineShown>,
    pub other_outlines: Vec<OutlineShown>,
    pub cutouts: Vec<OutlineShown>,
    pub outline_statuses: Vec<OutlineStatus>,
    pub alignments: Vec<ViewAlignment>,
    pub has_skeleton: bool,
    pub joints: Vec<JointShown>,
    pub measure_order: Vec<String>,
    pub next_joint: Option<JointRequestShown>,
    pub has_checklist: bool,
    pub placed_joints: usize,
    pub required_joints: usize,
    pub suggested_edges: Option<[PixelPoint; 2]>,
    pub cage_handles: Vec<CageHandleShown>,
    pub cages: Vec<CageShown>,
    pub grid: Option<GridShown>,
    pub aligned_height_metres: Option<f32>,
}

impl ReferenceEditorSnapshot {
    pub fn reference(&self, id: ReferenceId) -> Option<&ReferenceShown> {
        self.references.by_id(id.0)
    }

    pub fn joint(&self, name: &str) -> Option<&JointShown> {
        self.joints.iter().find(|joint| joint.name == name)
    }
}

impl StoredBlock for ReferenceShown {
    type Key = u64;

    fn store_key(&self) -> u64 {
        self.id
    }
}

impl StoredBlock for ReferenceModeShown {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}
