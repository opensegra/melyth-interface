use melyth_action_values::rigging::view_choices::CutoutMode;
use melyth_connection_values::joint_side::JointSide;
use melyth_interface_draw::draw_list::{DrawItem, MaskedPictureMark, PictureId, PictureMask};
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{
    KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply,
};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::reference_editor::reference_area_request::ReferenceAreaRequest;
use melyth_interface::reference_editor::reference_command::{OutlineTarget, ReferenceCommand};
use melyth_interface::reference_editor::reference_editor_region::ReferenceEditorRegion;
use melyth_interface::reference_editor::reference_header_press::ReferenceHeaderPress;
use melyth_interface::reference_editor::reference_sidebar_control::ReferenceSidebarControl;
use melyth_interface::reference_editor::reference_snapshot::JointRequestShown;
use melyth_interface::reference_editor::reference_snapshot::{
    CageHandleShown, CageShown, GuidesShown, JointShown, OutlinePoint, OutlineShown, PartShown, PixelPoint,
    ReferenceEditorSnapshot, ReferenceModeShown, ReferenceShown,
};
use melyth_interface::reference_editor::reference_view_state::OutlineSelect;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const WIDTH_POINTS: f32 = 1000.0;
const HEIGHT_POINTS: f32 = 26.0 + 1064.0;
const ORIGIN_X: f32 = 30.0;
const ORIGIN_Y: f32 = 58.0;
const PIXEL_TOLERANCE: f32 = 0.01;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn view() -> RegionView {
    RegionView { width_points: WIDTH_POINTS, height_points: HEIGHT_POINTS, scroll_y_points: 0.0 }
}

fn at_pixel(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x: ORIGIN_X + x, y: ORIGIN_Y + y }
}

fn press(point: RegionPoint, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks,
    }
}

fn moved(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }
}

fn release(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn commands(reply: &RegionReply) -> Vec<ReferenceCommand> {
    reply
        .commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => ReferenceCommand::parse(&operation.control_id()),
            _ => None,
        })
        .collect()
}

fn reference(id: u64) -> ReferenceShown {
    ReferenceShown {
        id,
        name: format!("Sheet {id}"),
        view_id: "front".to_owned(),
        view_label: "Front".to_owned(),
        width_pixels: 940.0,
        height_pixels: 1000.0,
        picture: PictureId(id),
        background_hidden: false,
        guides: None,
        aligned: false,
        top_or_bottom: false,
        height_metres: 1.7,
        offset_u: 0.0,
        offset_v: 0.0,
        flip: false,
    }
}

fn modes() -> Vec<ReferenceModeShown> {
    [("image", "Image"), ("cutOut", "Cut Out"), ("align", "Align"), ("rig", "Joints"), ("net", "Net")]
        .into_iter()
        .map(|(id, title)| ReferenceModeShown { id: id.to_owned(), title: title.to_owned(), icon: "DOT".to_owned() })
        .collect()
}

fn base_snapshot() -> ReferenceEditorSnapshot {
    ReferenceEditorSnapshot {
        modes: modes().into(),
        references: vec![reference(1), reference(2)].into(),
        part: Some(PartShown { id: 7, name: "Body".to_owned(), is_mesh: true, icon: "MESH".to_owned() }),
        ..ReferenceEditorSnapshot::default()
    }
}

fn open_outline() -> OutlineShown {
    OutlineShown {
        points: [(100.0, 100.0), (300.0, 100.0), (300.0, 300.0)]
            .map(|(x, y)| OutlinePoint::corner(PixelPoint::new(x, y)))
            .to_vec(),
        closed: false,
    }
}

fn region_in(
    mode: &str,
    snapshot: ReferenceEditorSnapshot,
) -> Result<(ReferenceEditorRegion, GlyphAtlas), Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = ReferenceEditorRegion::with_mode(mode);

    region.adopt(snapshot);
    region.laid_out(&view(), &mut atlas);
    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);

    Ok((region, atlas))
}

#[test]
fn the_image_mode_draws_the_active_picture_and_switches_references() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ReferenceEditorRegion::new();

    region.adopt(base_snapshot());

    let pictures: Vec<PictureId> = region
        .laid_out(&view(), &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Picture(mark) => Some(mark.picture),
            _ => None,
        })
        .collect();

    assert!(pictures.contains(&PictureId(1)));

    let second_tab = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "header.reference.2")
        .map(|target| RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + 4.0 });
    let Some(second_tab) = second_tab else { return Err("the second reference has a tab".into()) };

    region.respond(&press(second_tab, 1));

    assert_eq!(region.view_state().active_reference, Some(2));

    Ok(())
}

#[test]
fn the_mode_menu_lists_every_mode() -> TestOutcome {
    let (mut region, _atlas) = region_in("image", base_snapshot())?;

    let opened = region.respond(&press(RegionPoint { x: 68.0, y: 12.0 }, 1));
    let options = opened.commands.iter().find_map(|command| match command {
        RegionCommand::OpenOperationMenu { choices, .. } => Some(choices.len()),
        _ => None,
    });

    region.respond(&RegionEvent::MenuChosen {
        control_id: "header.mode".to_owned(),
        choice: MenuChoice::Region(PressedOperation::ReferenceHeader(ReferenceHeaderPress::SetMode {
            mode: "rig".to_owned(),
        })),
    });

    assert_eq!(options, Some(5));
    assert_eq!(region.view_state().mode, "rig");

    Ok(())
}

#[test]
fn the_pen_starts_closes_and_edits_an_outline() -> TestOutcome {
    let target = OutlineTarget { part: 7, reference: 1 };
    let (mut region, mut atlas) = region_in("cutOut", base_snapshot())?;

    let started = commands(&region.respond(&press(at_pixel(100.0, 100.0), 1)));

    region.respond(&release(at_pixel(100.0, 100.0)));

    let Some(ReferenceCommand::StartOutline { target: started_target, at, .. }) = started.first().cloned() else {
        return Err("the first click starts an outline".into());
    };

    assert_eq!(started_target, target);
    assert!((at.x - 100.0).abs() < PIXEL_TOLERANCE && (at.y - 100.0).abs() < PIXEL_TOLERANCE);

    region.adopt(ReferenceEditorSnapshot { outline: Some(open_outline()), ..base_snapshot() });
    region.laid_out(&view(), &mut atlas);

    region.respond(&press(at_pixel(100.0, 100.0), 1));

    let closed = commands(&region.respond(&release(at_pixel(100.0, 100.0))));

    assert!(
        matches!(closed.as_slice(), [ReferenceCommand::CloseOutline { target: closed_target, .. }] if *closed_target == target)
    );

    let toggled = commands(&region.respond(&press(at_pixel(300.0, 100.0), 2)));

    assert!(matches!(toggled.as_slice(), [ReferenceCommand::SetPoint { index: 1, point, .. }] if !point.is_corner()));

    let removed = commands(&region.respond(&key("delete")));

    assert!(matches!(removed.as_slice(), [ReferenceCommand::RemovePoint { index: 1, .. }]));

    Ok(())
}

#[test]
fn the_magnetic_lasso_toggle_traces_from_the_last_point_to_the_click() -> TestOutcome {
    let target = OutlineTarget { part: 7, reference: 1 };
    let (mut region, mut atlas) =
        region_in("cutOut", ReferenceEditorSnapshot { outline: Some(open_outline()), ..base_snapshot() })?;

    region.respond(&key("n"));

    let toggle = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "sidebar.magnetic_lasso")
        .map(|target| RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + 4.0 });
    let Some(toggle) = toggle else { return Err("the sidebar has a Magnetic Lasso toggle".into()) };

    region.respond(&press(toggle, 1));
    region.respond(&release(toggle));

    assert!(region.view_state().traces_magnetically);

    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);

    let traced = commands(&region.respond(&press(at_pixel(500.0, 400.0), 1)));

    region.respond(&release(at_pixel(500.0, 400.0)));

    let Some(ReferenceCommand::MagneticSegment { target: traced_target, from, to }) = traced.first().cloned() else {
        return Err(format!("a click with the toggle on traces a segment, got {traced:?}").into());
    };

    assert_eq!(traced_target, target);
    assert!((from.x - 300.0).abs() < PIXEL_TOLERANCE && (from.y - 300.0).abs() < PIXEL_TOLERANCE);
    assert!((to.x - 500.0).abs() < PIXEL_TOLERANCE && (to.y - 400.0).abs() < PIXEL_TOLERANCE);

    Ok(())
}

#[test]
fn an_option_click_places_the_pen_point_on_the_edge_and_refine_is_offered_once_closed() -> TestOutcome {
    let target = OutlineTarget { part: 7, reference: 1 };
    let (mut region, mut atlas) =
        region_in("cutOut", ReferenceEditorSnapshot { outline: Some(open_outline()), ..base_snapshot() })?;
    let option_press = RegionEvent::PointerPressed {
        point: at_pixel(500.0, 400.0),
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers { option: true, ..KeyModifiers::default() },
        clicks: 1,
    };
    let placed = commands(&region.respond(&option_press));

    assert!(
        matches!(placed.as_slice(), [ReferenceCommand::InsertSnappedPoint { target: placed_target, index: 3, at }] if *placed_target == target && (at.x - 500.0).abs() < PIXEL_TOLERANCE),
        "an Option click places a snapped point, got {placed:?}"
    );

    let closed = OutlineShown { closed: true, ..open_outline() };

    region.adopt(ReferenceEditorSnapshot { outline: Some(closed), ..base_snapshot() });
    region.respond(&key("n"));

    let refine = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "sidebar.refine_outline")
        .map(|target| RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + 4.0 });
    let Some(refine) = refine else { return Err("a closed outline offers Refine".into()) };

    let refined = commands(&region.respond(&press(refine, 1)));
    let refined = if refined.is_empty() { commands(&region.respond(&release(refine))) } else { refined };

    assert!(
        matches!(refined.as_slice(), [ReferenceCommand::RefineOutline { target: refined_target }] if *refined_target == target)
    );

    Ok(())
}

#[test]
fn a_dragged_lasso_cuts_the_subject_out() -> TestOutcome {
    let (mut region, mut atlas) = region_in("cutOut", base_snapshot())?;

    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);

    let lasso_button = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "sidebar.lasso")
        .map(|target| RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + 4.0 });
    let Some(lasso_button) = lasso_button else { return Err("the sidebar has a Lasso button".into()) };

    region.respond(&press(lasso_button, 1));
    region.respond(&release(lasso_button));

    assert_eq!(region.view_state().outline_select, Some(OutlineSelect::Lasso));

    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);
    region.respond(&press(at_pixel(50.0, 50.0), 1));
    for (x, y) in [(400.0, 60.0), (420.0, 500.0), (60.0, 520.0)] {
        region.respond(&moved(at_pixel(x, y)));
    }

    let cut = commands(&region.respond(&release(at_pixel(60.0, 520.0))));

    assert!(
        matches!(cut.as_slice(), [ReferenceCommand::EditCutout { mode: CutoutMode::Replace, lasso, .. }] if lasso.len() == 4)
    );
    assert_eq!(region.view_state().outline_select, None);

    Ok(())
}

#[test]
fn dragging_the_top_guide_aligns_the_view() -> TestOutcome {
    let (mut region, _atlas) = region_in("align", base_snapshot())?;
    let zoom = (1000.0_f32 / 940.0).min(1064.0 / 1000.0) * 0.9;
    let top_y = 26.0 + (1064.0 - 1000.0 * zoom) / 2.0;

    region.respond(&press(RegionPoint { x: 200.0, y: top_y + 1.0 }, 1));

    let aligned = commands(&region.respond(&moved(RegionPoint { x: 200.0, y: top_y + 100.0 * zoom })));

    let [ReferenceCommand::Align { reference: 1, guides, .. }] = aligned.as_slice() else {
        return Err("a guide drag aligns".into());
    };

    assert!((guides.top - 100.0).abs() < 0.5);
    assert!((guides.bottom - 1000.0).abs() < PIXEL_TOLERANCE);

    Ok(())
}

fn rig_snapshot() -> ReferenceEditorSnapshot {
    let joint = |name: &str, mark: Option<PixelPoint>, placed: bool| JointShown {
        name: name.to_owned(),
        title: name.to_owned(),
        side: JointSide::Centre,
        mark,
        placed,
        ..JointShown::default()
    };

    ReferenceEditorSnapshot {
        has_skeleton: true,
        joints: vec![joint("pelvis", Some(PixelPoint::new(470.0, 500.0)), true), joint("waist", None, false)],
        measure_order: vec!["pelvis".to_owned()],
        ..base_snapshot()
    }
}

#[test]
fn joints_are_dragged_placed_and_measured() -> TestOutcome {
    let (mut region, mut atlas) = region_in("rig", rig_snapshot())?;

    region.respond(&press(at_pixel(470.0, 500.0), 1));

    let first = commands(&region.respond(&moved(at_pixel(480.0, 510.0))));
    let second = commands(&region.respond(&moved(at_pixel(490.0, 520.0))));

    region.respond(&release(at_pixel(490.0, 520.0)));

    let gesture_of = |dragged: &[ReferenceCommand]| match dragged {
        [ReferenceCommand::SetJointMark { gesture, .. }] => Some(*gesture),
        _ => None,
    };

    assert!(gesture_of(&first).is_some());
    assert_eq!(gesture_of(&first), gesture_of(&second));

    region.adopt(rig_snapshot());
    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);

    let toggle = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "sidebar.measure_widths")
        .map(|target| RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + 4.0 });
    let Some(toggle) = toggle else { return Err("the sidebar has Measure Widths".into()) };

    region.respond(&press(toggle, 1));
    region.respond(&release(toggle));

    assert_eq!(region.view_state().active_joint.as_deref(), Some("pelvis"));

    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);
    region.respond(&press(at_pixel(400.0, 600.0), 1));

    let measured = commands(&region.respond(&press(at_pixel(540.0, 600.0), 1)));

    assert!(matches!(measured.as_slice(), [ReferenceCommand::SetJointWidth { joint, .. }] if joint == "pelvis"));

    Ok(())
}

#[test]
fn show_me_picks_the_next_joint_and_a_click_places_it() -> TestOutcome {
    let mut snapshot = rig_snapshot();

    snapshot.has_checklist = true;
    snapshot.next_joint =
        Some(JointRequestShown { joint: "waist".to_owned(), reference: 1, prompt: "Click the waist".to_owned() });

    let (mut region, mut atlas) = region_in("rig", snapshot)?;

    region.respond(&key("n"));

    let show_me = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "sidebar.show_me")
        .map(|target| RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + 4.0 });
    let Some(show_me) = show_me else { return Err("the sidebar has Show Me".into()) };

    region.respond(&press(show_me, 1));
    region.respond(&release(show_me));

    assert_eq!(region.view_state().active_joint.as_deref(), Some("waist"));

    region.respond(&key("n"));
    region.laid_out(&view(), &mut atlas);

    let placed = commands(&region.respond(&press(at_pixel(300.0, 300.0), 1)));

    assert!(matches!(
        placed.as_slice(),
        [ReferenceCommand::SetJointMark { joint, at: Some(at), .. }] if joint == "waist" && (at.y - 300.0).abs() < PIXEL_TOLERANCE
    ));

    Ok(())
}

#[test]
fn a_cage_handle_drag_moves_the_net() -> TestOutcome {
    let snapshot = ReferenceEditorSnapshot {
        has_skeleton: true,
        cage_handles: vec![CageHandleShown {
            bone: "waist".to_owned(),
            ring: 0,
            side: "across_negative".to_owned(),
            at: PixelPoint::new(200.0, 200.0),
            centre: PixelPoint::new(220.0, 200.0),
        }],
        cages: vec![CageShown {
            bone: "waist".to_owned(),
            title: "Pelvis → waist".to_owned(),
            section_title: "Waist".to_owned(),
            rings_along: vec![0.0, 0.5, 1.0],
        }],
        ..base_snapshot()
    };
    let (mut region, _atlas) = region_in("net", snapshot)?;

    region.respond(&press(at_pixel(200.0, 200.0), 1));

    let moved_net = commands(&region.respond(&moved(at_pixel(230.0, 210.0))));

    assert_eq!(region.view_state().active_bone.as_deref(), Some("waist"));
    assert!(matches!(
        moved_net.as_slice(),
        [ReferenceCommand::MoveCageHandle { bone, ring: 0, at, .. }] if bone == "waist" && (at.x - 230.0).abs() < PIXEL_TOLERANCE
    ));

    Ok(())
}

#[test]
fn the_height_field_sets_the_placement() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = ReferenceEditorRegion::new();

    region.adopt(base_snapshot());

    let field = region
        .laid_out(&view(), &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "sidebar.height.1")
        .map(|target| RegionPoint {
            x: target.rect.x + 0.5 * target.rect.width,
            y: target.rect.y + 0.5 * target.rect.height,
        });
    let Some(field) = field else { return Err("the sidebar has a Height field".into()) };

    region.respond(&press(field, 1));

    let started = region.respond(&release(field));

    region.respond(&key("delete"));
    region.respond(&RegionEvent::TextTyped { text: "1.85".to_owned() });

    let committed = commands(&region.respond(&key("return")));

    assert!(started.commands.iter().any(|command| matches!(command, RegionCommand::StartTextEditing { .. })));
    assert!(matches!(
        committed.as_slice(),
        [ReferenceCommand::SetPlacement { reference: 1, height_metres, .. }] if (height_metres - 1.85).abs() < 1e-9
    ));

    Ok(())
}

#[test]
fn every_command_round_trips_through_its_id() {
    let target = OutlineTarget { part: 3, reference: 9 };
    let point = OutlinePoint {
        anchor: PixelPoint::new(1.5, -2.25),
        handle_in: PixelPoint::new(-3.0, 0.5),
        handle_out: PixelPoint::new(3.0, -0.5),
        mirrored: false,
    };
    let every = [
        ReferenceCommand::ClearOutline { target },
        ReferenceCommand::StartOutline { target, at: PixelPoint::new(4.0, 5.0), gesture: 11 },
        ReferenceCommand::InsertPoint { target, index: 2, at: PixelPoint::new(4.0, 5.0), gesture: 12 },
        ReferenceCommand::SetPoint { target, index: 1, point, gesture: 13 },
        ReferenceCommand::RemovePoint { target, index: 1, gesture: 14 },
        ReferenceCommand::CloseOutline { target, gesture: 15 },
        ReferenceCommand::AutoOutline { target },
        ReferenceCommand::AutoOutlineBox {
            target,
            corner: PixelPoint::new(1.0, 2.0),
            opposite: PixelPoint::new(30.0, 40.0),
        },
        ReferenceCommand::EditCutout {
            target,
            mode: CutoutMode::Subtract,
            lasso: vec![PixelPoint::new(1.0, 2.0), PixelPoint::new(3.0, 4.0), PixelPoint::new(5.0, 6.0)],
        },
        ReferenceCommand::SnapToEdges { target },
        ReferenceCommand::MagneticSegment { target, from: PixelPoint::new(1.0, 2.0), to: PixelPoint::new(30.0, 40.0) },
        ReferenceCommand::InsertSnappedPoint { target, index: 3, at: PixelPoint::new(4.0, 5.0) },
        ReferenceCommand::RefineOutline { target },
        ReferenceCommand::SetBackgroundHidden { reference: 9, hidden: true },
        ReferenceCommand::Align {
            reference: 9,
            guides: GuidesShown { top: 1.0, bottom: 900.0, center: 450.0, height_metres: 1.8 },
            gesture: 16,
        },
        ReferenceCommand::AutoAlign { height_metres: Some(1.75) },
        ReferenceCommand::AutoAlign { height_metres: None },
        ReferenceCommand::SetAlignedHeight { height_metres: 1.6 },
        ReferenceCommand::SetJointMark {
            reference: 9,
            joint: "left_knee".to_owned(),
            at: Some(PixelPoint::new(3.0, 4.0)),
            gesture: 17,
        },
        ReferenceCommand::SetJointMark { reference: 9, joint: "left_knee".to_owned(), at: None, gesture: 18 },
        ReferenceCommand::SetJointWidth {
            reference: 9,
            joint: "waist".to_owned(),
            first: PixelPoint::new(1.0, 2.0),
            second: PixelPoint::new(3.0, 4.0),
            gesture: 19,
        },
        ReferenceCommand::MeasureWidths { reference: 9 },
        ReferenceCommand::RemoveSkeleton,
        ReferenceCommand::WrapBones,
        ReferenceCommand::MoveCageHandle {
            reference: 9,
            bone: "waist".to_owned(),
            ring: 1,
            side: "across_positive".to_owned(),
            at: PixelPoint::new(2.0, 3.0),
            gesture: 20,
        },
        ReferenceCommand::AddCageRing { bone: "waist".to_owned(), along: 0.25 },
        ReferenceCommand::RemoveCageRing { bone: "waist".to_owned(), ring: 1 },
        ReferenceCommand::RemoveBoneCage { bone: "waist".to_owned() },
        ReferenceCommand::SetView { reference: 9, view: "left".to_owned() },
        ReferenceCommand::SetPlacement {
            reference: 9,
            height_metres: 1.7,
            u: 0.1,
            v: -0.2,
            flip: true,
            gesture: Some(21),
        },
        ReferenceCommand::SetPlacement {
            reference: 9,
            height_metres: 1.7,
            u: 0.1,
            v: -0.2,
            flip: false,
            gesture: None,
        },
        ReferenceCommand::RemoveReference { reference: 9 },
    ];

    for command in every {
        assert_eq!(ReferenceCommand::parse(&command.operator_id()), Some(command));
    }
}

#[test]
fn a_busy_background_switches_the_cut_out_to_the_lasso() -> TestOutcome {
    let (mut region, _atlas) = region_in("cutOut", base_snapshot())?;

    let reply = region.adopt_area_request(&ReferenceAreaRequest::ChooseOutlineSelect(Some(OutlineSelect::Lasso)));

    assert!(reply.redraw);
    assert_eq!(region.view_state().outline_select, Some(OutlineSelect::Lasso));

    Ok(())
}

#[test]
fn a_hidden_background_fades_outside_the_cut_out_and_the_loupe_is_round() -> TestOutcome {
    let mut hidden = reference(1);

    hidden.background_hidden = true;

    let closed = OutlineShown { closed: true, ..open_outline() };
    let snapshot = ReferenceEditorSnapshot {
        references: vec![hidden].into(),
        outline: Some(closed.clone()),
        cutouts: vec![closed],
        ..base_snapshot()
    };
    let (mut region, mut atlas) = region_in("cutOut", snapshot)?;
    let faded = region.laid_out(&view(), &mut atlas).draw.items.iter().any(|drawn| {
        matches!(
            drawn,
            DrawItem::MaskedPicture(MaskedPictureMark { mask: PictureMask::Polygon(points), outside_tint: Some(_), .. })
                if points.len() > 2
        )
    });

    assert!(faded);

    let (mut rig, mut rig_atlas) = region_in("rig", rig_snapshot())?;

    rig.respond(&press(at_pixel(470.0, 500.0), 1));
    rig.respond(&moved(at_pixel(480.0, 510.0)));

    let round = rig.laid_out(&view(), &mut rig_atlas).draw.items.iter().any(|drawn| {
        matches!(
            drawn,
            DrawItem::MaskedPicture(MaskedPictureMark { mask: PictureMask::Circle { .. }, outside_tint: None, .. })
        )
    });

    assert!(round);

    Ok(())
}

#[test]
fn the_sidebar_is_panel_data_drawn_by_the_generic_renderer() -> TestOutcome {
    let (mut region, mut atlas) = region_in("cutOut", base_snapshot())?;

    region.respond(&key("n"));

    let targets: Vec<HitTarget> = region.laid_out(&view(), &mut atlas).hits.targets.iter().cloned().collect();
    let target_of = |control_id: &str| targets.iter().find(|target| target.control_id == control_id);
    let lasso = target_of("sidebar.lasso").ok_or("the sidebar has a Lasso toggle")?;
    let auto_outline = target_of("sidebar.auto_outline").ok_or("the sidebar has Auto Outline")?;

    assert!(matches!(&lasso.action, HitAction::SetProperty { field: path, .. } if path == "sidebar.lasso"));
    assert!(matches!(
        &auto_outline.action,
        HitAction::RunOperator { operation: PressedOperation::ReferenceSidebar(ReferenceSidebarControl::AutoOutline) }
    ));

    Ok(())
}
