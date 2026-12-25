use melyth_interface::hit_path::menu_choice::MenuChoice;
use std::time::{Duration, Instant};

use melyth_action_values::document::running_work_ids::{JobId, JobKind};
use melyth_action_values::document::scene_data::{NewSceneType, NewViewLayerType};
use melyth_action_values::operator_connection::OperatorId;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_screen_values::screen_geometry::header_metrics::{HEADER_PADDING_Y_POINTS, HEADER_POINTS};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::top_bar::top_bar_operation::TopBarOperation;
use melyth_interface::top_bar::top_bar_operators::{
    ADD_VIEW_LAYER_CONTROL, AI_CONTROL, BACK_TO_PREVIOUS_CONTROL, CHECK_VIEWS_CONTROL, DELETE_SCENE_CONTROL,
    NEW_SCENE_CONTROL, REMOVE_VIEW_LAYER_CONTROL, SCENE_CONTROL, SCENE_NAME_CONTROL, SCENE_NAME_PATH,
    SCENE_PIN_CONTROL, STATISTICS_CONTROL, TOP_BAR_ICONS, VIEW_LAYER_CONTROL,
};
use melyth_interface::top_bar::top_bar_region::TopBarRegion;
use melyth_interface::top_bar::top_bar_snapshot::{ButtonShown, TopBarSnapshot, TopBarWorkspace};
use melyth_interface::window_bars::status_bar_snapshot::RunningJob;
use melyth_interface::window_bars::workspace_operation::WorkspaceOperation;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1400.0, height_points: 26.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn studio_snapshot() -> TopBarSnapshot {
    TopBarSnapshot {
        scenes: vec!["Scene".to_owned(), "Studio".to_owned()],
        active_scene: "Scene".to_owned(),
        view_layers: vec!["ViewLayer".to_owned()],
        active_view_layer: "ViewLayer".to_owned(),
        ..TopBarSnapshot::default()
    }
}

fn region_with(snapshot: TopBarSnapshot, atlas: &mut GlyphAtlas) -> TopBarRegion {
    let mut region = TopBarRegion::new();

    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn press(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: KeyModifiers::default() }
}

fn target_of(region: &mut TopBarRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<HitTarget> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

fn centre_of(target: &HitTarget) -> RegionPoint {
    RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height }
}

fn click(region: &mut TopBarRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Result<Vec<RegionCommand>, String> {
    let target = target_of(region, atlas, control_id).ok_or_else(|| format!("no target {control_id}"))?;
    let at = centre_of(&target);
    let mut commands = region.respond(&press(at)).commands;

    region.laid_out(&REGION_VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);

    Ok(commands)
}

fn run_operator_command(operation: PressedOperation) -> RegionCommand {
    RegionCommand::RunOperator { operation }
}

fn top_bar_command(operation: TopBarOperation) -> RegionCommand {
    RegionCommand::RunOperator { operation: PressedOperation::TopBar(operation) }
}

fn chosen(control_id: &str, operation: TopBarOperation) -> RegionEvent {
    RegionEvent::MenuChosen {
        control_id: control_id.to_owned(),
        choice: MenuChoice::Region(PressedOperation::TopBar(operation)),
    }
}

fn chosen_operations(commands: &[RegionCommand]) -> Vec<PressedOperation> {
    commands
        .iter()
        .flat_map(|command| match command {
            RegionCommand::OpenOperationMenu { choices, .. } => {
                choices.iter().map(|choice| choice.operation.clone()).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}

#[test]
fn the_bar_lists_no_workspaces() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    assert!(
        laid.hits
            .targets
            .iter()
            .all(|target| target.control_id == SCENE_PIN_CONTROL || !target.control_id.starts_with("workspace."))
    );
    assert!(laid.hits.targets.iter().all(|target| target.control_id != "add_workspace"));
    assert!(target_of(&mut region, &mut atlas, BACK_TO_PREVIOUS_CONTROL).is_none());

    Ok(())
}

#[test]
fn scene_selector_opens_a_menu_and_activates_by_name() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);
    let commands = click(&mut region, &mut atlas, SCENE_CONTROL)?;

    let [RegionCommand::OpenOperationMenu { control_id, choices, .. }] = commands.as_slice() else {
        return Err(format!("expected one menu, got {commands:?}").into());
    };

    assert_eq!(control_id, SCENE_CONTROL);

    let names: Vec<&str> = choices.iter().map(|choice| choice.option.identifier.as_str()).collect();
    let activate = |name: &str| TopBarOperation::ActivateScene { name: name.to_owned() };

    assert_eq!(names, ["Scene", "Studio"]);
    assert_eq!(
        chosen_operations(&commands),
        [PressedOperation::TopBar(activate("Scene")), PressedOperation::TopBar(activate("Studio"))]
    );
    assert!(region.needs_paint());

    let reply = region.respond(&chosen(SCENE_CONTROL, activate("Studio")));

    assert_eq!(reply.commands, [top_bar_command(activate("Studio"))]);
    assert!(region.respond(&chosen(SCENE_CONTROL, activate("Scene"))).commands.is_empty());

    Ok(())
}

#[test]
fn view_layer_selector_activates_by_name() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = studio_snapshot();

    snapshot.view_layers.push("Shadows".to_owned());

    let mut region = region_with(snapshot, &mut atlas);
    let commands = click(&mut region, &mut atlas, VIEW_LAYER_CONTROL)?;

    assert_eq!(chosen_operations(&commands).len(), 2);
    assert_eq!(
        region
            .respond(&chosen(VIEW_LAYER_CONTROL, TopBarOperation::ActivateViewLayer { name: "Shadows".to_owned() }))
            .commands,
        [top_bar_command(TopBarOperation::ActivateViewLayer { name: "Shadows".to_owned() })]
    );
    assert_eq!(region.respond(&RegionEvent::MenuDismissed { control_id: VIEW_LAYER_CONTROL.to_owned() }).commands, []);

    Ok(())
}

#[test]
fn new_menus_run_typed_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);

    let full_copy = TopBarOperation::NewScene { kind: NewSceneType::FullCopy };
    let new_scenes = chosen_operations(&click(&mut region, &mut atlas, NEW_SCENE_CONTROL)?);

    assert_eq!(new_scenes.len(), 4);
    assert!(new_scenes.contains(&PressedOperation::TopBar(full_copy.clone())));
    assert_eq!(region.respond(&chosen(NEW_SCENE_CONTROL, full_copy.clone())).commands, [top_bar_command(full_copy)]);

    let blank = TopBarOperation::AddViewLayer { kind: NewViewLayerType::Empty };

    assert_eq!(region.respond(&chosen(ADD_VIEW_LAYER_CONTROL, blank.clone())).commands, [top_bar_command(blank)]);

    Ok(())
}

#[test]
fn delete_buttons_need_a_second_scene_or_layer() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);

    let remove = target_of(&mut region, &mut atlas, REMOVE_VIEW_LAYER_CONTROL).ok_or("no remove")?;

    assert!(!remove.enabled);
    assert!(click(&mut region, &mut atlas, REMOVE_VIEW_LAYER_CONTROL)?.is_empty());
    assert_eq!(click(&mut region, &mut atlas, DELETE_SCENE_CONTROL)?, [top_bar_command(TopBarOperation::DeleteScene)]);

    let mut snapshot = studio_snapshot();

    snapshot.view_layers.push("Shadows".to_owned());
    region.adopt(snapshot);
    assert_eq!(
        click(&mut region, &mut atlas, REMOVE_VIEW_LAYER_CONTROL)?,
        [top_bar_command(TopBarOperation::RemoveViewLayer)]
    );

    Ok(())
}

#[test]
fn a_maximized_area_keeps_the_editor_menus_and_shows_back_to_previous_after_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = studio_snapshot();

    snapshot.area_maximized = true;

    let mut region = region_with(snapshot, &mut atlas);
    let help = target_of(&mut region, &mut atlas, "menu.TOPBAR_MT_help").ok_or("the editor menus stay")?;
    let back = target_of(&mut region, &mut atlas, BACK_TO_PREVIOUS_CONTROL).ok_or("no Back to Previous")?;

    assert!(back.rect.x > help.rect.max_x(), "Back to Previous follows the editor menus and the separator");
    assert!(target_of(&mut region, &mut atlas, FIRST_TAB_CONTROL).is_none(), "the workspace tabs give way");
    assert_eq!(
        click(&mut region, &mut atlas, BACK_TO_PREVIOUS_CONTROL)?,
        [run_operator_command(PressedOperation::of_operator(OperatorId::SCREEN_BACK_TO_PREVIOUS))]
    );

    Ok(())
}

#[test]
fn a_hidden_status_bar_moves_the_report_banner_and_running_job_into_the_top_bar() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);

    assert!(target_of(&mut region, &mut atlas, "job.cancel:7").is_none(), "no job while the status bar shows it");

    let mut snapshot = studio_snapshot();

    snapshot.report_banner = Some("Saved \"rich.blend\"".to_owned());
    snapshot.running_job = Some(RunningJob {
        id: 7,
        title: "Render".to_owned(),
        done: 1,
        total: 2,
        others_running: 0,
        kind: JobKind::Compositing,
        stopping: false,
        shows_render_view: false,
        started: Instant::now(),
    });
    region.adopt(snapshot);

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let texts: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect();
    let scene = target_of(&mut region, &mut atlas, SCENE_CONTROL).ok_or("no scene selector")?;
    let cancel = target_of(&mut region, &mut atlas, "job.cancel:7").ok_or("no cancel button")?;

    assert!(texts.iter().any(|text| text == "Saved \"rich.blend\""), "{texts:?}");
    assert!(texts.iter().any(|text| text == "Render"), "{texts:?}");
    assert!(cancel.rect.max_x() <= scene.rect.x, "the job sits left of the scene template, as draw_right orders it");
    assert_eq!(
        click(&mut region, &mut atlas, "job.cancel:7")?,
        [run_operator_command(PressedOperation::CancelJob { job: JobId(7) })]
    );

    Ok(())
}

#[test]
fn optional_blocks_show_only_when_given() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);

    for control in [STATISTICS_CONTROL, AI_CONTROL, CHECK_VIEWS_CONTROL] {
        assert!(target_of(&mut region, &mut atlas, control).is_none(), "{control} shown");
    }

    let mut snapshot = studio_snapshot();

    snapshot.process_footprint_megabytes = Some(512.25);
    snapshot.ai_clients = Some(2);
    snapshot.check_views = ButtonShown::Enabled;
    region.adopt(snapshot);

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let texts: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.as_str()),
            _ => None,
        })
        .collect();

    assert!(
        texts.contains(&"Process memory 512.2 MiB") || texts.contains(&"Process memory 512.3 MiB"),
        "the top bar button names the process footprint, the quantity the panel's Process section shows: {texts:?}"
    );
    assert!(texts.contains(&"2 AI clients"), "{texts:?}");
    assert_eq!(
        click(&mut region, &mut atlas, CHECK_VIEWS_CONTROL)?,
        [run_operator_command(PressedOperation::TopBar(TopBarOperation::CheckViews))]
    );

    Ok(())
}

#[test]
fn every_icon_is_a_listed_blender_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = studio_snapshot();

    snapshot.ai_clients = Some(0);
    snapshot.check_views = ButtonShown::Disabled;

    let mut region = region_with(snapshot, &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    for draw_item in &laid.draw.items {
        if let DrawItem::Icon(mark) = draw_item {
            assert!(TOP_BAR_ICONS.contains(&mark.icon.as_str()), "{} not listed", mark.icon);
        }
    }

    Ok(())
}

#[test]
fn hover_redraws_only_when_the_hovered_widget_changes() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);

    region.note_painted();

    let scene = target_of(&mut region, &mut atlas, DELETE_SCENE_CONTROL).ok_or("no delete scene")?;
    let at = centre_of(&scene);

    let entered = region.respond(&moved(at));

    assert!(entered.redraw);
    assert_eq!(entered.tooltip.as_deref(), Some("Delete active scene"));
    region.laid_out(&REGION_VIEW, &mut atlas);
    region.note_painted();

    let again = region.respond(&moved(RegionPoint { x: at.x + 1.0, y: at.y }));

    assert!(!again.redraw);
    assert!(!region.needs_paint());
    assert_eq!(region.hovered_tooltip(), Some("Delete active scene"));
    assert!(region.respond(&RegionEvent::PointerLeft).redraw);

    Ok(())
}

#[test]
fn narrow_bar_keeps_widgets_apart() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);
    let narrow = RegionView { width_points: 420.0, ..REGION_VIEW };
    let laid = region.laid_out(&narrow, &mut atlas);
    let targets = &laid.hits.targets;

    for (index, first) in targets.iter().enumerate() {
        assert!(first.rect.x >= 0.0 && first.rect.max_x() <= narrow.width_points, "{} outside", first.control_id);
        for second in &targets[index + 1..] {
            let pinned_in_name =
                [first.control_id.as_str(), second.control_id.as_str()] == [SCENE_NAME_CONTROL, SCENE_PIN_CONTROL];
            if pinned_in_name {
                assert!(
                    first.rect.x <= second.rect.x && second.rect.max_x() <= first.rect.max_x(),
                    "the pin is an extra icon inside the scene name field (interface_widgets.cc:2754-2790)"
                );

                continue;
            }

            let apart = first.rect.max_x() <= second.rect.x || second.rect.max_x() <= first.rect.x;

            assert!(apart, "{} overlaps {}", first.control_id, second.control_id);
        }
    }

    Ok(())
}

fn median_of(mut samples: Vec<Duration>) -> Duration {
    samples.sort();

    samples[samples.len() / 2]
}

#[test]
fn layout_stays_inside_its_time_budget() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = studio_snapshot();

    snapshot.process_footprint_megabytes = Some(812.0);
    snapshot.ai_clients = Some(1);
    snapshot.check_views = ButtonShown::Enabled;

    let mut region = region_with(snapshot, &mut atlas);
    let scene = target_of(&mut region, &mut atlas, SCENE_CONTROL).ok_or("no scene")?;
    let mut layouts = Vec::new();

    for step in 0..200 {
        let x = if step % 2 == 0 { centre_of(&scene).x } else { 2.0 };

        region.respond(&moved(RegionPoint { x, y: 13.0 }));

        let started = Instant::now();

        region.laid_out(&REGION_VIEW, &mut atlas);
        layouts.push(started.elapsed());
    }

    let layout = median_of(layouts);

    assert!(layout < Duration::from_micros(100), "layout took {layout:?}");

    Ok(())
}

#[test]
fn the_bar_insets_four_points_and_parts_its_groups_by_the_reference_s_template_space() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);
    let view_layer = target_of(&mut region, &mut atlas, VIEW_LAYER_CONTROL).ok_or("no view layer")?;
    let remove_layer = target_of(&mut region, &mut atlas, REMOVE_VIEW_LAYER_CONTROL).ok_or("no remove")?;
    let delete_scene = target_of(&mut region, &mut atlas, DELETE_SCENE_CONTROL).ok_or("no delete scene")?;

    assert_eq!(
        REGION_VIEW.width_points - remove_layer.rect.max_x(),
        4.0,
        "the global header insets four points, not eight"
    );
    assert_eq!(
        view_layer.rect.x - delete_scene.rect.max_x(),
        5.0,
        "two groups are parted by the reference's five-point template space"
    );

    Ok(())
}

#[test]
fn the_id_selector_measures_its_name_and_renames_on_return() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = studio_snapshot();

    snapshot.active_scene = "A rather long scene name".to_owned();
    snapshot.scenes = vec![snapshot.active_scene.clone(), "Studio".to_owned()];
    snapshot.active_view_layer = String::new();

    let name_width = atlas.measure_width_points(&snapshot.active_scene, 11.0);
    let scene_name = snapshot.active_scene.clone();
    let mut region = region_with(snapshot, &mut atlas);
    let name = target_of(&mut region, &mut atlas, SCENE_NAME_CONTROL).ok_or("no scene name field")?;
    let browse = target_of(&mut region, &mut atlas, SCENE_CONTROL).ok_or("no browse button")?;
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let name_text_x = laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::Text(run) if run.text == scene_name => Some(run.baseline_origin.x),
        _ => None,
    });
    let icons: Vec<String> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some(mark.icon.clone()),
            _ => None,
        })
        .collect();

    assert_eq!(browse.rect.width, 32.0, "the browse button is 1.6 widget units");
    assert_eq!(
        name.rect.width,
        name_width.trunc() + 15.0 + 20.0,
        "the name field is its truncated text plus three quarters of a unit, and one unit more for the \
         workspace pin of the window's scene (interface_templates.cc:30-50, interface_template_id.cc:1113-1118)"
    );
    assert_eq!(name_text_x, Some(name.rect.x + 8.0), "the name is padded by UI_TEXT_MARGIN_X of a unit");
    assert!(icons.iter().any(|icon| icon == "ADD"), "nothing active shows ADD, not DUPLICATE: {icons:?}");

    let started = region.respond(&press(centre_of(&name)));

    assert_eq!(started.commands, [RegionCommand::StartTextEditing { control_id: SCENE_NAME_CONTROL.to_owned() }]);

    region.respond(&RegionEvent::TextTyped { text: "Set".to_owned() });

    let committed =
        region.respond(&RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(
        committed.commands,
        [
            RegionCommand::SetProperty {
                field: SCENE_NAME_PATH.to_owned().into(),
                value: ShownValue::Text("Set".to_owned()),
                gesture: None
            },
            RegionCommand::EndTextEditing
        ]
    );

    region.respond(&press(centre_of(&name)));
    region.respond(&RegionEvent::TextTyped { text: "Lost".to_owned() });

    let cancelled =
        region.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });

    assert_eq!(cancelled.commands, [RegionCommand::EndTextEditing], "Escape commits nothing");

    Ok(())
}

const WORKSPACE_TITLES: [&str; 11] = [
    "Layout",
    "Modeling",
    "Sculpting",
    "UV Editing",
    "Texture Paint",
    "Shading",
    "Animation",
    "Rendering",
    "Compositing",
    "Geometry Nodes",
    "Scripting",
];
const FIRST_TAB_CONTROL: &str = "workspace.activate:layout";
const MIDDLE_TAB_CONTROL: &str = "workspace.activate:sculpting";
const LAST_TAB_CONTROL: &str = "workspace.activate:scripting";
const WHEEL_STEP_POINTS: f32 = 20.0;
const NARROW_VIEW: RegionView = RegionView { width_points: 900.0, height_points: 26.0, scroll_y_points: 0.0 };

fn workspaces_snapshot() -> TopBarSnapshot {
    TopBarSnapshot {
        workspaces: WORKSPACE_TITLES
            .iter()
            .map(|title| TopBarWorkspace {
                id: title.to_lowercase().replace(' ', "_"),
                title: (*title).to_owned(),
                tooltip: (*title).to_owned(),
                arrives: None,
            })
            .collect(),
        shown_workspace: "layout".to_owned(),
        ..studio_snapshot()
    }
}

fn wheel(at: RegionPoint, by_points: f32) -> RegionEvent {
    RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: -by_points }
}

fn narrow_target_x(region: &mut TopBarRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<f32> {
    let laid = region.laid_out(&NARROW_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect.x)
}

#[test]
fn a_narrow_bar_scrolls_the_workspace_run_and_leaves_the_right_group_where_it_is() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TopBarRegion::new();

    region.adopt(workspaces_snapshot());
    region.laid_out(&NARROW_VIEW, &mut atlas);

    let resting_first_x = narrow_target_x(&mut region, &mut atlas, FIRST_TAB_CONTROL).ok_or("no first tab")?;
    let resting_middle_x = narrow_target_x(&mut region, &mut atlas, MIDDLE_TAB_CONTROL).ok_or("no middle tab")?;
    let resting_scene_x = narrow_target_x(&mut region, &mut atlas, SCENE_CONTROL).ok_or("no scene selector")?;
    let over_run = RegionPoint { x: resting_first_x + 2.0, y: 13.0 };

    assert!(
        narrow_target_x(&mut region, &mut atlas, LAST_TAB_CONTROL).is_none(),
        "eleven tabs do not fit a 900-point bar after the editor menus and beside the scene and view layer group"
    );
    assert!(region.respond(&wheel(over_run, WHEEL_STEP_POINTS)).redraw);

    let scrolled_middle_x = narrow_target_x(&mut region, &mut atlas, MIDDLE_TAB_CONTROL).ok_or("no middle tab")?;

    assert_eq!(scrolled_middle_x, resting_middle_x - WHEEL_STEP_POINTS, "the run slid sideways under the wheel");
    assert_eq!(
        narrow_target_x(&mut region, &mut atlas, SCENE_CONTROL),
        Some(resting_scene_x),
        "the right-hand group is placed from the right edge and does not move"
    );

    region.respond(&wheel(over_run, 4000.0));

    let last_tab_x = narrow_target_x(&mut region, &mut atlas, LAST_TAB_CONTROL).ok_or("no last tab")?;

    assert!(last_tab_x < resting_scene_x, "the last tab is reachable and stays left of the right-hand group");
    assert!(!region.respond(&wheel(over_run, 4000.0)).redraw, "the run clamps at its far end");

    region.respond(&wheel(over_run, -4000.0));

    assert_eq!(narrow_target_x(&mut region, &mut atlas, FIRST_TAB_CONTROL), Some(resting_first_x));
    assert!(!region.respond(&wheel(over_run, -4000.0)).redraw, "the run clamps at its near end");
    assert!(
        !region.respond(&wheel(RegionPoint { x: resting_scene_x + 2.0, y: 13.0 }, WHEEL_STEP_POINTS)).redraw,
        "a wheel over the right-hand group scrolls nothing"
    );

    Ok(())
}

#[test]
fn a_wide_bar_shows_every_workspace_and_scrolls_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TopBarRegion::new();

    region.adopt(workspaces_snapshot());

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let tabs = laid.hits.targets.iter().filter(|target| target.control_id.starts_with("workspace.activate:")).count();

    assert_eq!(tabs, WORKSPACE_TITLES.len());
    assert!(!region.respond(&wheel(RegionPoint { x: 20.0, y: 13.0 }, WHEEL_STEP_POINTS)).redraw);

    Ok(())
}

#[test]
fn the_tab_run_ends_in_a_one_unit_add_tab_that_opens_the_add_workspace_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TopBarRegion::new();

    region.adopt(workspaces_snapshot());

    let last = target_of(&mut region, &mut atlas, LAST_TAB_CONTROL).ok_or("no last tab")?;
    let add_control = PressedOperation::Workspace(WorkspaceOperation::AddMenu).control_id();
    let add = target_of(&mut region, &mut atlas, &add_control).ok_or("no add tab after the workspace tabs")?;

    assert!((add.rect.x - last.rect.max_x()).abs() < 0.5, "the add tab follows the last tab: {:?}", add.rect);
    assert!((add.rect.height - last.rect.height).abs() < 0.5, "the add tab is as tall as a tab");
    assert_eq!(
        click(&mut region, &mut atlas, &add_control)?,
        [run_operator_command(PressedOperation::Workspace(WorkspaceOperation::AddMenu))]
    );

    Ok(())
}

#[test]
fn an_id_selector_s_browse_button_draws_the_reference_s_chevron() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let pairs = laid.draw.items.iter().filter(|draw_item| matches!(draw_item, DrawItem::MenuChevron(_))).count();

    assert!(
        laid.draw
            .items
            .iter()
            .all(|draw_item| !matches!(draw_item, DrawItem::Icon(mark) if mark.icon == "DOWNARROW_HLT")),
        "an ID browse button is a Block button with a type icon, which popover_widget_type sends to \
         widget_menubut because it is wider than it is tall (interface_widgets.cc:5489-5503)"
    );
    assert_eq!(
        pairs, 2,
        "widget_menubut draws one ROUNDBOX_TRIA_MENU chevron on each of the Scene and View Layer selectors \
         (interface_widgets.cc:4171-4173, gpu_shader_2D_widget_base.bsl.hh:169-178)"
    );

    Ok(())
}

#[test]
fn the_top_bar_is_as_tall_as_the_reference_s_global_header_area() {
    let region = TopBarRegion::new();
    let roots = reference_scale_roots();

    assert_eq!(
        region.preferred_height_points(),
        roots.widget_unit_points() + HEADER_PADDING_Y_POINTS,
        "screen_global_topbar_area_refresh sizes the area by screen_global_header_size, which is \
         ED_area_headersize: U.widget_unit + int(UI_SCALE_FAC * HEADER_PADDING_Y) \
         (blender/source/blender/editors/screen/screen_edit.cc:1271-1278, \
         blender/source/blender/editors/screen/area.cc:4031-4035)"
    );
    assert_eq!(region.preferred_height_points(), HEADER_POINTS, "a global header is an ordinary header's height");
}
