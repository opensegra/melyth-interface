use melyth_action_values::grease_pencil::annotation::{AnnotationOwnerKind, AnnotationSpace};
use melyth_actions::annotation_action::{AnnotateMode, AnnotationAction};
use melyth_actions::operator_ids::Action;
use melyth_actions::workflow::WorkflowAction;
use melyth_actions_core::uv::uv_action::{UvAction, UvSculptTool, UvSelectOperation};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::image_editor::canvas_gestures::CanvasGesture;
use melyth_interface::image_editor::image_editor_controls::TOOL_GROUP_PREFIX;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_snapshot::{ImageEditorSnapshot, ImageEntry};
use melyth_interface::image_editor::uv_editor_tools::UvEditorTool;
use melyth_interface::region::annotation_rows::AnnotationSubject;
use melyth_interface_draw::point_rect::RegionPoint;

use super::image_editor_tools_behaviour::{
    REGION_VIEW, TestOutcome, action_names, chosen, click, drag, drag_with, load_system_atlas, moved, moved_with,
    pick_tool, picture_snapshot, plain, press, press_with, region_with, release, release_with, requests, target_rect,
    uv_snapshot,
};

#[test]
fn sample_tool_drag_updates_pixel_and_cancel_clears_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, picture_snapshot(), &mut atlas);
    let view = region.view_transform();
    let start = view.point_of_uv([0.25, 0.5]);
    let next = view.point_of_uv([0.5, 0.25]);

    assert_eq!(region.active_tool().as_deref(), Some("Sample"));

    region.respond(&press(start));
    assert_eq!(region.settings().sample_pixel, Some([128, 128]));

    region.respond(&moved(next));
    assert_eq!(region.settings().sample_pixel, Some([256, 64]));

    region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: plain() });
    assert_eq!(region.settings().sample_pixel, None);
    assert!(region.gesture().is_none());

    Ok(())
}

#[test]
fn releasing_the_sample_over_the_render_result_inspects_that_camera_pixel_and_a_plain_image_asks_nothing() -> TestOutcome
{
    let mut atlas = load_system_atlas()?;
    let mut snapshot = picture_snapshot();

    snapshot.images =
        vec![ImageEntry { id: 7, name: "Render Result".to_owned(), is_render_result: true, ..ImageEntry::default() }]
            .into();

    let mut region = region_with(false, snapshot, &mut atlas);
    let point = region.view_transform().point_of_uv([0.25, 0.5]);

    assert!(requests(&region.respond(&press(point)).commands).is_empty());
    assert_eq!(region.settings().sample_pixel, Some([128, 128]));
    assert_eq!(
        requests(&region.respond(&release(point)).commands),
        vec![Action::Workflow(WorkflowAction::InspectDarkPixel { pixel_xy: [128, 127], part: None })]
    );
    assert_eq!(region.settings().sample_pixel, None);

    let mut plain_region = region_with(false, picture_snapshot(), &mut atlas);

    plain_region.respond(&press(point));
    assert!(requests(&plain_region.respond(&release(point)).commands).is_empty());

    Ok(())
}

fn annotated(mut snapshot: ImageEditorSnapshot) -> ImageEditorSnapshot {
    snapshot.annotation.canvas.subject = Some(AnnotationSubject::Image(7));

    snapshot
}

fn pick_annotate_tool(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, title: &str) -> TestOutcome {
    let flyout = format!("{TOOL_GROUP_PREFIX}Annotate");

    target_rect(region, atlas, &flyout).ok_or(flyout.clone())?;
    region.respond(&chosen(&flyout, title));
    region.laid_out(&REGION_VIEW, atlas);
    assert_eq!(region.active_tool().as_deref(), Some(title));

    Ok(())
}

#[test]
fn uv_cursor_tool_sets_drags_and_cancels_back_to_press_point() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    assert_eq!(UvEditorTool::Cursor.keymap(), "Image Editor Tool: Uv, Cursor");
    pick_tool(&mut region, &mut atlas, UvEditorTool::Cursor)?;

    let view = region.view_transform();
    let start = view.point_of_uv([0.25, 0.5]);
    let dragged = view.point_of_uv([0.75, 0.25]);

    let mut engine_requests = requests(&region.respond(&press(start)).commands);

    assert!((region.settings().uv_cursor[0] - 0.25).abs() < 1e-3);
    assert!((region.settings().uv_cursor[1] - 0.5).abs() < 1e-3);

    engine_requests.extend(requests(&region.respond(&moved(dragged)).commands));
    assert!((region.settings().uv_cursor[0] - 0.75).abs() < 1e-3);
    assert!((region.settings().uv_cursor[1] - 0.25).abs() < 1e-3);

    engine_requests.extend(requests(&region.respond(&release(dragged)).commands));
    assert!((region.settings().uv_cursor[0] - 0.75).abs() < 1e-3);
    assert!((region.settings().uv_cursor[1] - 0.25).abs() < 1e-3);
    assert!(
        engine_requests.is_empty(),
        "the 2D cursor is the area's view state and registers no step: {engine_requests:?}"
    );

    region.respond(&press(start));
    region.respond(&moved(dragged));
    region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: plain() });
    assert!((region.settings().uv_cursor[0] - 0.25).abs() < 1e-3);
    assert!((region.settings().uv_cursor[1] - 0.5).abs() < 1e-3);
    assert!(region.gesture().is_none());

    Ok(())
}

#[test]
fn uv_sculpt_tools_match_plain_ctrl_oskey_and_shift_bindings() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let view = region.view_transform();
    let at = view.point_of_uv([0.4, 0.4]);

    let cases = [
        (UvEditorTool::Grab, "Image Editor Tool: Uv, Grab", UvSculptTool::Grab),
        (UvEditorTool::Pinch, "Image Editor Tool: Uv, Pinch", UvSculptTool::Pinch),
        (UvEditorTool::Relax, "Image Editor Tool: Uv, Relax", UvSculptTool::Relax),
    ];

    for (tool, keymap, base_brush) in cases {
        assert_eq!(tool.keymap(), keymap);
        pick_tool(&mut region, &mut atlas, tool)?;

        let modifier_cases = [
            (plain(), base_brush, false),
            (KeyModifiers { control: true, ..plain() }, base_brush, true),
            (KeyModifiers { command: true, ..plain() }, base_brush, true),
            (KeyModifiers { shift: true, ..plain() }, UvSculptTool::Relax, false),
        ];

        for (modifiers, expected_brush, expected_invert) in modifier_cases {
            let mut commands = requests(&region.respond(&press_with(at, modifiers)).commands);

            commands.extend(requests(&region.respond(&release_with(at, modifiers)).commands));

            assert!(
                commands.iter().any(|action| matches!(
                    action,
                    Action::Uv(UvAction::Sculpt { tool: brush, invert: Some(invert), .. })
                        if *brush == expected_brush && *invert == expected_invert
                )),
                "{keymap} with {modifiers:?} expected ({expected_brush:?}, invert={expected_invert}), got {commands:?}"
            );
        }
    }

    Ok(())
}

#[test]
fn annotate_line_and_eraser_dispatch_annotate_actions_and_modifier_erases() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, annotated(uv_snapshot()), &mut atlas);
    let view = region.view_transform();
    let start = view.point_of_uv([0.2, 0.3]);
    let end = view.point_of_uv([0.7, 0.6]);

    pick_annotate_tool(&mut region, &mut atlas, "Annotate Line")?;

    let line_actions = requests(&drag(&mut region, &mut atlas, &[start, end]));

    assert!(matches!(
        line_actions.as_slice(),
        [Action::Annotation(AnnotationAction::Annotate {
            mode: Some(AnnotateMode::DrawStraight),
            owner: Some(AnnotationOwnerKind::Image),
            owner_id: Some(7),
            space: Some(AnnotationSpace::Image),
            points: Some(points),
            ..
        })] if points.len() == 2
    ));

    let oskey = KeyModifiers { command: true, ..plain() };
    let ctrl = KeyModifiers { control: true, ..plain() };

    for modifiers in [oskey, ctrl] {
        let erased = requests(&drag_with(&mut region, &mut atlas, &[start, end], modifiers));

        assert!(matches!(
            erased.as_slice(),
            [Action::Annotation(AnnotationAction::Annotate {
                mode: Some(AnnotateMode::Eraser),
                space: Some(AnnotationSpace::Image),
                eraser_radius_metres: Some(_),
                ..
            })]
        ));
    }

    pick_annotate_tool(&mut region, &mut atlas, "Annotate Eraser")?;
    for modifiers in [plain(), oskey, ctrl] {
        let erased = requests(&drag_with(&mut region, &mut atlas, &[start, end], modifiers));

        assert!(matches!(
            erased.as_slice(),
            [Action::Annotation(AnnotationAction::Annotate {
                mode: Some(AnnotateMode::Eraser),
                space: Some(AnnotationSpace::Image),
                eraser_radius_metres: Some(_),
                ..
            })]
        ));
    }

    Ok(())
}

#[test]
fn uv_rip_region_tool_drags_to_rip_and_move_and_clicks_to_select() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);

    assert_eq!(UvEditorTool::RipRegion.keymap(), "Image Editor Tool: Uv, Rip Region");
    pick_tool(&mut region, &mut atlas, UvEditorTool::RipRegion)?;

    let view = region.view_transform();
    let clicked = action_names(&click(&mut region, &mut atlas, view.point_of_uv([0.2, 0.2])));

    assert_eq!(clicked, vec!["uv_select"]);

    let path = [view.point_of_uv([0.0, 0.0]), view.point_of_uv([0.1, 0.0])];
    let dragged = action_names(&drag(&mut region, &mut atlas, &path));

    assert_eq!(dragged, vec!["begin_gesture", "realtime_drag_begin", "uv_rip", "uv_transform", "end_gesture"]);

    Ok(())
}

#[test]
fn annotate_polygon_waits_for_confirmation_while_modifier_erases() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(false, annotated(picture_snapshot()), &mut atlas);
    let view = region.view_transform();
    let p0 = view.point_of_uv([0.2, 0.2]);
    let p1 = view.point_of_uv([0.6, 0.2]);
    let p2 = view.point_of_uv([0.4, 0.7]);

    pick_annotate_tool(&mut region, &mut atlas, "Annotate Polygon")?;

    let oskey = KeyModifiers { command: true, ..plain() };
    let ctrl = KeyModifiers { control: true, ..plain() };

    for modifiers in [oskey, ctrl] {
        let erased = requests(&drag_with(&mut region, &mut atlas, &[p0, p1], modifiers));

        assert!(matches!(
            erased.as_slice(),
            [Action::Annotation(AnnotationAction::Annotate {
                mode: Some(AnnotateMode::Eraser),
                space: Some(AnnotationSpace::Image),
                ..
            })]
        ));
    }

    let first_drag = requests(&drag(&mut region, &mut atlas, &[p0, p1]));

    assert!(first_drag.is_empty(), "a single press-release starts the polygon without committing");
    assert!(matches!(region.gesture(), Some(CanvasGesture::Annotate(_))));

    click(&mut region, &mut atlas, p2);

    let committed =
        requests(&region.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: plain() }).commands);

    assert!(matches!(
        committed.as_slice(),
        [Action::Annotation(AnnotationAction::Annotate {
            mode: Some(AnnotateMode::DrawPoly),
            space: Some(AnnotationSpace::Image),
            points: Some(points),
            ..
        })] if points.len() == 2
    ));

    Ok(())
}

#[test]
fn f_and_shift_f_open_the_uv_sculpt_tools_radial_control_and_a_click_sets_the_brush() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = uv_snapshot();

    snapshot.uv_sculpt.size_pixels = 50.0;
    snapshot.uv_sculpt.strength = 0.5;

    let mut region = region_with(true, snapshot, &mut atlas);
    let view = region.view_transform();
    let at = view.point_of_uv([0.4, 0.4]);
    let wider = RegionPoint { x: at.x + 20.0, y: at.y };

    for tool in [UvEditorTool::Grab, UvEditorTool::Relax, UvEditorTool::Pinch] {
        pick_tool(&mut region, &mut atlas, tool)?;
        region.respond(&moved(at));

        let opened = region.respond(&RegionEvent::KeyPressed { key: "f".to_owned(), modifiers: plain() });

        assert!(requests(&opened.commands).is_empty(), "{tool:?}: F opens the radial control and registers nothing");
        assert!(matches!(region.gesture(), Some(CanvasGesture::Radial(_))), "{tool:?}: {:?}", region.gesture());

        region.respond(&moved(wider));

        let mut confirmed = requests(&region.respond(&press(wider)).commands);

        confirmed.extend(requests(&region.respond(&release(wider)).commands));

        assert!(
            matches!(
                confirmed.as_slice(),
                [Action::Uv(UvAction::SetSculptSettings { size: Some(size), strength: None, .. })] if *size > 50
            ),
            "{tool:?}: a click past the ring widens the brush: {confirmed:?}"
        );
        assert!(region.gesture().is_none());

        region.respond(&moved(at));
        region.respond(&RegionEvent::KeyPressed {
            key: "f".to_owned(),
            modifiers: KeyModifiers { shift: true, ..plain() },
        });
        region.respond(&moved(wider));

        let cancelled =
            region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: plain() }).commands;

        assert!(requests(&cancelled).is_empty(), "{tool:?}: Escape leaves the strength as it was: {cancelled:?}");
        assert!(region.gesture().is_none());
    }

    pick_tool(&mut region, &mut atlas, UvEditorTool::Tweak)?;
    region.respond(&RegionEvent::KeyPressed { key: "f".to_owned(), modifiers: plain() });

    assert!(!matches!(region.gesture(), Some(CanvasGesture::Radial(_))), "F is the sculpt tools' row only");

    Ok(())
}

#[test]
fn ctrl_and_a_right_drag_in_uv_edit_mode_lasso_selects_and_shift_subtracts() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(true, uv_snapshot(), &mut atlas);
    let view = region.view_transform();
    let path = [
        view.point_of_uv([0.1, 0.1]),
        view.point_of_uv([0.9, 0.1]),
        view.point_of_uv([0.9, 0.9]),
        view.point_of_uv([0.1, 0.9]),
    ];
    let control = KeyModifiers { control: true, ..plain() };
    let command = KeyModifiers { command: true, ..plain() };
    let control_shift = KeyModifiers { control: true, shift: true, ..plain() };

    for (modifiers, wanted) in [
        (control, UvSelectOperation::Add),
        (command, UvSelectOperation::Add),
        (control_shift, UvSelectOperation::Subtract),
    ] {
        let pressed = RegionEvent::PointerPressed {
            point: path[0],
            button: LogicalPointerButton::Secondary,
            modifiers,
            clicks: 1,
        };
        let released =
            RegionEvent::PointerReleased { point: path[3], button: LogicalPointerButton::Secondary, modifiers };
        let mut commands = region.respond(&pressed).commands;

        for point in &path[1..] {
            commands.extend(region.respond(&moved_with(*point, modifiers)).commands);
        }

        commands.extend(region.respond(&released).commands);

        let lassoed = requests(&commands);

        assert!(
            matches!(lassoed.as_slice(), [Action::Uv(UvAction::SelectLasso { mode: Some(mode), .. })] if *mode == wanted),
            "the UV Editor keymap's uv.select_lasso on Ctrl right drag, not image.curves_point_set: {lassoed:?}"
        );
    }

    Ok(())
}
