use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::document::running_work_ids::JobKind;
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::components::widget_mark::WidgetMark;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, WidgetStates};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::leaf_paint_context::LeafPaintContext;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::screen::part_region::{typed_part, typed_part_mut};
use melyth_interface::screen::part_region_factory::part_region_for;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_interface::tree::read_keys::{HINTS, JOBS, PREFERENCES, SCENE_TIMING};
use melyth_interface::window_bars::status_bar_region::StatusBarRegion;
use melyth_interface::window_bars::status_bar_snapshot::{
    ExtensionsUpdates, RunningJob, StatusBarSnapshot, StatusHint,
};

const FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1000.0, height_points: 22.0, scroll_y_points: 0.0 };

#[test]
fn status_bar_supplies_a_retained_region_and_repaints_only_key_readers() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::StatusBar, &VIEW, 1);
    let status = typed_part_mut::<StatusBarRegion>(part.as_mut()).ok_or("status bar part type missing")?;

    status.adopt(StatusBarSnapshot {
        job: Some(RunningJob {
            id: 1,
            title: "Rendering".to_owned(),
            done: 1,
            total: 10,
            others_running: 0,
            kind: JobKind::Other,
            stopping: false,
            shows_render_view: false,
            started: Instant::now(),
        }),
        extensions_updates: Some(ExtensionsUpdates::Available { count: 2 }),
        ..Default::default()
    });

    let targets = part.append_translated_items(&mut Vec::new(), &VIEW, content, &mut atlas);
    let view = part.part_tree().ok_or("status bar part tree missing")?;
    let status = typed_part::<StatusBarRegion>(part.as_ref()).ok_or("status bar part type missing")?;
    let job_readers = status.part_tree().widgets_reading(FieldKey::whole(JOBS));
    let preference_readers = status.part_tree().widgets_reading(FieldKey::whole(PREFERENCES));

    assert_eq!(view.drawn.iter().map(|section| section.region).collect::<Vec<_>>(), [RegionType::Header]);
    assert_eq!(targets.len(), 2);
    assert!(!job_readers.is_empty());
    assert!(!preference_readers.is_empty());
    assert!(job_readers.iter().all(|node| !preference_readers.contains(node)));
    assert!(job_readers.iter().any(|node| view.tree.instances_of(node.index).iter().any(|mark| {
        matches!(mark, WidgetMark::Hit(target) if matches!(&target.action, HitAction::RunOperator {
            operation: PressedOperation::CancelJob { .. }
        }))
    })));

    let mut tree = (*view.tree).clone();
    let revisions_before: Vec<_> = tree.nodes.iter().map(|node| node.revisions.paint).collect();
    let mut painted_readers = Vec::new();
    let mut context = LeafPaintContext {
        values: &HashMap::new(),
        states: &WidgetStates::default(),
        theme: &default_theme(),
        atlas: &mut atlas,
        property_split: false,
        zoom: 1.0,
    };
    let radius = tree.apply_change_set(&[JOBS], |_, node, _| painted_readers.push(node), &mut context);

    assert_eq!(painted_readers, job_readers);
    assert_eq!(radius.widgets_repainted as usize, job_readers.len());

    for (index, (node, before)) in tree.nodes.iter().zip(revisions_before).enumerate() {
        let is_reader = job_readers.iter().any(|reader| reader.index as usize == index);

        assert_eq!(node.revisions.paint, before + u32::from(is_reader));
    }

    Ok(())
}

#[test]
fn every_status_bar_run_reads_the_keys_of_what_it_shows() -> Result<(), Box<dyn std::error::Error>> {
    let font = std::fs::read(FONT_PATH)?;
    let mut atlas = GlyphAtlas::new(&font, 2.0)?;
    let content = PointRect::new(0.0, 0.0, VIEW.width_points, VIEW.height_points);
    let mut part = part_region_for(&ScreenEditor::StatusBar, &VIEW, 1);
    let status = typed_part_mut::<StatusBarRegion>(part.as_mut()).ok_or("status bar part type missing")?;

    status.adopt(StatusBarSnapshot {
        hints: vec![StatusHint::from_pair("LMB", "Select")],
        job: Some(RunningJob {
            id: 1,
            title: "Rendering".to_owned(),
            done: 1,
            total: 10,
            others_running: 0,
            kind: JobKind::Other,
            stopping: false,
            shows_render_view: false,
            started: Instant::now(),
        }),
        statistics: Some("Objects 1/3".to_owned()),
        version: Some("5.2.2".to_owned()),
        ..Default::default()
    });
    part.append_translated_items(&mut Vec::new(), &VIEW, content, &mut atlas);

    let status = typed_part::<StatusBarRegion>(part.as_ref()).ok_or("status bar part type missing")?;
    let tree = status.part_tree();
    let held: Vec<_> = tree.held_widget_reads().map(|(node, reads)| (node, reads.to_vec())).collect();
    let readers_of =
        |key| -> BTreeSet<u32> { tree.widgets_reading(FieldKey::whole(key)).iter().map(|node| node.index).collect() };
    let job_readers = readers_of(JOBS);
    let hint_readers = readers_of(HINTS);
    let timing_readers = readers_of(SCENE_TIMING);

    assert!(held.iter().all(|(_, reads)| !reads.is_empty()), "a passive run reads no key: {held:?}");
    assert!(job_readers.len() >= 2, "the job's title and progress read the jobs, not only Cancel");
    assert!(!hint_readers.is_empty() && !timing_readers.is_empty());
    assert!(job_readers.is_disjoint(&hint_readers) && job_readers.is_disjoint(&timing_readers));
    assert!(hint_readers.is_disjoint(&timing_readers));

    Ok(())
}
