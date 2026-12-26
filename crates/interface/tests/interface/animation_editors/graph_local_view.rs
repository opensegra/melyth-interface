use melyth_action_values::animation_core_values::animation_channels::CurveRef;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, CurveKeyPoint, CurveLine, FrameRange,
};
use melyth_interface::animation_editors::editor_colours::baked_end_colour;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::draw_list::DrawItem;

fn curve(key: &str, index: u32, selected: bool) -> CurveLine {
    let reference = CurveRef {
        owner: AnimatedOwner::Object(PartId(1)),
        action: None,
        slot: None,
        path: "location".to_owned(),
        index,
    };

    CurveLine {
        key: key.to_owned(),
        name: key.to_owned(),
        reference: Some(reference),
        colour: None,
        selected,
        locked: false,
        muted: false,
        hidden: false,
        active: false,
        points: vec![CurveKeyPoint { frame: 40.0, ..CurveKeyPoint::default() }],
        samples: Vec::new(),
        sampled: FrameRange { first: 0.0, last: 100.0 },
        baked_ends: None,
    }
}

fn channel(key: &str, kind: ChannelLineKind, depth: u32) -> ChannelLine {
    ChannelLine { depth, ..ChannelLine::new(key, key, kind) }
}

fn two_curves() -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels: vec![
            channel("cube", ChannelLineKind::Owner, 0),
            channel("x", ChannelLineKind::Curve, 1),
            channel("lamp", ChannelLineKind::Owner, 0),
            channel("y", ChannelLineKind::Curve, 1),
        ],
        curves: vec![curve("x", 0, true), curve("y", 1, false)],
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn region_of(kind: AnimationEditorKind, snapshot: AnimationEditorsSnapshot) -> AnimationEditorsRegion {
    let mut region = AnimationEditorsRegion::new(kind, "area.curves");

    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 400.0, pixels_per_point: 2.0 });
    region.adopt(snapshot);

    region
}

fn shown_keys(region: &AnimationEditorsRegion) -> (Vec<&str>, Vec<&str>) {
    let snapshot = region.snapshot();

    (
        snapshot.channels.iter().map(|line| line.key.as_str()).collect(),
        snapshot.curves.iter().map(|curve| curve.key.as_str()).collect(),
    )
}

#[test]
fn local_view_keeps_the_selected_curves_and_their_parents_through_a_refresh() {
    let mut region = region_of(AnimationEditorKind::Graph, two_curves());

    assert!(region.toggle_local_view(true));
    assert_eq!(shown_keys(&region), (vec!["cube", "x"], vec!["x"]));

    region.adopt(two_curves());

    assert_eq!(shown_keys(&region), (vec!["cube", "x"], vec!["x"]));
}

#[test]
fn a_curve_is_followed_by_what_it_animates_when_its_row_moves() {
    let mut region = region_of(AnimationEditorKind::Graph, two_curves());

    region.toggle_local_view(false);

    let mut moved = two_curves();

    moved.curves = vec![curve("x", 1, false), curve("y", 0, true)];
    region.adopt(moved);

    assert_eq!(shown_keys(&region), (vec!["lamp", "y"], vec!["y"]));
}

#[test]
fn leaving_local_view_flies_back_and_shows_every_curve_again() {
    let mut region = region_of(AnimationEditorKind::Graph, two_curves());
    let before = region.view_range();

    region.toggle_local_view(true);
    while region.advance_time(0.02) {}
    assert!(region.toggle_local_view(true));
    while region.advance_time(0.02) {}

    let after = region.view_range();

    assert!((after.first - before.first).abs() < 0.01 && (after.last - before.last).abs() < 0.01, "{after:?}");

    region.adopt(two_curves());

    assert_eq!(region.snapshot().curves.len(), 2);
}

#[test]
fn local_view_ends_when_none_of_its_curves_is_left() {
    let mut region = region_of(AnimationEditorKind::Graph, two_curves());

    region.toggle_local_view(true);
    region.adopt(AnimationEditorsSnapshot { curves: vec![curve("y", 1, false)], ..two_curves() });

    assert!(!region.shows_local_view());
    assert_eq!(region.snapshot().curves.len(), 1);
}

#[test]
fn local_view_needs_a_selected_curve_and_is_not_for_drivers() {
    let unselected = AnimationEditorsSnapshot { curves: vec![curve("x", 0, false)], ..two_curves() };

    assert!(!region_of(AnimationEditorKind::Graph, unselected).toggle_local_view(true));
    assert!(!region_of(AnimationEditorKind::Drivers, two_curves()).toggle_local_view(true));
}

#[test]
fn a_baked_curve_shows_a_cross_at_both_ends() -> Result<(), Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(&std::fs::read("/System/Library/Fonts/SFNS.ttf")?, 2.0)?;
    let mut baked = two_curves();

    for line in &mut baked.curves {
        line.points.clear();
        line.baked_ends = Some([[10.0, 0.0], [90.0, 0.0]]);
    }

    let mut region = region_of(AnimationEditorKind::Graph, baked);
    let view = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
    let diagonals = |colour| move |shown: &&DrawItem| matches!(shown, DrawItem::Line(line) if line.colour == colour && line.from.x != line.to.x && line.from.y != line.to.y);
    let items = region.laid_out(&view, &mut atlas).draw.items.clone();

    assert_eq!(items.iter().filter(diagonals(baked_end_colour(true))).count(), 4);
    assert_eq!(items.iter().filter(diagonals(baked_end_colour(false))).count(), 4);

    Ok(())
}
