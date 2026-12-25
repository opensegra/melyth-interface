use std::collections::HashMap;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::components::widget_mark::WidgetMark;
use crate::fields::panel_field::FIELD_KEY_OWNER;
use crate::hit_path::hit_list::HitTarget;
use crate::layout::region_frame::{PlacedRegion, RegionType};
use crate::screen::part_tree_view::PartTreeView;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::node_id::TreePartId;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct WidgetPlace {
    pub region: RegionType,
    pub control_id: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContainerStep {
    pub kind: InterfaceNodeKind,
    pub ordinal: u32,
}

pub struct AreaWidgetInputs<'shown> {
    pub area_id: i64,
    pub placed_regions: &'shown [PlacedRegion],
    pub content: PointRect,
    pub items: &'shown [DrawItem],
    pub translated_len: usize,
    pub targets: &'shown [HitTarget],
    pub control_reads: &'shown HashMap<String, Vec<DataKey>>,
    pub region_reads: &'shown dyn Fn(RegionType) -> Vec<DataKey>,
    pub part_tree: Option<PartTreeView<'shown>>,
}

pub(crate) struct SortedWidget {
    pub(crate) place: WidgetPlace,
    pub(crate) reads: Vec<DataKey>,
    pub(crate) field_reads: Vec<FieldKey>,
    pub(crate) path: Vec<ContainerStep>,
    pub(crate) part: TreePartId,
    pub(crate) bounds: PointRect,
    pub(crate) marks: Vec<WidgetMark>,
    pub(crate) first_item: usize,
    pub(crate) hit_rect: Option<PointRect>,
}

impl SortedWidget {
    pub(crate) fn grafted(place: WidgetPlace, field_reads: Vec<FieldKey>, path: Vec<ContainerStep>) -> SortedWidget {
        let reads = sorted_reads(
            field_reads.iter().map(|read| read.key).filter(|key| key.owner_id != FIELD_KEY_OWNER).collect(),
        );

        SortedWidget {
            place,
            reads,
            field_reads,
            path,
            part: TreePartId::AREA,
            bounds: PointRect::new(0.0, 0.0, 0.0, 0.0),
            marks: Vec::new(),
            first_item: usize::MAX,
            hit_rect: None,
        }
    }

    pub(crate) fn derived(
        place: WidgetPlace,
        reads: Vec<DataKey>,
        bounds: PointRect,
        hit_rect: Option<PointRect>,
    ) -> Self {
        SortedWidget {
            place,
            field_reads: reads.iter().copied().map(FieldKey::whole).collect(),
            reads,
            path: Vec::new(),
            part: TreePartId::AREA,
            bounds,
            marks: Vec::new(),
            first_item: usize::MAX,
            hit_rect,
        }
    }
}

pub(crate) struct ShownRegion {
    pub(crate) region: RegionType,
    pub(crate) rect: PointRect,
    pub(crate) reads: Vec<DataKey>,
}

pub(crate) fn decoration_id_of(region: RegionType) -> String {
    format!("{region:?}.decoration")
}

pub(crate) fn sorted_reads(mut reads: Vec<DataKey>) -> Vec<DataKey> {
    reads.sort_unstable();
    reads.dedup();

    reads
}
