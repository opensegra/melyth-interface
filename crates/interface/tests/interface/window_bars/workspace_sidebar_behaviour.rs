use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::window_bars::window_bar_icons::{ADD_WORKSPACE_ICON, WORKSPACE_SIDEBAR_ICONS};
use melyth_interface::window_bars::window_bar_operators::{ADD_WORKSPACE_CONTROL, compose_workspace_activation};
use melyth_interface::window_bars::workspace_operation::WorkspaceOperation;
use melyth_interface::window_bars::workspace_sidebar_region::WorkspaceSidebarRegion;
use melyth_interface::window_bars::workspace_sidebar_snapshot::{
    SidebarWorkspace, WorkspaceSection, WorkspaceSidebarSnapshot,
};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const SIDEBAR_VIEW: RegionView = RegionView { width_points: 220.0, height_points: 600.0, scroll_y_points: 0.0 };
const COMPACT_VIEW: RegionView = RegionView { width_points: 60.0, height_points: 600.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn workspace(id: &str, title: &str, icon: &str, section: WorkspaceSection) -> SidebarWorkspace {
    SidebarWorkspace {
        id: id.to_owned(),
        title: title.to_owned(),
        icon: icon.to_owned(),
        summary: format!("{title} summary"),
        arrives: None,
        section,
    }
}

fn studio_snapshot() -> WorkspaceSidebarSnapshot {
    let mut rig = workspace("rig", "Rig", "figure.stand", WorkspaceSection::Melyth);

    rig.arrives = Some("L16".to_owned());

    WorkspaceSidebarSnapshot {
        workspaces: vec![
            workspace("layout", "Layout", "square.split.2x2", WorkspaceSection::Listed),
            workspace("modeling", "Modeling", "cube", WorkspaceSection::Listed),
            workspace("reference", "Reference", "photo", WorkspaceSection::Melyth),
            rig,
        ]
        .into(),
        shown: "modeling".to_owned(),
        ..WorkspaceSidebarSnapshot::default()
    }
}

fn region_with(
    snapshot: WorkspaceSidebarSnapshot,
    view: &RegionView,
    atlas: &mut GlyphAtlas,
) -> WorkspaceSidebarRegion {
    let mut region = WorkspaceSidebarRegion::new();

    region.adopt(snapshot);
    region.respond(&RegionEvent::Resized {
        width_points: view.width_points,
        height_points: view.height_points,
        pixels_per_point: 2.0,
    });
    region.laid_out(view, atlas);

    region
}

fn target_of(region: &mut WorkspaceSidebarRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<HitTarget> {
    region.laid_out(&SIDEBAR_VIEW, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn press(at: RegionPoint, button: LogicalPointerButton, clicks: u8) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button, modifiers: KeyModifiers::default(), clicks }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn workspace_command(operation: WorkspaceOperation) -> RegionCommand {
    RegionCommand::RunOperator { operation: PressedOperation::Workspace(operation) }
}

fn click(region: &mut WorkspaceSidebarRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press(at, LogicalPointerButton::Primary, 1)).commands;

    region.laid_out(&SIDEBAR_VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);

    commands
}

fn texts_of(region: &mut WorkspaceSidebarRegion, view: &RegionView, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(view, atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn rows_list_both_sections_in_order_and_switch_on_click() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let rows: Vec<String> = region
        .laid_out(&SIDEBAR_VIEW, &mut atlas)
        .hits
        .targets
        .iter()
        .map(|target| target.control_id.clone())
        .filter(|id| id.starts_with("workspace."))
        .collect();

    assert_eq!(rows, ["layout", "modeling", "reference", "rig"].map(compose_workspace_activation).to_vec());

    let texts = texts_of(&mut region, &SIDEBAR_VIEW, &mut atlas);

    for expected in ["Workspaces", "Layout", "Modeling", "Melyth", "Reference", "Rig", "L16"] {
        assert!(texts.iter().any(|text| text == expected), "{expected} missing from {texts:?}");
    }

    let layout = target_of(&mut region, &mut atlas, &compose_workspace_activation("layout")).ok_or("no layout row")?;

    assert_eq!(
        click(&mut region, &mut atlas, centre_of(layout.rect)),
        [workspace_command(WorkspaceOperation::Activate { workspace: "layout".to_owned() })]
    );
    assert_eq!(layout.tooltip.as_deref(), Some("Layout summary"));

    Ok(())
}

#[test]
fn the_shown_workspace_is_highlighted() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let shown = target_of(&mut region, &mut atlas, &compose_workspace_activation("modeling")).ok_or("no row")?;
    let other = target_of(&mut region, &mut atlas, &compose_workspace_activation("layout")).ok_or("no row")?;
    let laid = region.laid_out(&SIDEBAR_VIEW, &mut atlas);
    let filled = |rect: PointRect| {
        laid.draw
            .items
            .iter()
            .any(|draw_item| matches!(draw_item, DrawItem::RoundBox(round_box) if round_box.rect == rect))
    };

    assert!(filled(shown.rect));
    assert!(!filled(other.rect));

    Ok(())
}

#[test]
fn right_click_opens_the_context_menu_and_double_click_renames() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let layout = target_of(&mut region, &mut atlas, &compose_workspace_activation("layout")).ok_or("no row")?;
    let melyth = target_of(&mut region, &mut atlas, &compose_workspace_activation("reference")).ok_or("no row")?;
    let at = centre_of(layout.rect);

    let context = region.respond(&press(at, LogicalPointerButton::Secondary, 1));

    assert_eq!(
        context.commands,
        [workspace_command(WorkspaceOperation::ContextMenu { workspace: "layout".to_owned() })]
    );

    let renamed = region.respond(&press(at, LogicalPointerButton::Primary, 2));

    assert_eq!(renamed.commands, [workspace_command(WorkspaceOperation::Rename { workspace: "layout".to_owned() })]);
    assert!(region.respond(&release(at)).commands.is_empty());

    let built_in = region.respond(&press(centre_of(melyth.rect), LogicalPointerButton::Primary, 2));

    assert!(built_in.commands.is_empty());

    Ok(())
}

#[test]
fn the_add_button_opens_the_add_workspace_menu() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let add = target_of(&mut region, &mut atlas, ADD_WORKSPACE_CONTROL).ok_or("no add button")?;

    assert_eq!(click(&mut region, &mut atlas, centre_of(add.rect)), [workspace_command(WorkspaceOperation::AddMenu)]);
    assert_eq!(add.tooltip.as_deref(), Some("Add Workspace"));
    assert!(add.rect.max_x() <= SIDEBAR_VIEW.width_points);

    Ok(())
}

#[test]
fn a_compact_sidebar_shows_icons_without_titles() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &COMPACT_VIEW, &mut atlas);
    let texts = texts_of(&mut region, &COMPACT_VIEW, &mut atlas);
    let laid = region.laid_out(&COMPACT_VIEW, &mut atlas);
    let icons: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();
    let tooltip = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == compose_workspace_activation("layout"))
        .and_then(|target| target.tooltip.clone());

    assert!(texts.is_empty(), "{texts:?}");
    assert_eq!(icons, [ADD_WORKSPACE_ICON, "square.split.2x2", "cube", "photo", "figure.stand"]);
    assert!(WORKSPACE_SIDEBAR_ICONS.contains(&ADD_WORKSPACE_ICON));
    assert_eq!(tooltip.as_deref(), Some("Layout: Layout summary"));

    Ok(())
}

#[test]
fn a_long_list_scrolls_within_its_content() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let short = RegionView { width_points: 220.0, height_points: 80.0, scroll_y_points: 0.0 };
    let mut snapshot = studio_snapshot();

    for index in 0..20 {
        snapshot.workspaces.push(workspace(&format!("extra{index}"), "Extra", "cube", WorkspaceSection::Listed));
    }

    let mut region = region_with(snapshot, &short, &mut atlas);
    let at = RegionPoint { x: 100.0, y: 40.0 };

    assert!(region.respond(&RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: -60.0 }).redraw);
    assert_eq!(region.scroll_y_points(), 60.0);
    region.respond(&RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: -10_000.0 });

    let furthest = region.scroll_y_points();

    region.laid_out(&short, &mut atlas);
    assert!(furthest > 60.0);
    assert!(!region.respond(&RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: -10.0 }).redraw);
    region.respond(&RegionEvent::Scrolled { point: at, delta_x_points: 0.0, delta_y_points: 10_000.0 });
    assert_eq!(region.scroll_y_points(), 0.0);

    Ok(())
}

#[test]
fn a_workspace_row_carries_the_reference_tab_metrics() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let row = target_of(&mut region, &mut atlas, &compose_workspace_activation("layout")).ok_or("no layout row")?;
    let next = target_of(&mut region, &mut atlas, &compose_workspace_activation("modeling")).ok_or("no next row")?;

    assert_eq!(
        next.rect.y - row.rect.y,
        22.0,
        "the row pitch stays the reference's tab height, int(UI_UNIT_Y * 1.1) = 22, kept when the labels went left \
         aligned (blender/source/blender/editors/interface/templates/interface_template_id.cc:1469) (D-7340)"
    );

    Ok(())
}

#[test]
fn the_add_workspace_control_is_a_unit_wide_and_a_row_tall() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let button = target_of(&mut region, &mut atlas, ADD_WORKSPACE_CONTROL).ok_or("no add control")?;

    assert_eq!(button.rect.width, 20.0, "UI_UNIT_X");
    assert_eq!(button.rect.height, 22.0, "but_height, not a 20 point square");
    assert!(button.enabled, "Melyth's workspace list is always local, so the control is never greyed");

    Ok(())
}

#[test]
fn a_workspace_name_is_left_aligned_in_the_row_label_column() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(studio_snapshot(), &SIDEBAR_VIEW, &mut atlas);
    let row = target_of(&mut region, &mut atlas, &compose_workspace_activation("layout")).ok_or("no layout row")?;
    let runs: Vec<(String, f32, f32)> = region
        .laid_out(&SIDEBAR_VIEW, &mut atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some((run.text.clone(), run.baseline_origin.x, run.size_points)),
            _ => None,
        })
        .collect();
    let (_, name_x, name_size) = runs.iter().find(|(text, _, _)| text == "Layout").ok_or("no name drawn")?.clone();
    let (_, title_x, _) = runs.iter().find(|(text, _, _)| text == "Workspaces").ok_or("no title drawn")?.clone();
    let (_, next_name_x, _) = runs.iter().find(|(text, _, _)| text == "Modeling").ok_or("no second name")?.clone();

    assert_eq!(
        name_size, 11.0,
        "style->widget is 11 point, the size the reference gives a workspace tab at interface_template_id.cc:1472 \
         and :1475"
    );
    assert_eq!(
        row.rect.x, 4.0,
        "the row's pill is inset 4 points, so the icon inside it lands on the same 8 point left edge the section \
         titles use (D-7340)"
    );
    assert_eq!(title_x, 8.0, "the section title's left edge is SIDE_MARGIN_POINTS = 8 points (D-7340)");
    assert_eq!(
        name_x, 32.0,
        "the label is left aligned at 4 + 4 + 16 + 8 = 32 points, not centred. The reference centres its tab text \
         in a pill sized name_width + UI_UNIT_X \
         (blender/source/blender/editors/interface/templates/interface_template_id.cc:1469, :1475-1489); Melyth's \
         sidebar is vertical and its labels are left aligned by the person's decision of 2026-11-29 (D-7340)"
    );
    assert_eq!(
        next_name_x, name_x,
        "every row's label starts in the same 32 point column, which is what left alignment buys over centred text \
         (D-7340)"
    );

    Ok(())
}
