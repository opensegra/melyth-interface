#![cfg(test)]

use std::time::Instant;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::{DrawItem, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::tree::blast_radius::BlastRadius;
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::node_id::TreePartId;
use melyth_interface::tree::section_cuts::SectionCuts;
use melyth_interface::tree::sectioned_part_tree::{SectionReads, SectionedPartTree, SectionsLaidOut};
use melyth_interface::tree::widget_reads::WidgetReads;

const PART: TreePartId = TreePartId::VIEWPORT;
const ROW_HEIGHT_POINTS: f32 = 20.0;
const BUDGET_CONTROLS: usize = 200;
const BUDGET_ITEMS_PER_CONTROL: usize = 4;
const UNCHANGED_ADOPT_BUDGET_MICROSECONDS: u128 = 1_000;

struct LaidChrome {
    draws: Vec<DrawItem>,
    targets: Vec<HitTarget>,
    cuts: SectionCuts,
}

fn filled(rect: PointRect, shade: f32) -> DrawItem {
    let colour = Rgba { red: shade, green: shade, blue: shade, alpha: 1.0 };

    DrawItem::RoundBox(RoundBox {
        rect,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: colour,
        fill_bottom: colour,
        outline: colour,
        emboss: None,
    })
}

fn target(control_id: &str, rect: PointRect) -> HitTarget {
    HitTarget { rect, control_id: control_id.to_owned(), enabled: true, ..HitTarget::default() }
}

fn key_of(owner_id: u64) -> DataKey {
    DataKey::of(owner_id, DataField::Name)
}

impl LaidChrome {
    fn new() -> LaidChrome {
        LaidChrome { draws: Vec::new(), targets: Vec::new(), cuts: SectionCuts::default() }
    }

    fn control(&mut self, control_id: &str, row: usize, shade: f32) {
        let rect = PointRect::new(0.0, row as f32 * ROW_HEIGHT_POINTS, 100.0, ROW_HEIGHT_POINTS);

        self.draws.push(filled(rect, shade));
        self.targets.push(target(control_id, rect));
    }

    fn backdrop(&mut self, rect: PointRect) {
        self.draws.push(filled(rect, 0.1));
    }

    fn cut(&mut self, region: RegionType) {
        self.cuts.cut(region, self.draws.len(), self.targets.len());
    }
}

fn header_and_sidebar(hovered_shade: f32) -> LaidChrome {
    let mut laid = LaidChrome::new();

    laid.backdrop(PointRect::new(0.0, 0.0, 400.0, ROW_HEIGHT_POINTS));
    laid.control("viewport.header.mode", 0, 0.3);
    laid.cut(RegionType::Header);
    laid.control("viewport.sidebar.location", 3, hovered_shade);
    laid.control("viewport.sidebar.rotation", 4, 0.3);
    laid.cut(RegionType::Ui);

    laid
}

fn reads() -> SectionReads {
    let widgets = [
        WidgetReads { control_id: "viewport.header.mode".to_owned(), reads: vec![key_of(1)] },
        WidgetReads { control_id: "viewport.sidebar.location".to_owned(), reads: vec![key_of(2)] },
        WidgetReads { control_id: "viewport.sidebar.rotation".to_owned(), reads: vec![key_of(3)] },
    ];

    SectionReads::of(widgets.iter(), &|_| Vec::new())
}

fn adopted(tree: &mut SectionedPartTree, laid: &LaidChrome, reads: &SectionReads) {
    let sections = laid.cuts.clone().into_sections();
    let shown = SectionsLaidOut { draws: &laid.draws, targets: &laid.targets, sections: &sections };

    tree.adopt_sections(shown, &|region, hit| reads.reads_of(region, hit));
}

#[test]
fn each_reference_region_is_a_region_node_and_each_control_a_widget_reading_its_keys() {
    let mut tree = SectionedPartTree::new(PART);
    let laid = header_and_sidebar(0.3);
    let reads = reads();

    adopted(&mut tree, &laid, &reads);

    let header = tree.region_node(RegionType::Header).expect("the header is a region of the part");
    let sidebar = tree.region_node(RegionType::Ui).expect("the sidebar is a region of the part");
    let nodes = tree.tree();

    assert_eq!(nodes.node(header).map(|node| node.kind).ok(), Some(InterfaceNodeKind::Region));
    assert_eq!(nodes.node(sidebar).map(|node| node.kind).ok(), Some(InterfaceNodeKind::Region));

    let drawn: Vec<RegionType> = tree.drawn_sections().map(|(region, _)| region).collect();

    assert_eq!(drawn, [RegionType::Header, RegionType::Ui]);
    assert_eq!(tree.widgets_reading(FieldKey::whole(key_of(2))).len(), 1);
    assert_eq!(tree.widgets_reading(FieldKey::whole(key_of(1))).len(), 1);
    assert_eq!(tree.widget_reads().count(), 3);
}

#[test]
fn a_hover_repaint_reseats_one_widget_and_rebuilds_no_section() {
    let mut tree = SectionedPartTree::new(PART);
    let reads = reads();

    adopted(&mut tree, &header_and_sidebar(0.3), &reads);

    let built = tree.section_builds();
    let reader = tree.widgets_reading(FieldKey::whole(key_of(2)));

    adopted(&mut tree, &header_and_sidebar(0.6), &reads);

    assert_eq!(tree.section_builds(), built);
    assert_eq!(tree.widgets_reading(FieldKey::whole(key_of(2))), reader);
}

#[test]
fn a_new_control_rebuilds_its_own_section_alone() {
    let mut tree = SectionedPartTree::new(PART);
    let reads = reads();

    adopted(&mut tree, &header_and_sidebar(0.3), &reads);

    let header_reader = tree.widgets_reading(FieldKey::whole(key_of(1)));
    let built = tree.section_builds();
    let mut grown = header_and_sidebar(0.3);

    grown.control("viewport.sidebar.scale", 5, 0.3);
    grown.cut(RegionType::Ui);
    adopted(&mut tree, &grown, &reads);

    assert_eq!(tree.section_builds(), built + 1);
    assert_eq!(tree.widgets_reading(FieldKey::whole(key_of(1))), header_reader);
}

#[test]
fn a_canvas_is_a_viewport_layer_beside_the_regions() {
    let mut tree = SectionedPartTree::new(PART);

    tree.show_canvas(true);

    let layer = tree.canvas().expect("the canvas has a layer node");
    let nodes = tree.tree();
    let held = nodes.node(layer).expect("the layer is held");

    assert_eq!(held.kind, InterfaceNodeKind::ViewportLayer);
    assert_eq!(held.parent, tree.area().index);

    tree.show_canvas(false);

    assert!(tree.canvas().is_none());
}

#[test]
fn surface_hits_attach_to_the_section_of_their_region() {
    let mut cuts = SectionCuts::default();

    cuts.cut(RegionType::Header, 2, 1);
    cuts.cut(RegionType::Ui, 5, 1);
    cuts.attach_hits(RegionType::Ui, 1..3);

    let sections = cuts.into_sections();

    assert_eq!(sections.len(), 2);
    assert_eq!(sections[1].hits, vec![1..3]);
}

#[test]
fn an_unchanged_layout_is_adopted_within_the_interaction_budget() {
    let mut tree = SectionedPartTree::new(PART);
    let mut laid = LaidChrome::new();

    for row in 0..BUDGET_CONTROLS {
        for _ in 0..BUDGET_ITEMS_PER_CONTROL {
            laid.control_draw_only(row);
        }

        laid.targets.push(target(&format!("viewport.sidebar.row{row}"), row_rect(row)));
    }

    laid.cut(RegionType::Ui);

    let reads = SectionReads::of(std::iter::empty(), &|_| vec![key_of(9)]);

    adopted(&mut tree, &laid, &reads);

    let started = Instant::now();

    adopted(&mut tree, &laid, &reads);

    let spent = started.elapsed().as_micros();

    assert!(spent < UNCHANGED_ADOPT_BUDGET_MICROSECONDS, "re-adopting an unchanged layout took {spent} µs");
}

fn row_rect(row: usize) -> PointRect {
    PointRect::new(0.0, row as f32 * ROW_HEIGHT_POINTS, 100.0, ROW_HEIGHT_POINTS)
}

impl LaidChrome {
    fn control_draw_only(&mut self, row: usize) {
        self.draws.push(filled(row_rect(row), 0.3));
    }
}

fn adopted_radius(tree: &mut SectionedPartTree, laid: &LaidChrome, reads: &SectionReads) -> BlastRadius {
    let sections = laid.cuts.clone().into_sections();
    let shown = SectionsLaidOut { draws: &laid.draws, targets: &laid.targets, sections: &sections };

    tree.adopt_sections(shown, &|region, hit| reads.reads_of(region, hit))
}

#[test]
fn a_section_laid_out_the_same_again_repaints_nothing_and_builds_nothing() {
    let mut tree = SectionedPartTree::new(PART);
    let laid = header_and_sidebar(0.3);
    let reads = SectionReads::of(std::iter::empty(), &|_| vec![key_of(9)]);

    adopted(&mut tree, &laid, &reads);

    let builds = tree.section_builds();
    let radius = adopted_radius(&mut tree, &laid, &reads);

    assert_eq!(radius, BlastRadius::default());
    assert_eq!(tree.section_builds(), builds);
}

#[test]
fn a_section_that_changes_and_changes_back_is_repainted_both_times() {
    let mut tree = SectionedPartTree::new(PART);
    let reads = SectionReads::of(std::iter::empty(), &|_| vec![key_of(9)]);

    adopted(&mut tree, &header_and_sidebar(0.3), &reads);

    let hovered = adopted_radius(&mut tree, &header_and_sidebar(0.6), &reads);
    let restored = adopted_radius(&mut tree, &header_and_sidebar(0.3), &reads);

    assert!(hovered.widgets_repainted > 0, "{hovered:?}");
    assert_eq!(restored.widgets_repainted, hovered.widgets_repainted, "{restored:?}");
}

#[test]
fn two_cuts_apart_in_one_region_stay_two_sections() {
    let mut cuts = SectionCuts::default();

    cuts.cut_apart(RegionType::Header, 2, 0);
    cuts.cut_apart(RegionType::Header, 5, 1);

    let sections = cuts.into_sections();

    assert_eq!(sections.len(), 2);
    assert_eq!((sections[0].draws.clone(), sections[1].draws.clone()), (0..2, 2..5));
}
