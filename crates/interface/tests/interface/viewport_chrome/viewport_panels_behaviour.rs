use crate::viewport_chrome_harness::{
    TestOutcome, VIEW, centre, click, drag, flag, load_system_atlas, open_sidebar_by_its_opener, panels_snapshot,
    press_with, region_with, release, setting_changes, target_rect, target_rect_containing, texts_of,
};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::PanelLayout;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::panel_row::RegionLayout;
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use melyth_interface::viewport_chrome::chrome_command::ChromeMenu;
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, WeightCommand};
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::chrome_panels::SIDEBAR_REGION_NAME;
use melyth_interface::viewport_chrome::header_table_layouts::insert_header_table_layouts;
use melyth_interface::viewport_chrome::last_operation_fields::{adjustable_kinds, operation_fields_of};
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::tool_options_panel_of;
use melyth_interface::viewport_chrome::setting_path::{SettingChange, SettingOwner};
use melyth_interface::viewport_chrome::sidebar_tab::SidebarTab;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::{
    InfoRow, LastOperationFacts, MedianFacts, ObjectTypeFacts, PanelLabelAnchor, VertexWeightsFacts, ViewLabel,
    WeightRowFacts, object_path,
};
use melyth_interface::viewport_chrome::viewport_popover_region::ViewportPopoverRegion;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;
use std::time::{Duration, Instant};

#[test]
fn setting_commands_round_trip_every_value_kind() -> TestOutcome {
    let changes = [
        SettingChange { gesture: None, path: "view.overlays.show_floor".to_owned(), value: flag(true) },
        SettingChange { gesture: None, path: "tool.snap_face_nearest_steps".to_owned(), value: ShownValue::Whole(4) },
        SettingChange { gesture: None, path: "view.lens".to_owned(), value: ShownValue::Real(35.5) },
        SettingChange {
            gesture: None,
            path: "scene.cursor.location".to_owned(),
            value: ShownValue::Reals(vec![1.0, -2.5, 0.0]),
        },
        SettingChange {
            gesture: None,
            path: "tool.transform_pivot_point".to_owned(),
            value: ShownValue::Choice("cursor".to_owned()),
        },
        SettingChange {
            gesture: None,
            path: "operation.pattern".to_owned(),
            value: ShownValue::Text("Cube=*, a:b".to_owned()),
        },
    ];

    for change in changes {
        let typed = PressedOperation::from(change.clone()).chrome_command();

        assert_eq!(typed, Some(ChromeCommand::ChangeSetting { change }));
    }

    assert_eq!(SettingOwner::parse("view.shading.show_xray"), SettingOwner::View);
    assert_eq!(SettingOwner::parse("tool.use_snap"), SettingOwner::Tool);
    assert_eq!(SettingOwner::parse("operation.extend"), SettingOwner::Operation);
    assert_eq!(SettingOwner::parse("scene.cursor.rotation_euler@degrees"), SettingOwner::EngineInDegrees);
    assert_eq!(SettingOwner::parse("objects[\"Cube\"].location"), SettingOwner::Engine);

    Ok(())
}

#[test]
fn tool_settings_options_and_header_pivot_open_their_popups() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);

    for (control_id, menu) in [
        ("menu.VIEW3D_PT_tools_options", "menu.VIEW3D_PT_tools_options"),
        ("menu.VIEW3D_PT_pivot_point", "menu.VIEW3D_PT_pivot_point"),
    ] {
        let rect = target_rect(&region, control_id)?;
        let commands = region.respond(&press_with(centre(rect), KeyModifiers::default())).commands;

        assert!(matches!(
            commands.as_slice(),
            [RegionCommand::OpenHostedPopover { popover: HostedPopoverOpening::Viewport(popup), .. }]
                if ChromeMenu::Popover(*popup).id() == menu
        ));
        region.respond(&RegionEvent::MenuDismissed { control_id: menu.to_owned() });
        region.laid_out(&VIEW, &mut atlas);
    }

    assert_eq!(
        ViewportPopup::every().find(|shown| shown.popup_id() == "VIEW3D_PT_pivot_point"),
        Some(ViewportPopup::PivotPoint)
    );

    Ok(())
}

#[test]
fn transform_readout_replaces_the_tool_settings() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Object);

    snapshot.panels.transform_readout = Some("D: 1 m (1 m) along global X".to_owned());

    let mut region = region_with(snapshot, &mut atlas);

    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text.starts_with("D: 1 m")));
    assert!(target_rect(&region, "menu.VIEW3D_PT_tools_options").is_err());
    assert!(target_rect(&region, "setting:tool.use_snap").is_ok());

    Ok(())
}

#[test]
fn sidebar_opens_switches_tabs_and_drags_the_view_lens() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);
    let commands = open_sidebar_by_its_opener(&mut region, &mut atlas)?;

    assert_eq!(commands, vec![RegionCommand::ToggleRegion { region: SIDEBAR_REGION_NAME.to_owned() }]);
    assert!(region.sidebar_shown());

    let view_tab = target_rect(&region, &SidebarTab::View.control_id())?;

    click(&mut region, &mut atlas, centre(view_tab));
    assert_eq!(region.sidebar_tab(), SidebarTab::View);

    let lens = target_rect_containing(&region, "view.lens")?;
    let commands = drag(&mut region, centre(lens), 60.0);

    let changes = setting_changes(&commands);

    assert!(!changes.is_empty(), "dragging the lens sent {commands:?}");
    assert!(changes.iter().all(|change| change.path == "view.lens"));
    assert!(matches!(changes.last().map(|change| &change.value), Some(ShownValue::Real(lens)) if *lens > 50.0));

    Ok(())
}

#[test]
fn sidebar_item_tab_edits_the_object_through_its_property_path() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);

    region.toggle_sidebar();
    region.laid_out(&VIEW, &mut atlas);

    let location_path = format!("{}[0]", object_path("Cube", "location"));
    let location = target_rect_containing(&region, &location_path)?;
    let commands = drag(&mut region, centre(location), 60.0);

    assert!(
        commands.iter().any(|command| matches!(
            command,
            RegionCommand::SetProperty { field: path, value: ShownValue::Real(_), .. } if path.path() == location_path
        )),
        "dragging the location sent {commands:?}"
    );
    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text == "Transform"));

    Ok(())
}

#[test]
fn pointer_over_the_sidebar_never_reaches_the_scene() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);

    region.toggle_sidebar();
    region.laid_out(&VIEW, &mut atlas);

    let inside = RegionPoint { x: VIEW.width_points - 100.0, y: 500.0 };

    region.respond(&RegionEvent::PointerMoved { point: inside, modifiers: KeyModifiers::default() });
    assert!(!region.passes_through());

    let scene = RegionPoint { x: 600.0, y: 500.0 };

    region.respond(&RegionEvent::PointerMoved { point: scene, modifiers: KeyModifiers::default() });
    assert!(region.passes_through());

    Ok(())
}

#[test]
fn redo_panel_lists_the_operation_fields_and_adjusts_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Edit);

    snapshot.panels.in_edit_mode = true;
    snapshot.panels.last_operation =
        Some(LastOperationFacts { label: "Dissolve Edges".to_owned(), kind: "dissolve_edges".to_owned(), open: true });
    snapshot.panels.values.insert("operation.use_face_split".to_owned(), flag(false));

    let mut region = region_with(snapshot, &mut atlas);

    assert!(region.shows_last_operation());
    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text == "Dissolve Edges"));

    let face_split = target_rect_containing(&region, "operation.use_face_split")?;
    let changes = setting_changes(&click(&mut region, &mut atlas, centre(face_split)));

    assert_eq!(
        changes,
        vec![SettingChange { gesture: None, path: "operation.use_face_split".to_owned(), value: flag(true) }]
    );

    Ok(())
}

#[test]
fn every_adjustable_kind_has_unique_keys() {
    for kind in adjustable_kinds() {
        let Some(fields) = operation_fields_of(kind) else { panic!("{kind} lost its fields") };

        let mut keys: Vec<&str> = fields.iter().map(|field| field.key()).collect();
        let listed = keys.len();

        keys.sort_unstable();
        keys.dedup();
        assert_eq!(keys.len(), listed, "{kind} repeats a key");
    }
}

#[test]
fn view_labels_and_the_auto_keying_warning_are_drawn() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Object);

    snapshot.panels.labels = vec![ViewLabel {
        text: "Suzanne".to_owned(),
        x_points: 400.0,
        y_points: 300.0,
        colour: Rgba::grey(1.0),
        anchor: PanelLabelAnchor::Left,
        outlined: true,
    }];
    snapshot.panels.auto_keying_warning = true;

    let mut region = region_with(snapshot, &mut atlas);
    let texts = texts_of(&mut region, &mut atlas);

    assert_eq!(texts.iter().filter(|text| *text == "Suzanne").count(), 9, "eight outline copies and the label");
    assert!(texts.iter().any(|text| text == "Auto Keying On"));

    Ok(())
}

fn mode_content(mode: ChromeMode) -> PropertiesContent {
    let deviation = match mode {
        ChromeMode::Edit => Some("object=mesh,mode=edit"),
        ChromeMode::Sculpt => Some("object=mesh,mode=sculpt"),
        ChromeMode::VertexPaint => Some("object=mesh,mode=vertex_paint"),
        ChromeMode::WeightPaint => Some("object=mesh,mode=weight_paint"),
        ChromeMode::TexturePaint => Some("object=mesh,mode=texture_paint"),
        ChromeMode::Object
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::WeightGreasePencil
        | ChromeMode::VertexGreasePencil => None,
    };
    let deviations: Vec<&str> = deviation.into_iter().collect();

    PropertiesContent {
        states: PanelStateContext::of_recorded("object=mesh", &deviations, &[], None),
        ..PropertiesContent::default()
    }
}

fn popover_with(
    popup: ViewportPopup,
    snapshot: ViewportChromeSnapshot,
    atlas: &mut GlyphAtlas,
) -> (ViewportPopoverRegion, RegionView) {
    let mut region = ViewportPopoverRegion::new(popup);
    let mut snapshot = snapshot;
    let mode = snapshot.mode;

    insert_header_table_layouts(&mut snapshot.panels, mode_content(mode), mode);
    region.adopt(snapshot);

    let (width_points, height_points) = region.preferred_size(atlas);
    let view = RegionView { width_points, height_points, scroll_y_points: 0.0 };

    region.laid_out(&view, atlas);

    (region, view)
}

fn popover_click(
    region: &mut ViewportPopoverRegion,
    view: &RegionView,
    atlas: &mut GlyphAtlas,
    fragment: &str,
    modifiers: KeyModifiers,
) -> Result<Vec<RegionCommand>, String> {
    let targets = &region.laid_out(view, atlas).hits.targets;
    let rect =
        targets.iter().find(|target| target.control_id.contains(fragment)).map(|target| target.rect).ok_or_else(
            || {
                let shown: Vec<&str> = targets.iter().map(|target| target.control_id.as_str()).collect();

                format!("no popover target {fragment} among {shown:?}")
            },
        )?;
    let point = centre(rect);
    let mut commands = region.respond(&press_with(point, modifiers)).commands;

    region.laid_out(view, atlas);
    commands.extend(region.respond(&release(point)).commands);

    Ok(commands)
}

#[test]
fn every_popup_lays_out_at_a_preferred_size() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for mode in [ChromeMode::Object, ChromeMode::Edit, ChromeMode::Sculpt, ChromeMode::WeightPaint] {
        let has_tool_options = tool_options_panel_of(mode).is_some();
        let shown_popups =
            ViewportPopup::FIXED.into_iter().filter(|popup| *popup != ViewportPopup::ToolOptions || has_tool_options);

        for popup in shown_popups {
            let (mut region, view) = popover_with(popup, panels_snapshot(mode), &mut atlas);

            assert!(view.height_points > 0.0, "{popup:?} in {mode:?} has no height");
            assert!(
                !region.laid_out(&view, &mut atlas).hits.targets.is_empty(),
                "{popup:?} in {mode:?} has no controls"
            );
            assert_eq!(ViewportPopup::every().find(|shown| shown.popup_id() == popup.popup_id()), Some(popup));
        }
    }

    Ok(())
}

#[test]
fn overlay_popover_toggles_route_to_the_view() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_with(ViewportPopup::Overlays, panels_snapshot(ChromeMode::Object), &mut atlas);

    let changes = setting_changes(&popover_click(
        &mut region,
        &view,
        &mut atlas,
        "view.overlays.show_floor",
        KeyModifiers::default(),
    )?);

    assert_eq!(
        changes,
        vec![SettingChange { gesture: None, path: "view.overlays.show_floor".to_owned(), value: flag(false) }]
    );

    Ok(())
}

#[test]
fn snap_targets_pick_one_and_shift_extends() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (mut region, view) = popover_with(ViewportPopup::Snapping, panels_snapshot(ChromeMode::Object), &mut atlas);

    let single = setting_changes(&popover_click(
        &mut region,
        &view,
        &mut atlas,
        "tool.snap_elements_base:VERTEX",
        KeyModifiers::default(),
    )?);
    let shift = KeyModifiers { shift: true, ..KeyModifiers::default() };
    let extended =
        setting_changes(&popover_click(&mut region, &view, &mut atlas, "tool.snap_elements_base:EDGE", shift)?);

    assert_eq!(
        single,
        vec![SettingChange {
            gesture: None,
            path: "tool.snap_elements_base:VERTEX".to_owned(),
            value: ShownValue::Choice("exclusive".to_owned())
        }]
    );
    assert_eq!(
        extended,
        vec![SettingChange { gesture: None, path: "tool.snap_elements_base:EDGE".to_owned(), value: flag(true) }]
    );

    Ok(())
}

#[test]
fn full_chrome_with_sidebar_and_tool_settings_lays_out_under_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Object);

    snapshot.panels.last_operation =
        Some(LastOperationFacts { label: "Subdivide".to_owned(), kind: "subdivide_edges".to_owned(), open: true });
    snapshot.view_info_lines = vec!["User Perspective".to_owned(), "(1) Collection | Cube".to_owned()];

    let mut region = region_with(snapshot, &mut atlas);

    region.toggle_sidebar();

    let views = [VIEW, RegionView { width_points: 1199.0, ..VIEW }];
    let mut durations: Vec<Duration> = Vec::new();

    for round in 0..200 {
        let view = views[round % 2];
        let started = Instant::now();

        region.laid_out(&view, &mut atlas);
        durations.push(started.elapsed());
    }

    durations.sort();

    let median = durations[durations.len() / 2];

    assert!(region.sidebar_shown() && region.regions_shown().tool_header && region.shows_last_operation());
    assert!(median < Duration::from_millis(1), "median layout {median:?}");

    Ok(())
}

#[test]
fn header_carries_the_transform_controls_and_object_types() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);

    for control_id in [
        "setting:tool.use_snap",
        "setting:tool.use_proportional_edit_objects",
        "menu.VIEW3D_PT_pivot_point",
        "menu.VIEW3D_PT_transform_orientations",
        "menu.VIEW3D_PT_object_type_visibility",
    ] {
        let rect = target_rect(&region, control_id)?;
        assert!(rect.y < 26.0, "{control_id} is not in the header");
    }

    let snap = target_rect(&region, "setting:tool.use_snap")?;
    let changes = setting_changes(&click(&mut region, &mut atlas, centre(snap)));

    assert_eq!(changes, vec![SettingChange::new("tool.use_snap", flag(true))]);

    Ok(())
}

#[test]
fn sculpt_tool_settings_open_brush_and_mode_popups() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Sculpt);

    snapshot.active_tool = Some("Brush".to_owned());

    let region = region_with(snapshot, &mut atlas);

    for control_id in [
        "menu.VIEW3D_PT_tools_brush_settings_advanced",
        "menu.VIEW3D_PT_tools_brush_stroke",
        "menu.VIEW3D_PT_sculpt_dyntopo",
        "menu.VIEW3D_PT_sculpt_options",
        "menu.VIEW3D_PT_sculpt_automasking",
        "setting:objects[\"Cube\"].data.use_mirror_x",
    ] {
        target_rect(&region, control_id)?;
    }

    Ok(())
}

#[test]
fn table_popups_show_the_layout_the_glue_supplies() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Sculpt);
    let popup = ViewportPopup::every()
        .find(|shown| shown.popup_id() == "VIEW3D_PT_sculpt_dyntopo")
        .ok_or("no dyntopo popup")?;
    let table = RegionLayout {
        panels: vec![PanelLayout {
            id: "VIEW3D_PT_sculpt_dyntopo".to_owned(),
            title: "Dyntopo".to_owned(),
            closed: false,
            hides_header: false,
            header: Vec::new(),
            body: vec![PanelRow::Property {
                field: PanelField::of("scene.tool_settings.sculpt.detail_size".to_owned()),
                label: "Detail Size".to_owned(),
                control: PropertyControl::Number {
                    minimum: 0.5,
                    maximum: 40.0,
                    step: 1.0,
                    precision: 2,
                    unit: Some("px".to_owned()),
                    soft_range: None,
                },
                icon: None,
                enabled: true,
            }],
            children: Vec::new(),
        }]
        .into(),
        property_split: true,
    };

    snapshot.panels.table_layouts.insert("VIEW3D_PT_sculpt_dyntopo".to_owned(), table);
    snapshot.panels.values.insert("scene.tool_settings.sculpt.detail_size".to_owned(), ShownValue::Real(12.0));

    let (mut region, view) = popover_with(popup, snapshot, &mut atlas);
    let hits = &region.laid_out(&view, &mut atlas).hits.targets;

    assert!(hits.iter().any(|target| target.control_id.contains("detail_size")));

    Ok(())
}

#[test]
fn edit_mode_sidebar_edits_the_median_and_vertex_weights() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Edit);

    snapshot.panels.in_edit_mode = true;
    snapshot.panels.median = Some(MedianFacts { vertices: 4, edges: 4 });
    snapshot.panels.values.insert("median.location".to_owned(), ShownValue::Reals(vec![0.0, 0.0, 1.0]));
    snapshot.panels.values.insert("view.median_global".to_owned(), ShownValue::Choice("local".to_owned()));
    snapshot.panels.values.insert("median.edge_crease".to_owned(), ShownValue::Real(0.0));
    snapshot.panels.vertex_weights = Some(VertexWeightsFacts {
        rows: vec![WeightRowFacts { group: 2, name: "Spine".to_owned(), active: true, locked: false }],
        copy_disabled: false,
    });
    snapshot.panels.values.insert("weights.2".to_owned(), ShownValue::Real(0.5));

    let mut region = region_with(snapshot, &mut atlas);

    region.toggle_sidebar();
    region.laid_out(&VIEW, &mut atlas);

    let texts = texts_of(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "Median:"));

    let location = target_rect_containing(&region, "median.location")?;
    let changes = setting_changes(&drag(&mut region, centre(location), 60.0));

    assert!(changes.iter().any(|change| change.path == "median.location" && change.gesture.is_some()));

    region.laid_out(&VIEW, &mut atlas);

    let normalize = target_rect_containing(&region, "normalize_active_vertex")?;
    let commands = click(&mut region, &mut atlas, centre(normalize));

    assert!(commands.iter().any(|command| matches!(
        command,
        RegionCommand::RunOperator { operation } if matches!(
            operation.chrome_command(),
            Some(ChromeCommand::RunWeightCommand { command: WeightCommand::NormalizeActiveVertex, group: None })
        )
    )));

    Ok(())
}

#[test]
fn view_info_shows_timings_and_statistics() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Object);

    snapshot.panels.timing_rows =
        vec![InfoRow { label: "Total".to_owned(), value: "12.00 ms".to_owned(), alarming: false }];
    snapshot.panels.statistic_rows =
        vec![InfoRow { label: "Objects".to_owned(), value: "1/3".to_owned(), alarming: false }];

    let mut region = region_with(snapshot, &mut atlas);
    let texts = texts_of(&mut region, &mut atlas);

    for expected in ["Total", "12.00 ms", "Objects", "1/3"] {
        assert!(texts.iter().any(|text| text == expected), "{expected} is not drawn");
    }

    Ok(())
}

#[test]
fn redo_panel_hides_conditional_rows_and_picks_flags() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Edit);

    snapshot.panels.last_operation = Some(LastOperationFacts {
        label: "Intersect (Knife)".to_owned(),
        kind: "intersect_knife".to_owned(),
        open: true,
    });
    snapshot.panels.values.insert("operation.solver".to_owned(), ShownValue::Text("exact".to_owned()));

    let region = region_with(snapshot.clone(), &mut atlas);

    assert!(target_rect_containing(&region, "operation.threshold").is_err());

    snapshot.panels.values.insert("operation.solver".to_owned(), ShownValue::Text("float".to_owned()));

    let region = region_with(snapshot, &mut atlas);

    assert!(target_rect_containing(&region, "operation.threshold").is_ok());

    let mut flagged = panels_snapshot(ChromeMode::Edit);

    flagged.panels.last_operation = Some(LastOperationFacts {
        label: "Limited Dissolve".to_owned(),
        kind: "dissolve_limited".to_owned(),
        open: true,
    });
    flagged.panels.values.insert("operation.delimit".to_owned(), ShownValue::Text("normal".to_owned()));

    let mut region = region_with(flagged, &mut atlas);
    let seam = target_rect_containing(&region, "operation.delimit:seam")?;
    let changes = setting_changes(&click(&mut region, &mut atlas, centre(seam)));

    assert_eq!(changes, vec![SettingChange::new("operation.delimit:seam", ShownValue::Choice("exclusive".to_owned()))]);

    Ok(())
}

#[test]
fn metaball_item_tab_edits_the_active_element() -> TestOutcome {
    use melyth_interface::viewport_chrome::sidebar_view_panels::{meta_element_path, meta_size_fields};
    use melyth_interface::viewport_chrome::viewport_sidebar_snapshot::MetaElementFacts;

    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Edit);
    let root = "metaballs[\"Mball\"].elements.active";
    let path = |field: &str| meta_element_path(root, field);

    snapshot.panels.in_edit_mode = true;
    snapshot.panels.sidebar.meta_element =
        Some(Some(MetaElementFacts { root: root.to_owned(), element_type: "ELLIPSOID".to_owned() }));
    snapshot.panels.values.insert(path("co"), ShownValue::Reals(vec![0.0, 0.0, 0.0]));
    snapshot.panels.values.insert(path("radius"), ShownValue::Real(2.0));
    snapshot.panels.values.insert(path("stiffness"), ShownValue::Real(2.0));
    snapshot.panels.values.insert(path("type"), ShownValue::Choice("ELLIPSOID".to_owned()));
    for (field, _) in meta_size_fields("ELLIPSOID") {
        snapshot.panels.values.insert(path(field), ShownValue::Real(1.0));
    }

    let mut region = region_with(snapshot, &mut atlas);

    region.toggle_sidebar();
    region.laid_out(&VIEW, &mut atlas);

    assert!(texts_of(&mut region, &mut atlas).iter().any(|text| text == "Size:"));

    let radius = target_rect_containing(&region, &path("radius"))?;
    let commands = drag(&mut region, centre(radius), 40.0);

    assert!(commands.iter().any(|command| matches!(
        command,
        RegionCommand::SetProperty { field: changed, gesture: Some(_), .. } if changed.path() == path("radius")
    )));
    region.laid_out(&VIEW, &mut atlas);
    assert!(target_rect_containing(&region, &path("size_z")).is_ok());

    Ok(())
}

#[test]
fn texture_slot_list_offers_every_paint_slot_to_add() {
    use melyth_interface::viewport_chrome::slot_lists::{add_paint_slot_id, slot_list_layout};
    use melyth_interface::viewport_chrome::viewport_popup_kind::TEXTURE_PAINT_SLOTS;

    let layout = slot_list_layout(TEXTURE_PAINT_SLOTS, &[]);
    let operators: Vec<String> = layout
        .panels
        .iter()
        .flat_map(|panel| panel.body.iter())
        .filter_map(|node| match node {
            PanelRow::Operator { operation, .. } => Some(operation.control_id()),
            _ => None,
        })
        .collect();

    assert!(operators.contains(&add_paint_slot_id("base_color")));
    assert!(operators.contains(&add_paint_slot_id("displacement")));
}

#[test]
fn collection_names_isolate_one_and_shift_extends() -> TestOutcome {
    use melyth_interface::viewport_chrome::sidebar_view_panels::COLLECTION_ISOLATE_PREFIX;
    use melyth_interface::viewport_chrome::viewport_sidebar_snapshot::{
        CollectionMark, CollectionRowFacts, CollectionsFacts,
    };

    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Object);
    let row = |id: u64, name: &str| CollectionRowFacts {
        id,
        name: name.to_owned(),
        starts_group: false,
        mark: CollectionMark::HoldsObjects,
        shown: true,
        parent_shown: true,
    };

    snapshot.panels.sidebar.collections =
        Some(CollectionsFacts { local: false, rows: vec![row(4, "Props"), row(5, "Lights")] });

    let mut region = region_with(snapshot, &mut atlas);

    region.toggle_sidebar();
    region.laid_out(&VIEW, &mut atlas);

    let view_tab = target_rect(&region, &SidebarTab::View.control_id())?;

    click(&mut region, &mut atlas, centre(view_tab));

    let header = target_rect_containing(&region, "VIEW3D_PT_collections")?;

    click(&mut region, &mut atlas, centre(header));
    region.respond(&RegionEvent::Scrolled { point: centre(header), delta_x_points: 0.0, delta_y_points: -2000.0 });
    region.laid_out(&VIEW, &mut atlas);

    let mut press_member = |member: u64, modifiers: KeyModifiers| -> Result<Vec<SettingChange>, String> {
        let target = centre(target_rect_containing(&region, &format!("{COLLECTION_ISOLATE_PREFIX}{member}"))?);

        region.respond(&RegionEvent::PointerMoved { point: target, modifiers });

        let mut commands = region.respond(&press_with(target, modifiers)).commands;

        commands.extend(region.respond(&release(target)).commands);
        region.laid_out(&VIEW, &mut atlas);

        Ok(setting_changes(&commands))
    };
    let single = press_member(4, KeyModifiers::default())?;
    let extended = press_member(5, KeyModifiers { shift: true, ..KeyModifiers::default() })?;

    assert_eq!(
        single.iter().map(|change| change.value.clone()).collect::<Vec<_>>(),
        vec![ShownValue::Choice("exclusive".to_owned())]
    );
    assert_eq!(extended.iter().map(|change| change.value.clone()).collect::<Vec<_>>(), vec![flag(true)]);

    Ok(())
}

fn icon_mark_at(
    region: &mut ViewportPopoverRegion,
    view: &RegionView,
    atlas: &mut GlyphAtlas,
    path: &str,
) -> Result<(String, Rgba), String> {
    let laid = region.laid_out(view, atlas);
    let rect = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == path)
        .map(|target| target.rect)
        .ok_or_else(|| format!("no popover target {path}"))?;

    laid.draw
        .items
        .iter()
        .find_map(|drawn| match drawn {
            DrawItem::Icon(mark) if rect.contains(centre(mark.rect)) => Some((mark.icon.clone(), mark.tint)),
            _ => None,
        })
        .ok_or_else(|| format!("no icon drawn in {path}"))
}

#[test]
fn object_type_rows_draw_the_eye_and_the_arrow_of_their_own_state() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = panels_snapshot(ChromeMode::Object);

    snapshot.panels.object_types = vec![
        ObjectTypeFacts {
            index: 0,
            reference_name: "mesh".to_owned(),
            title: "Mesh".to_owned(),
            type_icon: "OUTLINER_OB_MESH".to_owned(),
            arrives: None,
            shown: true,
            selectable: true,
        },
        ObjectTypeFacts {
            index: 12,
            reference_name: "light".to_owned(),
            title: "Light".to_owned(),
            type_icon: "OUTLINER_OB_LIGHT".to_owned(),
            arrives: None,
            shown: true,
            selectable: false,
        },
        ObjectTypeFacts {
            index: 14,
            reference_name: "camera".to_owned(),
            title: "Camera".to_owned(),
            type_icon: "OUTLINER_OB_CAMERA".to_owned(),
            arrives: None,
            shown: false,
            selectable: false,
        },
    ];

    let (mut region, view) = popover_with(ViewportPopup::ObjectTypes, snapshot, &mut atlas);
    let shown_mesh = icon_mark_at(&mut region, &view, &mut atlas, "view.show_object_viewport_mesh")?;
    let select_mesh = icon_mark_at(&mut region, &view, &mut atlas, "view.show_object_select_mesh")?;
    let shown_camera = icon_mark_at(&mut region, &view, &mut atlas, "view.show_object_viewport_camera")?;
    let select_light = icon_mark_at(&mut region, &view, &mut atlas, "view.show_object_select_light")?;
    let select_camera = icon_mark_at(&mut region, &view, &mut atlas, "view.show_object_select_camera")?;

    assert_eq!(shown_mesh.0, "HIDE_OFF");
    assert_eq!(select_mesh.0, "RESTRICT_SELECT_OFF");
    assert_eq!(shown_camera.0, "HIDE_ON");
    assert_eq!(select_light.0, "RESTRICT_SELECT_ON");
    assert_eq!(select_camera.0, "RESTRICT_SELECT_ON");
    assert_ne!(select_camera.1, select_light.1, "the arrow of a hidden type is not dimmed");

    let hidden = setting_changes(&popover_click(
        &mut region,
        &view,
        &mut atlas,
        "view.show_object_viewport_mesh",
        KeyModifiers::default(),
    )?);
    let unselectable = setting_changes(&popover_click(
        &mut region,
        &view,
        &mut atlas,
        "view.show_object_select_camera",
        KeyModifiers::default(),
    )?);

    assert_eq!(hidden, vec![SettingChange::new("view.show_object_viewport_mesh", flag(false))]);
    assert_eq!(unselectable.len(), 1, "a hidden type's arrow is still clickable");

    Ok(())
}

#[test]
fn the_sidebar_region_is_the_reference_s_two_hundred_and_eighty_with_a_one_unit_tab_strip() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);

    open_sidebar_by_its_opener(&mut region, &mut atlas)?;

    let view_tab = target_rect(&region, &SidebarTab::View.control_id())?;

    click(&mut region, &mut atlas, centre(view_tab));

    let tab = target_rect(&region, &SidebarTab::View.control_id())?;
    let body_left = target_rect_containing(&region, "view.lens")?.x;

    assert_eq!(tab.width, 20.0, "the category tab strip is one widget unit wide");
    assert_eq!(tab.max_x(), VIEW.width_points, "the tab strip sits on the region's right edge");
    assert!(
        body_left >= VIEW.width_points - 280.0,
        "the sidebar body and its tab strip together are the reference's 280 pt region"
    );

    Ok(())
}

#[test]
fn the_active_tool_panel_names_its_tool_once_behind_the_reference_s_icon_spacing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(panels_snapshot(ChromeMode::Object), &mut atlas);

    open_sidebar_by_its_opener(&mut region, &mut atlas)?;

    let tool_tab = target_rect(&region, &SidebarTab::Tool.control_id())?;

    click(&mut region, &mut atlas, centre(tool_tab));

    let texts = texts_of(&mut region, &mut atlas);
    let headers = texts.iter().filter(|text| text.as_str() == "Active Tool").count();
    let named = texts.iter().filter(|text| text.as_str() == "    Select Box").count();

    assert_eq!(headers, 1, "the captured table never adds a second Active Tool panel");
    assert_eq!(named, 1, "the tool's name carries the reference's four-space icon spacing");

    Ok(())
}
