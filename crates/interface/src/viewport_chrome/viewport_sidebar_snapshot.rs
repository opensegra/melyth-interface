#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CollectionMark {
    HoldsSelected,
    HoldsObjects,
    #[default]
    HoldsNothing,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectionRowFacts {
    pub id: u64,
    pub name: String,
    pub starts_group: bool,
    pub mark: CollectionMark,
    pub shown: bool,
    pub parent_shown: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollectionsFacts {
    pub local: bool,
    pub rows: Vec<CollectionRowFacts>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustomPropertyKind {
    Real,
    Whole,
    Flag,
    Text,
    Reals(u8),
    Other,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomPropertyFacts {
    pub name: String,
    pub kind: CustomPropertyKind,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PointMedianFacts {
    pub heading: String,
    pub points: usize,
    pub single: bool,
    pub nurbs_weight: bool,
    pub softbody_weight: bool,
    pub radius: bool,
    pub tilt: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetaElementFacts {
    pub root: String,
    pub element_type: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SidebarFacts {
    pub meta_element: Option<Option<MetaElementFacts>>,
    pub collections: Option<CollectionsFacts>,
    pub custom_properties: Vec<CustomPropertyFacts>,
    pub point_median: Option<PointMedianFacts>,
    pub cameras: Vec<String>,
    pub through_camera_frame: bool,
}
