use std::collections::HashSet;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::panel_row::{PanelRow, RegionLayout};
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::last_operation_fields::{tool_header_fields_of, tool_header_kinds};
use melyth_interface::viewport_chrome::setting_path::{SettingChange, SettingOwner};
use melyth_interface::viewport_chrome::tool_header_layout::{
    tool_header_orientation_options, tool_header_path, tool_header_popup_layout,
};
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_popup_kind::ViewportPopup;
use melyth_interface::viewport_chrome::viewport_popup_kind::{TOOL_HEADER_PANEL_ID, TOOL_HEADER_POPUP};
use melyth_interface::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;
use melyth_interface_draw::layout_tree::{CurvePoints, PropertyControl};
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1600.0, height_points: 800.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn header_snapshot(mode: ChromeMode, kinds: &[&str]) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(mode, Some(ChromeObjectKind::Mesh));

    snapshot.active_tool = Some("Tool".to_owned());
    snapshot.panels.tool_header.kinds = kinds.iter().map(|kind| (*kind).to_owned()).collect();

    snapshot
}

fn body_paths(layout: &RegionLayout) -> Vec<String> {
    fn collect(node: &PanelRow, paths: &mut Vec<String>) {
        match node {
            PanelRow::Row { children, .. } | PanelRow::Column { children, .. } => {
                for child in children {
                    collect(child, paths);
                }
            }
            _ => paths.extend(node.property_path().map(str::to_owned)),
        }
    }

    let mut paths = Vec::new();

    for panel in &layout.panels {
        for node in &panel.body {
            collect(node, &mut paths);
        }
    }

    paths
}

fn click(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, point: RegionPoint) -> Vec<RegionCommand> {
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

fn setting_changes(commands: &[RegionCommand]) -> Vec<SettingChange> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => match operation.chrome_command() {
                Some(ChromeCommand::ChangeSetting { change }) => Some(change),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

#[test]
fn every_tool_header_kind_parses_with_unique_keys() {
    let kinds: Vec<&str> = tool_header_kinds().collect();

    assert_eq!(kinds.len(), 49);
    for kind in kinds {
        let fields = tool_header_fields_of(kind).unwrap_or_default();
        let keys: HashSet<&str> = fields.iter().map(|field| field.key).collect();

        assert!(!fields.is_empty(), "{kind} has no rows");
        assert_eq!(keys.len(), fields.len(), "{kind} repeats a key");
    }

    assert_eq!(SettingOwner::parse("header.edit_mesh.bevelSegments"), SettingOwner::Header);
    assert_eq!(SettingOwner::parse("header.scene.curve_paint.corner_angle_radians@degrees"), SettingOwner::Header);
}

#[test]
fn bevel_header_popup_follows_its_conditions() {
    let mut snapshot = header_snapshot(ChromeMode::Edit, &["edit_mesh.bevel", "drag"]);
    let shown = body_paths(&tool_header_popup_layout(&snapshot));

    assert!(shown.contains(&tool_header_path("edit_mesh.bevelSegments")));
    assert!(shown.contains(&tool_header_path("drag")));
    assert!(!shown.contains(&tool_header_path("edit_mesh.bevelSpread")));
    snapshot.panels.values.insert(tool_header_path("edit_mesh.bevelMiterInner"), ShownValue::Choice("arc".to_owned()));

    let with_arc = body_paths(&tool_header_popup_layout(&snapshot));

    assert!(with_arc.contains(&tool_header_path("edit_mesh.bevelSpread")));
    assert_eq!(ViewportPopup::Table(TOOL_HEADER_POPUP).popup_id(), TOOL_HEADER_PANEL_ID);
}

#[test]
fn hair_curve_rows_switch_on_the_editing_flag() {
    let mut snapshot = header_snapshot(ChromeMode::Edit, &["edit_curve.curve_pen"]);

    snapshot.panels.values.insert(tool_header_path("editing_hair_curves"), ShownValue::Flag(false));

    let curves = body_paths(&tool_header_popup_layout(&snapshot));

    snapshot.panels.values.insert(tool_header_path("editing_hair_curves"), ShownValue::Flag(true));

    let hair = body_paths(&tool_header_popup_layout(&snapshot));

    assert!(curves.contains(&tool_header_path("edit_curve.penClosesSpline")));
    assert!(!curves.contains(&tool_header_path("edit_curve.curvesPenSize")));
    assert!(hair.contains(&tool_header_path("edit_curve.curvesPenSize")));
}

#[test]
fn select_mode_buttons_choose_the_mode_in_the_header() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = header_snapshot(ChromeMode::Object, &["select.select_box"]);

    snapshot.panels.values.insert(tool_header_path("select_mode"), ShownValue::Choice("set".to_owned()));

    let mut region = ViewportChromeRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, &mut atlas);

    let subtract = region
        .targets()
        .iter()
        .find(|target| {
            target.control_id
                == SettingChange::new(&tool_header_path("select_mode"), ShownValue::Choice("subtract".to_owned()))
                    .widget_name()
        })
        .map(|target| target.rect)
        .ok_or("no subtract button")?;
    let point = RegionPoint { x: subtract.x + 0.5 * subtract.width, y: subtract.y + 0.5 * subtract.height };
    let changes = setting_changes(&click(&mut region, &mut atlas, point));

    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].path, tool_header_path("select_mode"));
    assert_eq!(changes[0].value, ShownValue::Choice("subtract".to_owned()));

    Ok(())
}

#[test]
fn knife_toggles_flip_and_choices_open_the_tool_popup() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let snapshot = header_snapshot(ChromeMode::Edit, &["edit_mesh.knife"]);
    let mut region = ViewportChromeRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, &mut atlas);

    let xray_id = SettingChange::new(&tool_header_path("edit_mesh.knifeXray"), ShownValue::Flag(false)).widget_name();
    let xray = region
        .targets()
        .iter()
        .find(|target| target.control_id == xray_id)
        .map(|target| target.rect)
        .ok_or("no x-ray")?;
    let changes = setting_changes(&click(
        &mut region,
        &mut atlas,
        RegionPoint { x: xray.x + 0.5 * xray.width, y: xray.y + 0.5 * xray.height },
    ));

    assert_eq!(changes.first().map(|change| change.value.clone()), Some(ShownValue::Flag(false)));

    let measurements = region
        .targets()
        .iter()
        .find(|target| {
            target.control_id
                == ChromeCommand::OpenMenu {
                    menu: ChromeMenu::Popover(ViewportPopup::Table(TOOL_HEADER_POPUP)),
                    options: Vec::new(),
                    opener: Some("edit_mesh.knifeMeasurements".to_owned()),
                }
                .operator_id()
        })
        .map(|target| target.rect)
        .ok_or("no measurements")?;
    let commands = click(
        &mut region,
        &mut atlas,
        RegionPoint { x: measurements.x + 0.5 * measurements.width, y: measurements.y + 0.5 * measurements.height },
    );

    assert!(commands.iter().any(|command| matches!(
        command,
        RegionCommand::OpenHostedPopover { popover: HostedPopoverOpening::Viewport(popup), .. }
            if popup.popup_id() == TOOL_HEADER_PANEL_ID
    )));

    Ok(())
}

#[test]
fn live_brush_rows_and_orientations_reach_the_popup() {
    let mut snapshot = header_snapshot(ChromeMode::Sculpt, &["sculpt.brush"]);

    snapshot.panels.tool_header.live_rows.push(LiveHeaderRow {
        enabled: true,
        label: "Size".to_owned(),
        path: "scene.tool_settings.sculpt.unified_paint_settings.size".to_owned(),
        control: PropertyControl::Number {
            minimum: 1.0,
            maximum: 5000.0,
            step: 1.0,
            precision: 0,
            unit: Some("px".to_owned()),
            soft_range: None,
        },
        icon: None,
    });

    let paths = body_paths(&tool_header_popup_layout(&snapshot));
    let options = tool_header_orientation_options(&["Mine".to_owned()]);

    assert_eq!(paths.first().map(String::as_str), Some("scene.tool_settings.sculpt.unified_paint_settings.size"));
    assert_eq!(options.first().map(|option| option.identifier.as_str()), Some("default"));
    assert_eq!(options.last().map(|option| option.identifier.as_str()), Some("custom:Mine"));
}

#[test]
fn custom_bevel_profile_shows_the_curve_and_routes_its_drags() -> TestOutcome {
    use melyth_interface::viewport_chrome::bevel_profile::{
        CUSTOM_PROFILE_TYPE, ProfileCurveFacts, TOOL_PROFILE_CONTROL_ID,
    };
    use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};

    let mut snapshot = header_snapshot(ChromeMode::Edit, &["edit_mesh.bevel"]);

    snapshot.panels.tool_header.bevel_profile = Some(ProfileCurveFacts {
        curve: CurvePoints {
            points: vec![[0.0, 1.0], [1.0, 0.0]],
            selected: vec![false, true],
            ..CurvePoints::default()
        },
        view: [0.0, 0.0, 1.0, 1.0],
    });

    let has_curve = |layout: &RegionLayout| {
        layout.panels.iter().flat_map(|panel| panel.body.iter()).any(
            |node| matches!(node, PanelRow::CurveMapping { control_id, .. } if control_id == TOOL_PROFILE_CONTROL_ID),
        )
    };

    assert!(!has_curve(&tool_header_popup_layout(&snapshot)));
    snapshot
        .panels
        .values
        .insert(tool_header_path("edit_mesh.bevelProfileType"), ShownValue::Choice(CUSTOM_PROFILE_TYPE.to_owned()));
    assert!(has_curve(&tool_header_popup_layout(&snapshot)));

    let drag = AreaDrag {
        control_id: TOOL_PROFILE_CONTROL_ID.to_owned(),
        step: AreaDragStep::Press,
        x: 10.0,
        y: 20.0,
        from_x: 10.0,
        from_y: 20.0,
        width_points: 100.0,
        height_points: 100.0,
        gesture: 3,
    };
    let typed = PressedOperation::AreaDrag(drag.clone()).chrome_command();

    assert!(matches!(
        &typed,
        Some(ChromeCommand::EditProfile { drag: found, adjusts_last_operation: false }) if *found == drag
    ));
    assert_eq!(typed.map(|command| command.operator_id()), Some(drag.operator_id()));

    Ok(())
}
