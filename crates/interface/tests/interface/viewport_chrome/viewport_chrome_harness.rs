use std::collections::HashMap;

use melyth_action_values::engine::render_engine::RenderEngine;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::panels::template_widgets::with_active_tool_texts;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::region::tab_layout::{panels_of_tabs, region_layout_of};
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, SIDEBAR_TOGGLE_ID};
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::chrome_panels::SIDEBAR_REGION_NAME;
use melyth_interface::viewport_chrome::setting_path::SettingChange;
use melyth_interface::viewport_chrome::sidebar_panels::SIDEBAR_TOOL_TABLE;
use melyth_interface::viewport_chrome::sidebar_table_layouts::insert_sidebar_table_layouts;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::{ObjectTypeFacts, ViewportActiveObject, object_path};
use melyth_interface::viewport_chrome::viewport_poll_reads::viewport_poll_reads;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

pub const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
pub const VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 800.0, scroll_y_points: 0.0 };

pub type TestOutcome = Result<(), Box<dyn std::error::Error>>;

pub fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

pub fn flag(on: bool) -> ShownValue {
    ShownValue::Flag(on)
}

pub fn panels_snapshot(mode: ChromeMode) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(mode, Some(ChromeObjectKind::Mesh));
    let values = &mut snapshot.panels.values;

    snapshot.active_tool = Some("Select Box".to_owned());
    for field in [
        "show_floor",
        "show_axis_x",
        "show_axis_y",
        "show_axis_z",
        "show_cursor",
        "show_text",
        "shown",
        "show_extras",
        "show_faces",
    ] {
        values.insert(format!("view.overlays.{field}"), flag(true));
    }

    values.insert("view.overlays.grid_scale".to_owned(), ShownValue::Real(1.0));
    values.insert("tool.use_snap".to_owned(), flag(false));
    values.insert("tool.snap_elements_base".to_owned(), ShownValue::Text("increment".to_owned()));
    values.insert("tool.transform_pivot_point".to_owned(), ShownValue::Choice("MEDIAN_POINT".to_owned()));
    values.insert("tool.transform_orientation".to_owned(), ShownValue::Choice("global".to_owned()));
    values.insert("tool.use_proportional_edit_objects".to_owned(), flag(false));
    values.insert("view.lens".to_owned(), ShownValue::Real(50.0));
    values.insert("view.clip_start".to_owned(), ShownValue::Real(0.01));
    values.insert("view.clip_end".to_owned(), ShownValue::Real(1000.0));
    for (field, start) in [("location", 0.0), ("scale", 1.0)] {
        for element in 0..3 {
            values.insert(format!("{}[{element}]", object_path("Cube", field)), ShownValue::Real(start));
        }
    }

    snapshot.panels.active_object = Some(ViewportActiveObject { name: "Cube".to_owned(), locked: false });
    snapshot.panels.objects = vec!["Cube".to_owned(), "Camera".to_owned()];
    snapshot.panels.object_types = vec![ObjectTypeFacts {
        index: 0,
        reference_name: "mesh".to_owned(),
        title: "Mesh".to_owned(),
        type_icon: "OUTLINER_OB_MESH".to_owned(),
        arrives: None,
        shown: true,
        selectable: true,
    }];
    snapshot.panels.object_types_icon = "VIS_SEL_11".to_owned();

    snapshot
}

pub fn region_with(snapshot: ViewportChromeSnapshot, atlas: &mut GlyphAtlas) -> ViewportChromeRegion {
    let mut region = ViewportChromeRegion::new();
    let mut snapshot = snapshot;
    let mut tool_content = PropertiesContent::default();

    if let Some(entry) = snapshot.active_tool_entry() {
        let (name, icon) = (entry.title.clone(), entry.icon.clone());

        with_active_tool_texts(&mut tool_content, &name, &icon);
    }

    let tool_panels = panels_of_tabs(&[SIDEBAR_TOOL_TABLE], &tool_content);
    let tool_layout =
        region_layout_of(&tool_panels, &HashMap::new(), &HashMap::new(), &snapshot.panels.values, &tool_content.states);

    snapshot.panels.table_layouts.insert(SIDEBAR_TOOL_TABLE.to_owned(), tool_layout);

    let poll_reads = viewport_poll_reads(&snapshot, RenderEngine::default());

    insert_sidebar_table_layouts(&mut snapshot.panels, PropertiesContent::default(), &[], &poll_reads, &mut |_| {
        LiveProperty { value: ShownValue::Missing, control: None, settable: false, arrives: None }
    });
    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    region
}

pub fn target_rect(region: &ViewportChromeRegion, control_id: &str) -> Result<PointRect, String> {
    region
        .targets()
        .iter()
        .find(|target| target.control_id == control_id)
        .map(|target| target.rect)
        .ok_or_else(|| format!("no target {control_id}"))
}

pub fn target_rect_containing(region: &ViewportChromeRegion, fragment: &str) -> Result<PointRect, String> {
    region.targets().iter().find(|target| target.control_id.contains(fragment)).map(|target| target.rect).ok_or_else(
        || {
            let shown: Vec<&str> = region.targets().iter().map(|target| target.control_id.as_str()).collect();

            format!("no target containing {fragment} among {shown:?}")
        },
    )
}

pub fn centre(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

pub fn press_with(point: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 }
}

pub fn release(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

pub fn drag(region: &mut ViewportChromeRegion, start: RegionPoint, distance_points: f32) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press_with(start, KeyModifiers::default())).commands;
    let mut end = start;

    for step in 1..=4 {
        end = RegionPoint { x: start.x + distance_points * step as f32 / 4.0, y: start.y };
        commands.extend(
            region.respond(&RegionEvent::PointerMoved { point: end, modifiers: KeyModifiers::default() }).commands,
        );
    }

    commands.extend(region.respond(&release(end)).commands);

    commands
}

pub fn click(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, point: RegionPoint) -> Vec<RegionCommand> {
    let mut commands =
        region.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(region.respond(&press_with(point, KeyModifiers::default())).commands);
    region.laid_out(&VIEW, atlas);
    commands.extend(region.respond(&release(point)).commands);
    region.laid_out(&VIEW, atlas);

    commands
}

pub fn open_sidebar_by_its_opener(
    region: &mut ViewportChromeRegion,
    atlas: &mut GlyphAtlas,
) -> Result<Vec<RegionCommand>, String> {
    let opener = target_rect(region, SIDEBAR_TOGGLE_ID)?;
    let commands = click(region, atlas, centre(opener));
    let toggles_the_sidebar = commands
        .iter()
        .any(|command| matches!(command, RegionCommand::ToggleRegion { region } if region == SIDEBAR_REGION_NAME));

    if !toggles_the_sidebar {
        return Err(format!("the sidebar opener sent {commands:?}"));
    }

    region.toggle_sidebar();
    region.laid_out(&VIEW, atlas);

    Ok(commands)
}

pub fn setting_changes(commands: &[RegionCommand]) -> Vec<SettingChange> {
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

pub fn texts_of(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(&VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            DrawItem::StyledText(styled) => Some(styled.run.text.clone()),
            _ => None,
        })
        .collect()
}
