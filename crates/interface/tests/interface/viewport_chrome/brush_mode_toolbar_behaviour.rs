use melyth_action_values::operator_connection::OperatorId;
use melyth_engine_session::tool_mode_facts::ToolModeFacts;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::WidgetKind;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::chrome_panels::ChromeRegionsShown;
use melyth_interface::viewport_chrome::melyth_tool_tables::tool_groups_of;
use melyth_interface::viewport_chrome::setting_path::SettingChange;
use melyth_interface::viewport_chrome::tool_slots::ToolEntry;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportActiveObject;
use melyth_interface::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::SoftRange;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1800.0, height_points: 900.0, scroll_y_points: 0.0 };
const SCULPT_SETTINGS: &str = "scene.tool_settings.sculpt";
const IMAGE_SETTINGS: &str = "scene.tool_settings.image_paint";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn every_entry(mode: ChromeMode) -> Vec<ToolEntry> {
    entries_with(mode, ToolModeFacts::default())
}

fn entries_with(mode: ChromeMode, facts: ToolModeFacts) -> Vec<ToolEntry> {
    tool_groups_of(mode, Some(ChromeObjectKind::Mesh), facts)
        .into_iter()
        .flat_map(|group| group.slots)
        .flat_map(|slot| slot.members)
        .collect()
}

fn titles_of(mode: ChromeMode) -> Vec<String> {
    every_entry(mode).into_iter().map(|entry| entry.title).collect()
}

fn number_row(label: &str, path: String, unit: Option<&str>) -> LiveHeaderRow {
    LiveHeaderRow {
        enabled: true,
        label: label.to_owned(),
        path,
        control: PropertyControl::Number {
            minimum: 1.0,
            maximum: 5000.0,
            step: 1.0,
            precision: 0,
            unit: unit.map(str::to_owned),
            soft_range: Some(SoftRange { minimum: 1.0, maximum: 500.0 }),
        },
        icon: None,
    }
}

fn pressure_row(path: String) -> LiveHeaderRow {
    LiveHeaderRow {
        enabled: true,
        label: String::new(),
        path,
        control: PropertyControl::Toggle,
        icon: Some("STYLUS_PRESSURE".to_owned()),
    }
}

fn direction_option(identifier: &str, label: &str, icon: &str) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: Some(icon.to_owned()),
        tooltip: None,
        arrives: None,
    }
}

fn brush_snapshot(mode: ChromeMode, settings: &str, active_tool: &str) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(mode, Some(ChromeObjectKind::Mesh));
    let header = &mut snapshot.panels.tool_header;
    let size_path = format!("{settings}.unified_paint_settings.size");
    let strength_path = format!("{settings}.brush.strength");

    snapshot.active_tool = Some(active_tool.to_owned());
    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });
    header.brush_name = Some("Draw".to_owned());
    header.live_rows = vec![
        number_row("Size", size_path.clone(), Some("px")),
        pressure_row(format!("{settings}.brush.use_pressure_size")),
        LiveHeaderRow {
            enabled: true,
            label: "Strength".to_owned(),
            path: strength_path.clone(),
            control: PropertyControl::Slider { minimum: 0.0, maximum: 1.0, precision: 3, unit: None },
            icon: None,
        },
    ];
    snapshot.panels.values.insert(size_path, ShownValue::Whole(100));
    snapshot.panels.values.insert(strength_path, ShownValue::Real(0.5));

    snapshot
}

fn sculpt_snapshot(active_tool: &str) -> ViewportChromeSnapshot {
    let mut snapshot = brush_snapshot(ChromeMode::Sculpt, SCULPT_SETTINGS, active_tool);
    let direction_path = format!("{SCULPT_SETTINGS}.brush.direction");

    snapshot.panels.tool_header.kinds = vec!["sculpt.brush".to_owned()];
    snapshot.panels.tool_header.dynamic_topology = Some(false);
    snapshot.panels.tool_header.live_rows.push(LiveHeaderRow {
        enabled: true,
        label: String::new(),
        path: direction_path.clone(),
        control: PropertyControl::Choice {
            options: vec![direction_option("ADD", "Add", "ADD"), direction_option("SUBTRACT", "Subtract", "REMOVE")],
            expanded: true,
        },
        icon: None,
    });
    snapshot.panels.values.insert(direction_path, ShownValue::Choice("ADD".to_owned()));

    snapshot
}

fn laid_out_region(snapshot: ViewportChromeSnapshot, atlas: &mut GlyphAtlas) -> ViewportChromeRegion {
    let mut region = ViewportChromeRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    region
}

fn target_rect(region: &ViewportChromeRegion, control_id: &str) -> Result<PointRect, String> {
    region
        .targets()
        .iter()
        .find(|target| target.control_id == control_id)
        .map(|target| target.rect)
        .ok_or_else(|| format!("no target {control_id}"))
}

fn drawn_texts(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(&VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}

fn click(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, rect: PointRect) -> Vec<RegionCommand> {
    let point = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };
    let modifiers = KeyModifiers::default();
    let mut commands = region.respond(&RegionEvent::PointerMoved { point, modifiers }).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(
        region
            .respond(&RegionEvent::PointerPressed {
                point,
                button: LogicalPointerButton::Primary,
                modifiers,
                clicks: 1,
            })
            .commands,
    );
    region.laid_out(&VIEW, atlas);
    commands.extend(
        region
            .respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers })
            .commands,
    );
    region.laid_out(&VIEW, atlas);

    commands
}

fn operator_ids(commands: &[RegionCommand]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn direction_widget(direction: &str) -> String {
    let path = format!("{SCULPT_SETTINGS}.brush.direction");

    SettingChange::new(&path, ShownValue::Choice(direction.to_owned())).widget_name()
}

#[test]
fn sculpt_and_paint_modes_use_their_own_tool_sets() {
    let sculpt = titles_of(ChromeMode::Sculpt);
    let texture = titles_of(ChromeMode::TexturePaint);
    let weight = titles_of(ChromeMode::WeightPaint);
    let vertex = titles_of(ChromeMode::VertexPaint);

    for object_tool in ["Tweak", "Select Box", "Cursor", "Measure"] {
        for titles in [&sculpt, &texture, &weight, &vertex] {
            assert!(!titles.iter().any(|title| title == object_tool), "{object_tool} leaked into a brush mode");
        }
    }

    assert_eq!(sculpt.first().map(String::as_str), Some("Brush"));
    for expected in ["Paint", "Mask", "Draw Face Sets", "Box Mask", "Polyline Trim", "Mesh Filter", "Mask by Color"] {
        assert!(sculpt.iter().any(|title| title == expected), "sculpt lacks {expected}");
    }

    assert_eq!(
        texture,
        [
            "Brush",
            "Blur",
            "Smear",
            "Clone",
            "Fill",
            "Mask",
            "Annotate",
            "Annotate Line",
            "Annotate Polygon",
            "Annotate Eraser"
        ]
    );
    assert_eq!(&vertex[..4], ["Brush", "Blur", "Average", "Smear"]);
    assert!(weight.iter().any(|title| title == "Sample Vertex Group"));

    let icon_of = |mode: ChromeMode, title: &str| {
        every_entry(mode).into_iter().find(|entry| entry.title == title).map(|entry| entry.icon)
    };

    assert_eq!(icon_of(ChromeMode::Sculpt, "Brush").as_deref(), Some("brush.sculpt"));
    assert_eq!(icon_of(ChromeMode::Sculpt, "Paint").as_deref(), Some("brush.sculpt.paint"));
    assert_eq!(icon_of(ChromeMode::Sculpt, "Mask by Color").as_deref(), Some("ops.sculpt.mask_by_color"));
    assert_eq!(icon_of(ChromeMode::TexturePaint, "Blur").as_deref(), Some("brush.paint_texture.soften"));
    assert_eq!(icon_of(ChromeMode::WeightPaint, "Gradient").as_deref(), Some("ops.paint.weight_gradient"));
}

#[test]
fn only_brush_tools_use_brushes_and_annotation_waits_for_its_arrival() {
    let sculpt = every_entry(ChromeMode::Sculpt);
    let uses = |title: &str| sculpt.iter().find(|entry| entry.title == title).is_some_and(|entry| entry.uses_brushes);

    assert!(uses("Brush") && uses("Draw Face Sets"));
    assert!(!uses("Box Mask") && !uses("Mesh Filter") && !uses("Move"));
    assert!(
        sculpt
            .iter()
            .filter(|entry| entry.title.starts_with("Annotate"))
            .all(|entry| entry.arrives.as_deref() == Some("#158"))
    );
    assert!(!every_entry(ChromeMode::WeightPaint).iter().any(|entry| entry.title == "Gradient" && entry.uses_brushes));
}

#[test]
fn arriving_tools_draw_disabled_without_a_flyout() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let annotate =
        region.targets().iter().find(|target| target.control_id == "tool.Annotate").ok_or("no annotate tool")?;

    assert!(!annotate.enabled);
    assert_eq!(annotate.tooltip.as_deref(), Some("Annotate arrives with #158"));
    assert!(target_rect(&region, "viewport.tool_group.Annotate").is_err());
    assert!(target_rect(&region, "viewport.tool_group.Box Mask").is_ok());
    assert!(target_rect(&region, "tool.Select Box").is_err());

    Ok(())
}

#[test]
fn sculpt_brush_row_follows_the_reference_order() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let texts = drawn_texts(&mut region, &mut atlas);
    let ordered = [
        "wm.call_asset_shelf_popover.view3d_ast_brush_sculpt",
        &format!("{SCULPT_SETTINGS}.unified_paint_settings.size"),
        &format!("{SCULPT_SETTINGS}.brush.strength"),
        &direction_widget("ADD"),
        &direction_widget("SUBTRACT"),
        "menu.VIEW3D_PT_tools_brush_settings_advanced",
        "menu.VIEW3D_PT_tools_brush_texture",
        "menu.VIEW3D_PT_tools_brush_stroke",
        "menu.VIEW3D_PT_tools_brush_falloff",
        "menu.VIEW3D_PT_tools_brush_display",
        "setting:objects[\"Cube\"].data.use_mirror_x",
        "menu.VIEW3D_PT_sculpt_symmetry",
        "sculpt.dynamic_topology_toggle",
        "menu.VIEW3D_PT_sculpt_dyntopo",
        "menu.VIEW3D_PT_sculpt_voxel_remesh",
        "menu.VIEW3D_PT_sculpt_options",
    ];
    let mut previous = f32::MIN;

    for control_id in ordered {
        let rect = target_rect(&region, control_id)?;

        assert!(rect.x > previous, "{control_id} is out of order");
        previous = rect.x;
    }

    for expected in ["Draw", "Size", "100 px", "Strength", "0.500", "Dyntopo"] {
        assert!(texts.iter().any(|text| text == expected), "missing text {expected}");
    }

    assert!(!texts.iter().any(|text| text == "Brush: " || text == "Symmetry"));

    Ok(())
}

#[test]
fn sculpt_row_controls_run_their_actions() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let selector = target_rect(&region, "wm.call_asset_shelf_popover.view3d_ast_brush_sculpt")?;

    assert_eq!(
        operator_ids(&click(&mut region, &mut atlas, selector)),
        ["wm.call_asset_shelf_popover.view3d_ast_brush_sculpt"]
    );

    let dyntopo = target_rect(&region, "sculpt.dynamic_topology_toggle")?;

    assert_eq!(
        operator_ids(&click(&mut region, &mut atlas, dyntopo)),
        [ChromeCommand::ToggleDynamicTopology.operator_id()]
    );

    let subtract = target_rect(&region, &direction_widget("SUBTRACT"))?;
    let changed = click(&mut region, &mut atlas, subtract)
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => match operation.chrome_command() {
                Some(ChromeCommand::ChangeSetting { change }) => Some(change),
                _ => None,
            },
            _ => None,
        })
        .collect::<Vec<_>>();

    assert_eq!(changed.len(), 1);
    assert_eq!(changed[0].path, format!("{SCULPT_SETTINGS}.brush.direction"));
    assert_eq!(changed[0].value, ShownValue::Choice("SUBTRACT".to_owned()));

    Ok(())
}

#[test]
fn non_brush_sculpt_tools_drop_the_brush_selector_and_popovers() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = sculpt_snapshot("Mesh Filter");

    snapshot.panels.tool_header.kinds = vec![OperatorId::SCULPT_MESH_FILTER.idname().to_owned()];

    let region = laid_out_region(snapshot, &mut atlas);

    assert!(target_rect(&region, "wm.call_asset_shelf_popover.view3d_ast_brush_sculpt").is_err());
    assert!(target_rect(&region, "menu.VIEW3D_PT_tools_brush_stroke").is_err());
    assert!(target_rect(&region, "menu.VIEW3D_PT_sculpt_dyntopo").is_ok());

    Ok(())
}

#[test]
fn texture_paint_row_shows_colours_blend_and_its_shelf() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = brush_snapshot(ChromeMode::TexturePaint, IMAGE_SETTINGS, "Brush");
    let colour_path = format!("{IMAGE_SETTINGS}.unified_paint_settings.color");
    let blend_path = format!("{IMAGE_SETTINGS}.brush.blend");

    snapshot.panels.tool_header.live_rows.splice(
        0..0,
        [
            LiveHeaderRow {
                enabled: true,
                label: String::new(),
                path: colour_path.clone(),
                control: PropertyControl::Colour { has_alpha: false },
                icon: None,
            },
            LiveHeaderRow {
                enabled: true,
                label: String::new(),
                path: blend_path.clone(),
                control: PropertyControl::Choice {
                    options: vec![ChoiceOption {
                        identifier: "MIX".to_owned(),
                        label: "Mix".to_owned(),
                        icon: None,
                        tooltip: None,
                        arrives: None,
                    }],
                    expanded: false,
                },
                icon: None,
            },
        ],
    );
    snapshot.panels.values.insert(colour_path.clone(), ShownValue::Reals(vec![1.0, 1.0, 1.0]));
    snapshot.panels.values.insert(blend_path, ShownValue::Choice("MIX".to_owned()));

    let mut region = laid_out_region(snapshot, &mut atlas);
    let texts = drawn_texts(&mut region, &mut atlas);
    let selector = target_rect(&region, "wm.call_asset_shelf_popover.view3d_ast_brush_texture_paint")?;
    let swatch = target_rect(&region, &colour_path)?;

    assert!(selector.max_x() < swatch.x);
    assert!(texts.iter().any(|text| text == "Mix"));
    assert!(target_rect(&region, "menu.VIEW3D_PT_tools_mask_texture").is_ok());
    assert!(target_rect(&region, "setting:objects[\"Cube\"].data.use_mirror_x").is_ok());
    assert!(target_rect(&region, "menu.VIEW3D_PT_tools_imagepaint_symmetry").is_err());
    assert!(
        region.targets().iter().filter(|target| target.control_id.ends_with(".data.use_paint_mask")).count() <= 1,
        "the face mask is the header's, not repeated in the tool settings"
    );
    for first_row_only in ["menu.VIEW3D_PT_slots_projectpaint", "menu.VIEW3D_PT_mask"] {
        let drawn = region.targets().iter().filter(|target| target.control_id == first_row_only).count();

        assert!(drawn <= 1, "{first_row_only} drawn {drawn} times");
    }

    assert_eq!(
        operator_ids(&click(&mut region, &mut atlas, selector)),
        ["wm.call_asset_shelf_popover.view3d_ast_brush_texture_paint"]
    );

    Ok(())
}

#[test]
fn no_mode_draws_an_active_tool_label() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for (mode, tool) in
        [(ChromeMode::Object, "Select Box"), (ChromeMode::Edit, "Select Box"), (ChromeMode::Sculpt, "Box Mask")]
    {
        let mut snapshot = ViewportChromeSnapshot::of_mode(mode, Some(ChromeObjectKind::Mesh));

        snapshot.active_tool = Some(tool.to_owned());

        let mut region = laid_out_region(snapshot, &mut atlas);

        assert!(!drawn_texts(&mut region, &mut atlas).iter().any(|text| text == tool), "{mode:?} draws {tool}");
    }

    Ok(())
}

fn respond_and_lay_out(
    region: &mut ViewportChromeRegion,
    atlas: &mut GlyphAtlas,
    event: RegionEvent,
) -> Vec<RegionCommand> {
    let commands = region.respond(&event).commands;

    region.laid_out(&VIEW, atlas);

    commands
}

fn set_properties(commands: &[RegionCommand]) -> Vec<(String, ShownValue, Option<u64>)> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: shown, gesture } => {
                Some((path.path().to_owned(), shown.clone(), *gesture))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn dragging_the_size_field_changes_it_in_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let size_path = format!("{SCULPT_SETTINGS}.unified_paint_settings.size");
    let rect = target_rect(&region, &size_path)?;
    let modifiers = KeyModifiers::default();
    let start = RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height };
    let moved = RegionPoint { x: start.x + 40.0, y: start.y };

    respond_and_lay_out(&mut region, &mut atlas, RegionEvent::PointerMoved { point: start, modifiers });
    respond_and_lay_out(
        &mut region,
        &mut atlas,
        RegionEvent::PointerPressed { point: start, button: LogicalPointerButton::Primary, modifiers, clicks: 1 },
    );

    let past_threshold = RegionPoint { x: start.x + 5.0, y: start.y };

    respond_and_lay_out(&mut region, &mut atlas, RegionEvent::PointerMoved { point: past_threshold, modifiers });

    let dragged = set_properties(&respond_and_lay_out(
        &mut region,
        &mut atlas,
        RegionEvent::PointerMoved { point: moved, modifiers },
    ));
    let released = respond_and_lay_out(
        &mut region,
        &mut atlas,
        RegionEvent::PointerReleased { point: moved, button: LogicalPointerButton::Primary, modifiers },
    );

    assert_eq!(dragged.len(), 1);
    assert_eq!(dragged[0].0, size_path);
    assert!(matches!(dragged[0].1, ShownValue::Whole(size) if size > 100));
    assert!(dragged[0].2.is_some());
    assert!(!released.iter().any(|command| matches!(command, RegionCommand::StartTextEditing { .. })));

    Ok(())
}

#[test]
fn clicking_the_strength_field_types_a_new_value() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let strength_path = format!("{SCULPT_SETTINGS}.brush.strength");
    let rect = target_rect(&region, &strength_path)?;
    let started = click(&mut region, &mut atlas, rect);

    assert!(started.iter().any(|command| matches!(command, RegionCommand::StartTextEditing { .. })));
    assert!(drawn_texts(&mut region, &mut atlas).iter().any(|text| text == "0.5"));

    respond_and_lay_out(&mut region, &mut atlas, RegionEvent::TextTyped { text: "0.8".to_owned() });

    let committed = respond_and_lay_out(
        &mut region,
        &mut atlas,
        RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() },
    );

    assert_eq!(set_properties(&committed), [(strength_path, ShownValue::Real(0.8), None)]);
    assert!(committed.contains(&RegionCommand::EndTextEditing));

    Ok(())
}

#[test]
fn numeric_tool_header_fields_edit_in_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh));

    snapshot.active_tool = Some("Bevel".to_owned());
    snapshot.panels.tool_header.kinds = vec!["edit_mesh.bevel".to_owned()];

    let mut region = laid_out_region(snapshot, &mut atlas);
    let segments = region
        .targets()
        .iter()
        .find(|target| target.control_id == "header.edit_mesh.bevelSegments")
        .map(|target| (target.rect, target.kind))
        .ok_or("no segments field")?;

    assert_eq!(segments.1, WidgetKind::Number);

    click(&mut region, &mut atlas, segments.0);
    respond_and_lay_out(&mut region, &mut atlas, RegionEvent::TextTyped { text: "4".to_owned() });

    let committed = respond_and_lay_out(
        &mut region,
        &mut atlas,
        RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() },
    );
    let changes: Vec<_> = committed
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => match operation.chrome_command() {
                Some(ChromeCommand::ChangeSetting { change }) => Some(change),
                _ => None,
            },
            _ => None,
        })
        .collect();

    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path, "header.edit_mesh.bevelSegments");
    assert_eq!(changes[0].value, ShownValue::Whole(4));

    Ok(())
}

#[test]
fn a_narrow_tool_settings_row_scrolls_rather_than_dropping_its_controls() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let narrow = RegionView { width_points: 560.0, height_points: 900.0, scroll_y_points: 0.0 };
    let mut region = ViewportChromeRegion::new();

    region.adopt(sculpt_snapshot("Brush"));
    region.laid_out(&narrow, &mut atlas);

    assert!(target_rect(&region, "wm.call_asset_shelf_popover.view3d_ast_brush_sculpt").is_ok());
    assert!(
        target_rect(&region, "menu.VIEW3D_PT_sculpt_options").is_err(),
        "the narrow row already reaches its last control"
    );

    let scrolled = region.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 200.0, y: 40.0 },
        delta_x_points: -5000.0,
        delta_y_points: 0.0,
    });

    region.laid_out(&narrow, &mut atlas);

    assert!(scrolled.redraw);
    assert!(target_rect(&region, "menu.VIEW3D_PT_sculpt_options").is_ok());
    assert!(target_rect(&region, "wm.call_asset_shelf_popover.view3d_ast_brush_sculpt").is_err());

    Ok(())
}

#[test]
fn the_tool_settings_row_builds_its_items_once_for_each_snapshot() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);

    assert_eq!(region.tool_settings_item_builds(), 1, "the row's items are built once for the first layout");

    let dyntopo = target_rect(&region, "sculpt.dynamic_topology_toggle")?;

    click(&mut region, &mut atlas, dyntopo);

    assert_eq!(region.tool_settings_item_builds(), 1, "a click built the row's item list again");

    let mut moved_on = sculpt_snapshot("Brush");

    moved_on.panels.tool_header.dynamic_topology = Some(true);
    region.adopt(moved_on);
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(region.tool_settings_item_builds(), 2, "a changed snapshot left the row showing the old state");

    Ok(())
}

#[test]
fn state_dependent_tools_follow_the_mode_facts() {
    let titles_with = |mode: ChromeMode, facts: ToolModeFacts| -> Vec<(String, Option<String>)> {
        entries_with(mode, facts).into_iter().map(|entry| (entry.title, entry.arrives)).collect()
    };
    let has = |entries: &[(String, Option<String>)], title: &str| entries.iter().any(|(listed, _)| listed == title);
    let arrival_of = |entries: &[(String, Option<String>)], title: &str| {
        entries.iter().find(|(listed, _)| listed == title).and_then(|(_, arrives)| arrives.clone())
    };

    let plain_sculpt = titles_with(ChromeMode::Sculpt, ToolModeFacts::default());
    let dyntopo_sculpt =
        titles_with(ChromeMode::Sculpt, ToolModeFacts { dynamic_topology: true, ..ToolModeFacts::default() });
    let multires_sculpt = titles_with(ChromeMode::Sculpt, ToolModeFacts { multires: true, ..ToolModeFacts::default() });

    assert!(!has(&plain_sculpt, "Density") && !has(&plain_sculpt, "Multires Displacement Eraser"));
    assert!(has(&dyntopo_sculpt, "Density") && arrival_of(&dyntopo_sculpt, "Density").is_none());
    assert!(
        has(&multires_sculpt, "Multires Displacement Eraser") && has(&multires_sculpt, "Multires Displacement Smear")
    );

    let plain_texture = titles_with(ChromeMode::TexturePaint, ToolModeFacts::default());
    let vertex_masked_texture =
        titles_with(ChromeMode::TexturePaint, ToolModeFacts { vertex_mask: true, ..ToolModeFacts::default() });
    let face_masked_texture =
        titles_with(ChromeMode::TexturePaint, ToolModeFacts { face_mask: true, ..ToolModeFacts::default() });
    let vertex_masked_vertex =
        titles_with(ChromeMode::VertexPaint, ToolModeFacts { vertex_mask: true, ..ToolModeFacts::default() });

    assert!(!has(&plain_texture, "Select Box") && !has(&vertex_masked_texture, "Select Box"));
    assert_eq!(arrival_of(&face_masked_texture, "Select Box").as_deref(), Some("#141"));
    assert!(has(&vertex_masked_vertex, "Select Lasso"));

    let posed_weight = titles_with(ChromeMode::WeightPaint, ToolModeFacts { posing: true, ..ToolModeFacts::default() });
    let plain_weight = titles_with(ChromeMode::WeightPaint, ToolModeFacts::default());

    for title in ["Cursor", "Move", "Scale Cage", "Select Box"] {
        assert_eq!(arrival_of(&posed_weight, title).as_deref(), Some("#141"), "{title}");
        assert!(!has(&plain_weight, title), "{title}");
    }
}

#[test]
fn sculpt_brush_tools_are_separate_buttons() {
    let groups = tool_groups_of(ChromeMode::Sculpt, Some(ChromeObjectKind::Mesh), ToolModeFacts::default());
    let first = groups.first().map(|group| group.slots.len());

    assert_eq!(first, Some(4));
    assert!(groups.iter().flat_map(|group| &group.slots).filter(|slot| slot.members.len() > 1).count() >= 5);
}

#[test]
fn disabled_tools_run_nothing_when_clicked() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let annotate = target_rect(&region, "tool.Annotate")?;

    assert!(click(&mut region, &mut atlas, annotate).is_empty());

    Ok(())
}

#[test]
fn the_tool_column_is_the_reference_s_margin_plus_one_icon_column_wide() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let tile = target_rect(&region, "tool.Brush")?;
    let lines = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|draw_item| matches!(draw_item, DrawItem::Line(line) if line.to.x <= 56.0))
        .count();

    assert_eq!(tile.x, 16.0, "the column sits half a toolbar icon in from the area edge");
    assert_eq!(tile.width, 40.0, "a tile fills the reference's 1.25 icon column");
    assert_eq!(tile.max_x(), 56.0, "the region is the reference's margin plus one icon column");
    assert_eq!(tile.height, 35.0, "a tile is 1.75 widget units tall, the column's own scale_y");
    assert_eq!(lines, 0, "the reference parts two tool groups with blank space, never a drawn line");

    Ok(())
}

#[test]
fn the_tiles_of_one_tool_group_are_joined_and_share_their_rounded_ends() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = laid_out_region(sculpt_snapshot("Brush"), &mut atlas);
    let first = target_rect(&region, "tool.Brush")?;
    let tiles: Vec<PointRect> = region
        .targets()
        .iter()
        .filter(|target| target.control_id.starts_with("tool.") && target.rect.width == first.width)
        .map(|target| target.rect)
        .collect();
    let joined = tiles.windows(2).filter(|pair| pair[1].y == pair[0].max_y()).count();
    let tile_boxes = region
        .laid_out(&VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter(|draw_item| {
            matches!(draw_item, DrawItem::RoundBox(round_box)
                if round_box.rect.width == 40.0 && round_box.rect.height == 35.0)
        })
        .count();

    assert!(joined > 0, "tiles inside one group touch, as an aligned column joins them");
    assert_eq!(tile_boxes, 1, "the active tile's own box fills the column, 40 by 35");

    Ok(())
}

#[test]
fn the_curve_extrude_flyout_and_activation_work_at_each_toolbar_width() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Curve));
    let extrude = snapshot
        .tool_groups
        .iter()
        .flat_map(|group| &group.slots)
        .find(|slot| slot.head().is_some_and(|tool| tool.title == "Extrude"))
        .ok_or("curve Extrude slot is missing")?;

    assert_eq!(
        extrude.members.iter().map(|tool| (tool.title.as_str(), tool.icon.as_str())).collect::<Vec<_>>(),
        [("Extrude", "ops.curve.extrude_move"), ("Extrude to Cursor", "ops.curve.extrude_cursor")]
    );

    snapshot.active_tool = Some("Extrude to Cursor".to_owned());

    for width in [56.0, 97.0, 160.0] {
        let mut region = laid_out_region(snapshot.clone(), &mut atlas);

        region.adopt_regions_shown(ChromeRegionsShown {
            toolbar_width_points: Some(width),
            ..ChromeRegionsShown::default()
        });
        region.laid_out(&VIEW, &mut atlas);

        let target = target_rect(&region, "tool.Extrude to Cursor")?;
        let commands = click(&mut region, &mut atlas, target);
        let labelled = drawn_texts(&mut region, &mut atlas).iter().any(|text| text == "Extrude to Cursor");

        assert!(operator_ids(&commands).iter().any(|id| id == "tool.Extrude to Cursor"), "{width}");
        assert_eq!(labelled, width > 120.0, "{width}");

        let corner = target_rect(&region, "viewport.tool_group.Extrude")?;
        let opened = click(&mut region, &mut atlas, corner);
        let (control_id, choices) = opened
            .iter()
            .find_map(|command| match command {
                RegionCommand::OpenOperationMenu { control_id, choices, .. } => Some((control_id, choices)),
                _ => None,
            })
            .ok_or("the curve Extrude flyout did not open")?;
        let cursor = choices
            .iter()
            .find(|choice| choice.option.identifier == "Extrude to Cursor")
            .ok_or("the curve Extrude flyout omitted Extrude to Cursor")?;
        let chosen = region.respond(&RegionEvent::MenuChosen {
            control_id: control_id.clone(),
            choice: MenuChoice::Region(cursor.operation.clone()),
        });

        assert_eq!(cursor.option.icon.as_deref(), Some("ops.curve.extrude_cursor"));
        assert_eq!(operator_ids(&chosen.commands), ["tool.Extrude to Cursor"]);
    }

    Ok(())
}
