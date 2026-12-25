use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipCoverage, ClipCoverageBand, ClipDopesheetCanvas, ClipDopesheetChannel, ClipDopesheetDisplayShown,
    ClipDopesheetStrip, ClipEditorView, ClipGraphCanvas, ClipGraphCurve, ClipGraphCurveKind, ClipGraphDisplayShown,
    ClipGraphKnot,
};
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, MediaEditorSnapshot, MediaHeaderShown};
use melyth_interface::media_editors::media_widget_press::MediaWidgetPress;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, point, region_with, target};
use melyth_interface::glyph_atlas::GlyphAtlas;

fn knot(frame: f32, height: f32, selected: bool) -> ClipGraphKnot {
    ClipGraphKnot { frame, value: height, selected }
}

fn graph_canvas() -> ClipGraphCanvas {
    ClipGraphCanvas {
        curves: vec![
            ClipGraphCurve {
                track_name: "Track".to_owned(),
                kind: ClipGraphCurveKind::SpeedX,
                active: true,
                knots: vec![knot(1.0, 0.0, false), knot(2.0, 4.0, true), knot(3.0, -2.0, false)],
            },
            ClipGraphCurve {
                track_name: String::new(),
                kind: ClipGraphCurveKind::FrameError,
                active: false,
                knots: vec![knot(1.0, 0.3, false), knot(2.0, 0.7, false)],
            },
        ],
        frame_range: [1.0, 3.0],
        value_range: [-4.0, 4.0],
        shows_knots: true,
    }
}

fn dopesheet_canvas() -> ClipDopesheetCanvas {
    ClipDopesheetCanvas {
        channels: vec![
            ClipDopesheetChannel {
                name: "Alpha".to_owned(),
                average_error: 0.4,
                selected: true,
                locked: false,
                custom_colour: None,
                strips: vec![ClipDopesheetStrip { start_frame: 1, end_frame: 8 }],
                keyframe_frames: vec![1, 8],
            },
            ClipDopesheetChannel {
                name: "Beta".to_owned(),
                average_error: 1.2,
                selected: false,
                locked: true,
                custom_colour: Some([0.2, 0.4, 0.6]),
                strips: vec![ClipDopesheetStrip { start_frame: 3, end_frame: 3 }],
                keyframe_frames: Vec::new(),
            },
        ],
        coverage_bands: vec![ClipCoverageBand { coverage: ClipCoverage::Bad, start_frame: 1, end_frame: 4 }],
        frame_range: [1.0, 10.0],
        display: ClipDopesheetDisplayShown {
            sort_method: "AVERAGE_ERROR",
            use_invert_sort: true,
            show_only_selected: false,
            show_hidden: false,
        },
    }
}

fn clip_in(view: ClipEditorView) -> ClipCanvas {
    ClipCanvas {
        name: "shot".to_owned(),
        width_pixels: 1920,
        height_pixels: 1080,
        view,
        graph: graph_canvas(),
        dopesheet: dopesheet_canvas(),
        graph_display: ClipGraphDisplayShown {
            show_tracks_motion: true,
            show_tracks_error: false,
            show_frames: true,
            show_only_selected: false,
            show_hidden: false,
        },
        solve_error_pixels: Some(0.42),
        ..ClipCanvas::default()
    }
}

fn snapshot_in(view: ClipEditorView) -> MediaEditorSnapshot {
    MediaEditorSnapshot {
        editor_icon: "TRACKER".to_owned(),
        header: MediaHeaderShown { arrives: "#159".to_owned(), clip_view: view, ..MediaHeaderShown::default() },
        content: MediaContent::Clip { clip: Some(clip_in(view)) },
        ..MediaEditorSnapshot::default()
    }
}

fn lines_in(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas) -> usize {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::Line(_))).count()
}

fn boxes_over(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas) -> Vec<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::RoundBox(shape) => Some(shape.rect),
            _ => None,
        })
        .collect()
}

#[test]
fn the_graph_view_draws_a_polyline_for_every_curve_and_a_ring_for_every_knot_of_the_active_track() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::Graph), &mut atlas);

    let drawn_lines = lines_in(&mut region, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let rings = laid.hits.targets.iter().filter(|found| found.control_id.starts_with("clip.graph_knot.")).count();

    assert_eq!(rings, 3, "every knot of the active speed curve can be clicked");
    assert!(
        drawn_lines >= 2 + 1 + 3 * 8,
        "clip_graph_draw.cc:179-199 strokes every curve, and :137-150 draws an eight-segment ring per knot: {drawn_lines} lines"
    );
    assert!(region.clip_picture_rect().is_none(), "the Graph view draws no clip picture");

    Ok(())
}

#[test]
fn a_knot_names_its_own_frame_and_value_so_the_click_selects_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::Graph), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let wanted = MediaWidgetPress::GraphKnot { frame: 2.0, height: 4.0 }.control_id();
    let found = target(&laid.hits.targets, &wanted).ok_or("the selected knot has no hit target")?;

    assert!(
        matches!(&found.action, HitAction::RunOperator { operation } if operation.control_id() == *wanted),
        "a knot runs its own selection: {:?}",
        found.action
    );
    assert!(found.tooltip.as_ref().is_some_and(|text| text.contains("Track")), "the knot names its track");

    Ok(())
}

#[test]
fn the_dope_sheet_draws_a_row_a_strip_and_a_coverage_band_for_every_channel() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::DopeSheet), &mut atlas);

    let rects = boxes_over(&mut region, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let channels = laid.hits.targets.iter().filter(|found| found.control_id.starts_with("clip.channel.")).count();
    let tall_bands = rects.iter().filter(|rect| rect.height > 100.0).count();

    assert_eq!(channels, 2, "every channel row can be clicked");
    assert!(tall_bands >= 1, "clip_dopesheet_draw.cc:88-95 fills a bad-coverage band over the whole view");
    assert!(rects.len() > 8, "the rows, their strips and their keyframe shapes are all drawn: {}", rects.len());
    assert!(region.clip_picture_rect().is_none(), "the Dope Sheet view draws no clip picture");

    Ok(())
}

#[test]
fn clicking_a_channel_runs_its_own_selection() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::DopeSheet), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let wanted = MediaWidgetPress::ClipChannel { index: 1 }.control_id();
    let found = target(&laid.hits.targets, &wanted).ok_or("the second channel has no hit target")?;
    let at = point(found.rect.x + 0.5 * found.rect.width, found.rect.y + 0.5 * found.rect.height);

    let reply = region.respond(&RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert!(
        reply.commands.iter().any(
            |command| matches!(command, RegionCommand::RunOperator { operation } if operation.control_id() == *wanted)
        ),
        "the press runs the channel's operator: {:?}",
        reply.commands
    );

    Ok(())
}

fn header_choices(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas, menu: &str) -> Vec<OperationChoice> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits
        .targets
        .iter()
        .find_map(|found| match &found.action {
            HitAction::RunOperator { operation: PressedOperation::OpenChoices { menu: opened, choices } }
                if opened.id() == menu =>
            {
                Some(choices.clone())
            }
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn the_header_offers_the_recorded_view_menu_with_one_operation_per_view() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::Graph), &mut atlas);
    let views: Vec<String> = header_choices(&mut region, &mut atlas, "media.header_choices.clip_view")
        .iter()
        .map(|choice| choice.operation.control_id())
        .collect();
    let wanted: Vec<String> =
        ClipEditorView::EVERY.iter().map(|view| format!("clip.view_set:{}", view.identifier())).collect();

    assert_eq!(views, wanted, "space_clip.py:79 draws the view as one menu, layout.prop(sc, \"view\")");

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let graph_toggles =
        laid.hits.targets.iter().filter(|found| found.control_id.starts_with("clip.graph_display_set:")).count();

    assert_eq!(graph_toggles, 5, "space_clip.py:148-160 draws five graph display toggles");

    Ok(())
}

#[test]
fn pressing_the_view_menu_opens_its_operations_and_a_choice_runs_one() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::Clip), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let opener = target(&laid.hits.targets, "media.header_choices.clip_view").ok_or("no view menu")?;
    let at = point(opener.rect.x + 0.5 * opener.rect.width, opener.rect.y + 0.5 * opener.rect.height);
    let pressed = region.respond(&RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    assert!(
        pressed
            .commands
            .iter()
            .any(|command| matches!(command, RegionCommand::OpenOperationMenu { control_id, choices, .. }
            if control_id == "media.header_choices.clip_view" && choices.len() == 3)),
        "{:?}",
        pressed.commands
    );

    let views = header_choices(&mut region, &mut atlas, "media.header_choices.clip_view");
    let chosen = views.get(1).map(|choice| choice.operation.clone()).ok_or("the view menu offers the graph")?;
    let reply = region.respond(&RegionEvent::MenuChosen {
        control_id: "media.header_choices.clip_view".to_owned(),
        choice: MenuChoice::Region(chosen.clone()),
    });

    assert_eq!(reply.commands, vec![RegionCommand::RunOperator { operation: chosen }]);

    Ok(())
}

#[test]
fn every_header_choice_runs_the_operation_it_carries_whatever_menu_names_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::DopeSheet), &mut atlas);
    let views = header_choices(&mut region, &mut atlas, "media.header_choices.clip_view");
    let sort_methods = header_choices(&mut region, &mut atlas, "media.header_choices.sort_method");

    assert_eq!((views.len(), sort_methods.len()), (3, 6));

    for choice in views.into_iter().chain(sort_methods) {
        let reply = region.respond(&RegionEvent::MenuChosen {
            control_id: "another.menu".to_owned(),
            choice: MenuChoice::Region(choice.operation.clone()),
        });

        assert!(reply.redraw);
        assert_eq!(reply.commands, vec![RegionCommand::RunOperator { operation: choice.operation }]);
    }

    Ok(())
}

#[test]
fn a_plain_value_named_after_a_header_menu_runs_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::Clip), &mut atlas);
    let reply = region.respond(&RegionEvent::MenuChosen {
        control_id: "media.header_choices.clip_view".to_owned(),
        choice: MenuChoice::Value("GRAPH".to_owned()),
    });

    assert!(reply.commands.is_empty(), "{:?}", reply.commands);

    Ok(())
}

#[test]
fn the_dope_sheet_header_offers_its_filters_its_sort_menu_and_the_invert_toggle() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::DopeSheet), &mut atlas);
    let sort_methods: Vec<String> = header_choices(&mut region, &mut atlas, "media.header_choices.sort_method")
        .iter()
        .map(|choice| choice.operation.control_id())
        .collect();
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let controls: Vec<&str> = laid
        .hits
        .targets
        .iter()
        .filter(|found| found.control_id.starts_with("clip.dopesheet_display_set:"))
        .map(|found| found.control_id.as_str())
        .collect();

    assert!(sort_methods.iter().any(|id| id.contains("sort_method:AVERAGE_ERROR")), "{sort_methods:?}");
    assert_eq!(sort_methods.len(), 6, "space_clip.py:172 draws sort_method as one menu of six methods");
    assert!(controls.iter().any(|id| id.contains("show_only_selected:true")), "{controls:?}");
    assert!(controls.iter().any(|id| id.contains("use_invert_sort:false")), "inverted sort offers to un-invert");
    assert_eq!(controls.len(), 3, "space_clip.py:163-175 draws two filters and the invert toggle beside the menu");

    Ok(())
}

#[test]
fn the_clip_view_keeps_its_picture_and_shows_the_solve_error() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot_in(ClipEditorView::Clip), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let texts: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();

    assert!(region.clip_picture_rect().is_some(), "the Clip view still sizes its frame");
    assert!(
        texts.iter().any(|text| text.contains("Solve error") && text.contains("0.42")),
        "space_clip.py:141-142 shows the solve error in the Clip view: {texts:?}"
    );

    Ok(())
}
