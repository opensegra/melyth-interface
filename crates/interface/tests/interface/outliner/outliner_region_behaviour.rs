use std::time::Instant;

use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::outliner::outliner_operator::{
    ActivateFlags, BoxSelectMode, DropFlags, OutlinerColumn, OutlinerOperator, RestrictionSpread,
};
use melyth_interface::outliner::outliner_region::OutlinerRegion;
use melyth_interface::outliner::outliner_snapshot::{
    CollapsedIcon, OutlinerRowKind, OutlinerSnapshot, ShownOutlinerRow,
};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_WIDTH_POINTS: f32 = 300.0;
const REGION_HEIGHT_POINTS: f32 = 400.0;
const LAYOUT_BUDGET_MILLISECONDS: f64 = 0.2;
const HEADER_POINTS: f32 = 26.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

trait RestrictedRow {
    fn with_restrictions(self, columns: &[OutlinerColumn]) -> Self;
}

impl RestrictedRow for ShownOutlinerRow {
    fn with_restrictions(mut self, columns: &[OutlinerColumn]) -> Self {
        for column in columns {
            self.set_restriction(*column, Some(false));
        }

        self
    }
}

fn region_view() -> RegionView {
    RegionView { width_points: REGION_WIDTH_POINTS, height_points: REGION_HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn scene_collection_row() -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: "scene".to_owned(),
        name: "Scene Collection".to_owned(),
        icon: "OUTLINER_COLLECTION".to_owned(),
        depth: 0,
        has_children: true,
        expanded: true,
        kind: OutlinerRowKind::SceneCollection,
        ..Default::default()
    }
}

fn collection_row(id: u64) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: format!("scene/collection.{id}"),
        name: format!("Collection {id}"),
        icon: "OUTLINER_COLLECTION".to_owned(),
        depth: 1,
        has_children: true,
        expanded: true,
        kind: OutlinerRowKind::Collection,
        ..Default::default()
    }
    .with_restrictions(&[OutlinerColumn::Exclude, OutlinerColumn::Hide, OutlinerColumn::DisableInRenders])
}

fn object_row(collection: u64, id: u64) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: format!("scene/collection.{collection}/object.{id}"),
        name: format!("Cube.{id:03}"),
        icon: "OUTLINER_OB_MESH".to_owned(),
        depth: 2,
        has_children: true,
        expanded: false,
        kind: OutlinerRowKind::Object,
        ..Default::default()
    }
    .with_restrictions(&[OutlinerColumn::Hide, OutlinerColumn::DisableInRenders])
}

fn small_snapshot() -> OutlinerSnapshot {
    let mut selected_active = object_row(1, 2);

    selected_active.selected = true;
    selected_active.active = true;

    OutlinerSnapshot {
        rows: vec![scene_collection_row(), collection_row(1), object_row(1, 1), selected_active].into(),
        ..OutlinerSnapshot::default()
    }
}

fn large_snapshot(row_count: u64) -> OutlinerSnapshot {
    let mut rows = vec![scene_collection_row()];

    for collection in 0..row_count / 20 {
        rows.push(collection_row(collection));
        rows.extend((0..19).map(|object| object_row(collection, collection * 100 + object)));
    }

    rows.truncate(row_count as usize);

    OutlinerSnapshot { rows: rows.into(), ..OutlinerSnapshot::default() }
}

fn row_centre(index: usize, x: f32) -> RegionPoint {
    RegionPoint { x, y: HEADER_POINTS + 1.0 + 20.0 * index as f32 + 10.0 }
}

fn press(point: RegionPoint, modifiers: KeyModifiers, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks }
}

fn release(point: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers }
}

fn operator_ids(reply: &RegionReply) -> Vec<String> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn click_row(region: &mut OutlinerRegion, point: RegionPoint, modifiers: KeyModifiers) -> Vec<String> {
    let pressed = region.respond(&press(point, modifiers, 1));
    let released = region.respond(&release(point, modifiers));

    [operator_ids(&pressed), operator_ids(&released)].concat()
}

fn laid_out_region(snapshot: OutlinerSnapshot) -> Result<(OutlinerRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot);
    region.laid_out(&region_view(), &mut atlas);

    Ok((region, atlas))
}

#[test]
fn rows_are_laid_out_like_the_reference() -> TestOutcome {
    let (mut region, mut atlas) = laid_out_region(small_snapshot())?;
    let laid = region.laid_out(&region_view(), &mut atlas);

    let texts: Vec<(&str, f32, f32)> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some((run.text.as_str(), run.baseline_origin.x, run.baseline_origin.y)),
            _ => None,
        })
        .collect();
    let icons: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();

    assert_eq!(texts.len(), 4);
    assert_eq!(texts[0], ("Scene Collection", 24.0, HEADER_POINTS + 16.0));
    assert_eq!(texts[1], ("Collection 1", 44.0, HEADER_POINTS + 36.0));
    assert_eq!(texts[2].1, 64.0);
    assert!(icons.contains(&"DOWNARROW_HLT"));
    assert!(icons.contains(&"RIGHTARROW"));
    assert!(icons.contains(&"OUTLINER_OB_MESH"));
    assert!(icons.contains(&"HIDE_OFF"));
    assert!(icons.contains(&"RESTRICT_RENDER_OFF"));
    assert!(icons.contains(&"CHECKBOX_HLT"));
    assert_eq!(laid.content_height_points, 2.0 + 4.0 * 20.0);

    let hide_id = OutlinerOperator::Restrict {
        row: "scene/collection.1".to_owned(),
        column: OutlinerColumn::Hide,
        spread: RestrictionSpread::Row,
    }
    .operator_id();
    let hide_target = laid.hits.targets.iter().find(|target| target.control_id == hide_id);

    assert_eq!(hide_target.map(|target| target.rect.x), Some(REGION_WIDTH_POINTS - (2.0 * 20.0 + 11.0)));
    assert_eq!(hide_target.map(|target| target.rect.y), Some(HEADER_POINTS + 21.0));

    let activate = OutlinerOperator::parse("outliner.item_activate:scene").ok_or("no scene activation")?;

    assert!(
        laid.hits.targets.iter().any(|target| target.action
            == HitAction::RunOperator { operation: PressedOperation::Outliner(activate.clone()) })
    );

    Ok(())
}

#[test]
fn clicks_select_extend_and_range_like_the_reference() -> TestOutcome {
    let (mut region, _atlas) = laid_out_region(small_snapshot())?;
    let point = row_centre(2, 120.0);
    let row = "scene/collection.1/object.1".to_owned();

    let plain = click_row(&mut region, point, KeyModifiers::default());
    let extend = click_row(&mut region, point, KeyModifiers { command: true, ..KeyModifiers::default() });
    let range = click_row(&mut region, point, KeyModifiers { shift: true, ..KeyModifiers::default() });
    let both = click_row(&mut region, point, KeyModifiers { shift: true, control: true, ..KeyModifiers::default() });
    let double = region.respond(&press(point, KeyModifiers::default(), 2));
    let empty = click_row(&mut region, row_centre(10, 120.0), KeyModifiers::default());

    assert_eq!(plain, vec![format!("outliner.item_activate:{row}")]);
    assert_eq!(extend, vec![format!("outliner.item_activate_extend:{row}")]);
    assert_eq!(range, vec![format!("outliner.item_activate_range:{row}")]);
    assert_eq!(both, vec![format!("outliner.item_activate_extend_range:{row}")]);
    assert_eq!(operator_ids(&double), vec![format!("outliner.item_activate_recursive:{row}")]);
    assert_eq!(empty, vec!["outliner.select_none".to_owned()]);

    Ok(())
}

#[test]
fn a_press_released_on_another_row_selects_nothing() -> TestOutcome {
    let (mut region, _atlas) = laid_out_region(small_snapshot())?;

    region.respond(&press(row_centre(2, 120.0), KeyModifiers::default(), 1));

    let released = region.respond(&release(row_centre(3, 120.0), KeyModifiers::default()));

    assert!(released.commands.is_empty());

    Ok(())
}

#[test]
fn the_disclosure_triangle_opens_and_closes_rows() -> TestOutcome {
    let (mut region, _atlas) = laid_out_region(small_snapshot())?;
    let collection_triangle = row_centre(1, 10.0);
    let object_triangle = row_centre(2, 30.0);
    let scene_collection_left = row_centre(0, 5.0);

    let closing = region.respond(&press(collection_triangle, KeyModifiers::default(), 1));
    let opening = region.respond(&press(object_triangle, KeyModifiers::default(), 1));

    region.respond(&release(object_triangle, KeyModifiers::default()));

    let scene_collection = click_row(&mut region, scene_collection_left, KeyModifiers::default());

    assert_eq!(operator_ids(&closing), vec!["outliner.item_openclose:scene/collection.1".to_owned()]);
    assert_eq!(operator_ids(&opening), vec!["outliner.item_openclose:scene/collection.1/object.1".to_owned()]);
    assert_eq!(region.opened_rows().get("scene/collection.1"), Some(&false));
    assert_eq!(region.opened_rows().get("scene/collection.1/object.1"), Some(&true));
    assert_eq!(scene_collection, vec!["outliner.item_activate:scene".to_owned()]);

    Ok(())
}

#[test]
fn restriction_toggles_follow_the_modifiers() -> TestOutcome {
    let (mut region, _atlas) = laid_out_region(small_snapshot())?;
    let hide_x = REGION_WIDTH_POINTS - (2.0 * 20.0 + 11.0) + 10.0;
    let render_x = REGION_WIDTH_POINTS - (20.0 + 11.0) + 10.0;
    let exclude_x = REGION_WIDTH_POINTS - (3.0 * 20.0 + 11.0) + 10.0;

    let object_hide = region.respond(&press(row_centre(2, hide_x), KeyModifiers::default(), 1));
    let object_render_children =
        region.respond(&press(row_centre(2, render_x), KeyModifiers { shift: true, ..KeyModifiers::default() }, 1));
    let collection_isolate =
        region.respond(&press(row_centre(1, hide_x), KeyModifiers { command: true, ..KeyModifiers::default() }, 1));
    let collection_exclude = region.respond(&press(row_centre(1, exclude_x), KeyModifiers::default(), 1));
    let object_without_exclude = click_row(&mut region, row_centre(2, exclude_x), KeyModifiers::default());

    assert_eq!(operator_ids(&object_hide), vec!["outliner.hide_toggle:scene/collection.1/object.1".to_owned()]);
    assert_eq!(
        operator_ids(&object_render_children),
        vec!["outliner.render_toggle_children:scene/collection.1/object.1".to_owned()]
    );
    assert_eq!(operator_ids(&collection_isolate), vec!["outliner.hide_isolate:scene/collection.1".to_owned()]);
    assert_eq!(operator_ids(&collection_exclude), vec!["outliner.exclude_toggle:scene/collection.1".to_owned()]);
    assert_eq!(object_without_exclude, vec!["outliner.item_activate:scene/collection.1/object.1".to_owned()]);

    Ok(())
}

#[test]
fn operator_ids_round_trip() {
    let operators = [
        OutlinerOperator::Activate {
            row: "scene/collection.4/object.9".to_owned(),
            flags: ActivateFlags { recursive: true, extend: true, range: true },
        },
        OutlinerOperator::Activate { row: "scene".to_owned(), flags: ActivateFlags::default() },
        OutlinerOperator::DeselectAll,
        OutlinerOperator::OpenClose { row: "scene/collection.4".to_owned() },
        OutlinerOperator::Restrict {
            row: "scene/collection.4".to_owned(),
            column: OutlinerColumn::Exclude,
            spread: RestrictionSpread::Isolate,
        },
        OutlinerOperator::Restrict {
            row: "scene/collection.4".to_owned(),
            column: OutlinerColumn::IndirectOnly,
            spread: RestrictionSpread::Children,
        },
        OutlinerOperator::SelectAll { inverts: true },
        OutlinerOperator::RefreshView,
        OutlinerOperator::Rename { row: "scene/collection.4".to_owned(), name: "A = B: c".to_owned() },
        OutlinerOperator::ToggleFakeUser { row: "file/group.meshes/block.meshes.3".to_owned() },
        OutlinerOperator::ToggleLock { row: "scene/object.2".to_owned() },
        OutlinerOperator::ToggleEditMode { row: "scene/object.2".to_owned(), extend: true },
        OutlinerOperator::ActivateIconMember { member: "object.7".to_owned(), extend: false },
        OutlinerOperator::RightClick { row: "scene/object.2".to_owned() },
        OutlinerOperator::SelectBox {
            mode: BoxSelectMode::Subtract,
            rows: vec!["scene/object.2".to_owned(), "scene/collection.4".to_owned()],
        },
        OutlinerOperator::Drop {
            dragged: "scene/object.2".to_owned(),
            over: Some("scene/collection.4".to_owned()),
            fraction_permille: 250,
            flags: DropFlags { parents: true, links: false, drops_transform: true },
        },
        OutlinerOperator::Drop {
            dragged: "scene/collection.4".to_owned(),
            over: None,
            fraction_permille: 500,
            flags: DropFlags::default(),
        },
        OutlinerOperator::NewCollection,
        OutlinerOperator::PurgeUnused,
    ];

    for operator in operators {
        assert_eq!(OutlinerOperator::parse(&operator.operator_id()), Some(operator));
    }

    assert_eq!(OutlinerOperator::parse("outliner.item_activate_sideways:scene"), None);
    assert_eq!(OutlinerOperator::parse("outliner.hide_toggle:"), None);
}

#[test]
fn hover_redraws_only_when_the_row_changes() -> TestOutcome {
    let (mut region, mut atlas) = laid_out_region(small_snapshot())?;
    let first_move = RegionEvent::PointerMoved { point: row_centre(1, 120.0), modifiers: KeyModifiers::default() };
    let same_row_move = RegionEvent::PointerMoved { point: row_centre(1, 150.0), modifiers: KeyModifiers::default() };

    let entered = region.respond(&first_move);

    region.laid_out(&region_view(), &mut atlas);
    region.note_painted();

    let kept = region.respond(&same_row_move);
    let unchanged_snapshot = region.snapshot().clone();

    region.adopt(unchanged_snapshot);

    assert!(entered.redraw);
    assert!(!kept.redraw);
    assert!(kept.commands.is_empty() && kept.commands.capacity() == 0);
    assert!(!region.needs_paint());

    let mut changed = small_snapshot();

    changed.rows[2].selected = true;
    region.adopt(changed);

    assert!(region.needs_paint());

    Ok(())
}

#[test]
fn scrolling_is_clamped_to_the_rows() -> TestOutcome {
    let (mut region, _atlas) = laid_out_region(large_snapshot(200))?;

    let scrolled_up =
        region.respond(&RegionEvent::Scrolled { point: row_centre(0, 0.0), delta_x_points: 0.0, delta_y_points: 30.0 });

    region.respond(&RegionEvent::Scrolled {
        point: row_centre(0, 0.0),
        delta_x_points: 0.0,
        delta_y_points: -100_000.0,
    });

    assert!(!scrolled_up.redraw);
    assert_eq!(region.scroll_y_points(), 2.0 + 200.0 * 20.0 - (REGION_HEIGHT_POINTS - HEADER_POINTS));

    Ok(())
}

#[test]
fn two_hundred_rows_lay_out_within_budget() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = large_snapshot(200);
    let tall_view = RegionView { width_points: REGION_WIDTH_POINTS, height_points: 4100.0, scroll_y_points: 0.0 };
    let mut region = OutlinerRegion::new();

    region.adopt(snapshot.clone());
    region.laid_out(&tall_view, &mut atlas);

    let mut timings_milliseconds: Vec<f64> = (0..15)
        .map(|attempt| {
            let mut changed = snapshot.clone();

            changed.rows[1].selected = attempt % 2 == 0;
            region.adopt(changed);

            let started = Instant::now();
            let text_runs = region
                .laid_out(&tall_view, &mut atlas)
                .draw
                .items
                .iter()
                .filter(|drawn| matches!(drawn, DrawItem::Text(_)))
                .count();
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;

            assert_eq!(text_runs, 200);

            elapsed
        })
        .collect();

    timings_milliseconds.sort_by(f64::total_cmp);

    let quickest_milliseconds = timings_milliseconds[0];

    assert!(
        quickest_milliseconds < LAYOUT_BUDGET_MILLISECONDS,
        "200 rows took {quickest_milliseconds:.3} ms at best, budget {LAYOUT_BUDGET_MILLISECONDS} ms, every attempt {timings_milliseconds:?}"
    );

    Ok(())
}

#[test]
fn row_hits_follow_the_scroll() -> TestOutcome {
    let (mut region, mut atlas) = laid_out_region(large_snapshot(200))?;
    let first_hits = region.laid_out(&region_view(), &mut atlas).hits.clone();

    region.respond(&RegionEvent::Scrolled { point: row_centre(0, 0.0), delta_x_points: 0.0, delta_y_points: -40.0 });

    let scrolled_hits = region.laid_out(&region_view(), &mut atlas).hits.clone();
    let mut collapsed = large_snapshot(200);

    collapsed.rows.truncate(1);
    region.adopt(collapsed);

    let collapsed_hits = region.laid_out(&region_view(), &mut atlas).hits.clone();

    assert_ne!(first_hits, scrolled_hits);
    assert_eq!(scrolled_hits.targets.first().map(|target| target.rect.y), Some(row_top_after_scroll(1, 40.0)));
    assert!(collapsed_hits.targets.iter().filter(|target| target.rect.y >= row_top_after_scroll(0, 0.0)).count() < 3);

    Ok(())
}

fn row_top_after_scroll(index: usize, scroll_points: f32) -> f32 {
    HEADER_POINTS + 1.0 + 20.0 * index as f32 - scroll_points
}

#[test]
fn an_open_collection_draws_its_hierarchy_line_under_its_chevron() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = OutlinerRegion::new();

    region.adopt(small_snapshot());

    let lines: Vec<_> = region
        .laid_out(&region_view(), &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Line(line) => Some(line.clone()),
            _ => None,
        })
        .collect();
    let vertical: Vec<_> = lines.iter().filter(|line| line.from.x == line.to.x && line.to.y > line.from.y).collect();

    assert_eq!(vertical.len(), 1, "lines {lines:?}");

    Ok(())
}

fn flat_row(id: &str, icon: &str, kind: OutlinerRowKind) -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: id.to_owned(),
        name: id.to_owned(),
        icon: icon.to_owned(),
        depth: 0,
        kind,
        ..Default::default()
    }
}

fn drawn_names(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas) -> Vec<(String, Rgba)> {
    region
        .laid_out(&region_view(), atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some((run.text.clone(), run.colour)),
            _ => None,
        })
        .collect()
}

fn drawn_icons(region: &mut OutlinerRegion, atlas: &mut GlyphAtlas) -> Vec<(String, Rgba)> {
    region
        .laid_out(&region_view(), atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some((mark.icon.clone(), mark.tint)),
            _ => None,
        })
        .collect()
}

fn colour_of(drawn: &[(String, Rgba)], name: &str) -> Option<Rgba> {
    drawn.iter().find(|(text, _)| text == name).map(|(_, colour)| *colour)
}

#[test]
fn an_active_object_name_is_coloured_only_while_it_is_selected() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut active_only = flat_row("active", "OUTLINER_OB_MESH", OutlinerRowKind::Object);
    let mut active_selected = flat_row("both", "OUTLINER_OB_MESH", OutlinerRowKind::Object);

    active_only.active = true;
    active_selected.active = true;
    active_selected.selected = true;

    let rows = vec![flat_row("plain", "OUTLINER_OB_MESH", OutlinerRowKind::Object), active_only, active_selected];
    let mut region = OutlinerRegion::new();

    region.adopt(OutlinerSnapshot { rows: rows.into(), ..OutlinerSnapshot::default() });

    let names = drawn_names(&mut region, &mut atlas);
    let plain = colour_of(&names, "plain").ok_or("plain row not drawn")?;
    let active = colour_of(&names, "active").ok_or("active row not drawn")?;
    let selected_active = colour_of(&names, "both").ok_or("active selected row not drawn")?;

    assert_eq!(active, plain, "an active, unselected object keeps the plain name colour");
    assert_ne!(selected_active, plain, "an active, selected object is coloured");

    Ok(())
}

#[test]
fn every_active_row_draws_the_indicator_behind_its_type_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let icon_box_at = |region: &mut OutlinerRegion, atlas: &mut GlyphAtlas| {
        region
            .laid_out(&region_view(), atlas)
            .draw
            .items
            .iter()
            .filter(|drawn| match drawn {
                DrawItem::RoundBox(round) => {
                    round.radius_points == 5.0 && round.rect.x == 20.0 && round.rect.width == 20.0
                }
                _ => false,
            })
            .count()
    };
    let mut data_row = flat_row("mesh", "OUTLINER_DATA_MESH", OutlinerRowKind::ObjectData);
    let mut quiet = OutlinerRegion::new();

    quiet.adopt(OutlinerSnapshot { rows: vec![data_row.clone()].into(), ..OutlinerSnapshot::default() });
    assert_eq!(icon_box_at(&mut quiet, &mut atlas), 0);

    data_row.active = true;

    let mut region = OutlinerRegion::new();

    region.adopt(OutlinerSnapshot { rows: vec![data_row].into(), ..OutlinerSnapshot::default() });
    assert!(icon_box_at(&mut region, &mut atlas) > 0, "the active object data row shows no active indicator");

    Ok(())
}

#[test]
fn type_icons_are_tinted_by_the_icon_and_not_by_the_row_kind() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let rows = vec![
        flat_row("object", "OUTLINER_OB_MESH", OutlinerRowKind::Object),
        flat_row("stored", "OUTLINER_OB_MESH", OutlinerRowKind::StoredRow),
        flat_row("mesh", "OUTLINER_DATA_MESH", OutlinerRowKind::Object),
    ];
    let mut region = OutlinerRegion::new();

    region.adopt(OutlinerSnapshot { rows: rows.into(), ..OutlinerSnapshot::default() });

    let icons = drawn_icons(&mut region, &mut atlas);
    let object_tints: Vec<Rgba> =
        icons.iter().filter(|(icon, _)| icon == "OUTLINER_OB_MESH").map(|(_, tint)| *tint).collect();
    let data_tint = colour_of(&icons, "OUTLINER_DATA_MESH").ok_or("object data icon not drawn")?;

    assert_eq!(object_tints.len(), 2, "icons {icons:?}");
    assert_eq!(object_tints[0], object_tints[1], "one icon drawn in two colours by row kind");
    assert_ne!(object_tints[0], data_tint, "object and object data icons share one colour");

    Ok(())
}

fn merged_icon_row() -> ShownOutlinerRow {
    ShownOutlinerRow {
        id: "scene/collection.1/Cube".to_owned(),
        name: "Cube".to_owned(),
        icon: "OBJECT_DATA".to_owned(),
        depth: 1,
        has_children: true,
        expanded: false,
        kind: OutlinerRowKind::Object,
        collapsed_icons: vec![
            CollapsedIcon {
                icon: "OUTLINER_DATA_MESH".to_owned(),
                count: 3,
                holds_active: true,
                is_data: true,
                member: "mesh".to_owned(),
                tooltip: "Mesh".to_owned(),
                members: Vec::new(),
            },
            CollapsedIcon {
                icon: "MODIFIER".to_owned(),
                count: 1,
                member: "modifier".to_owned(),
                tooltip: "Modifier".to_owned(),
                ..CollapsedIcon::default()
            },
        ],
        ..Default::default()
    }
}

#[test]
fn merged_icons_start_one_unit_after_the_name_and_advance_one_unit_each() -> TestOutcome {
    let snapshot = OutlinerSnapshot {
        rows: vec![scene_collection_row(), merged_icon_row()].into(),
        ..OutlinerSnapshot::default()
    };
    let (mut region, mut atlas) = laid_out_region(snapshot)?;
    let name_width = atlas.measure_width_points("Cube", 11.0);
    let laid = region.laid_out(&region_view(), &mut atlas);
    let first_icon_x = 44.0 + name_width + 20.0;
    let icon_positions: Vec<(String, f32)> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some((mark.icon.clone(), mark.rect.x)),
            _ => None,
        })
        .collect();
    let counts: Vec<(String, f32, f32)> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) if run.size_points < 11.0 => {
                Some((run.text.clone(), run.size_points, run.baseline_origin.x))
            }
            _ => None,
        })
        .collect();
    let marks: Vec<(f32, f32, f32)> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(round) if round.rect.width == 20.0 && round.radius_points == 5.0 => {
                Some((round.rect.x, round.rect.y, round.rect.height))
            }
            _ => None,
        })
        .collect();

    assert!(
        icon_positions.iter().any(|(icon, x)| icon == "OUTLINER_DATA_MESH" && *x == first_icon_x),
        "the merged icon row starts one unit after the name, at {first_icon_x}: {icon_positions:?}"
    );
    assert!(
        icon_positions.iter().any(|(icon, x)| icon == "MODIFIER" && *x == first_icon_x + 20.0),
        "each merged icon advances one unit: {icon_positions:?}"
    );
    assert_eq!(counts.len(), 1, "only a count above one is drawn: {counts:?}");
    assert_eq!(counts[0].0, "3");
    assert_eq!(counts[0].1, 8.8, "the count is drawn at 0.8 of the widget font");
    assert_eq!(
        counts[0].2,
        first_icon_x + 20.0 - atlas.measure_width_points("3", 8.8),
        "the count is right-aligned in the icon's unit"
    );
    assert!(
        marks.iter().any(|(x, _, height)| *x == first_icon_x && *height == 18.0),
        "the active merged icon is marked by a one-unit box inset a point: {marks:?}"
    );

    Ok(())
}

#[test]
fn a_search_match_draws_the_selection_band_over_the_row() -> TestOutcome {
    let mut matched = merged_icon_row();

    matched.highlighted = true;

    let snapshot =
        OutlinerSnapshot { rows: vec![scene_collection_row(), matched].into(), ..OutlinerSnapshot::default() };
    let (mut region, mut atlas) = laid_out_region(snapshot)?;
    let laid = region.laid_out(&region_view(), &mut atlas);
    let bands: Vec<(f32, f32, f32, Rgba)> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(round) if round.radius_points == 2.5 => {
                Some((round.rect.x, round.rect.width, round.rect.height, round.fill_top))
            }
            _ => None,
        })
        .collect();

    assert_eq!(bands.len(), 1, "one band, the search match's: {bands:?}");
    assert_eq!(bands[0].0, 3.0, "the band is inset three points");
    assert_eq!(bands[0].1, REGION_WIDTH_POINTS - 6.0);
    assert_eq!(bands[0].2, 18.0, "the band is inset one point top and bottom");
    assert_eq!(bands[0].3.alpha, 0.5, "the match colour's alpha is forced to a half");

    Ok(())
}

type BoxesAndNames = (usize, Vec<(String, Rgba)>);

#[test]
fn an_unsynced_tree_draws_no_selection_band_but_keeps_the_active_name_colour() -> TestOutcome {
    let boxes_and_names = |snapshot: OutlinerSnapshot| -> Result<BoxesAndNames, Box<dyn std::error::Error>> {
        let (mut region, mut atlas) = laid_out_region(snapshot)?;
        let boxes = region
            .laid_out(&region_view(), &mut atlas)
            .draw
            .items
            .iter()
            .filter(|drawn| matches!(drawn, DrawItem::RoundBox(_)))
            .count();

        Ok((boxes, drawn_names(&mut region, &mut atlas)))
    };
    let (synced_boxes, synced_names) = boxes_and_names(small_snapshot())?;
    let (startup_boxes, startup_names) =
        boxes_and_names(OutlinerSnapshot { tree_selection_unsynced: true, ..small_snapshot() })?;

    assert!(startup_boxes < synced_boxes, "startup drew {startup_boxes} boxes, a synced tree {synced_boxes}");
    assert_eq!(startup_names, synced_names, "names keep the objects' own selection colours");

    Ok(())
}
