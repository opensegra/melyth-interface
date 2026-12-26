use std::collections::BTreeMap;
use std::collections::HashMap;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::{ListContent, PropertiesContent};
use melyth_interface::region::interface_region::InterfaceRegion;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REVISION: u64 = 7;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn object_content() -> PropertiesContent {
    let root = "objects[\"Cube\"]".to_owned();
    let data_root = format!("{root}.data");

    PropertiesContent {
        states: PanelStateContext::of_recorded("object=mesh", &[], &["engine=eevee"], None),
        tables: vec![("data".to_owned(), "data.mesh".to_owned()), ("tool".to_owned(), "tool.object".to_owned())].into(),
        owner_roots: vec![
            ("Object".to_owned(), root.clone()),
            ("ObjectDisplay".to_owned(), format!("{root}.display")),
            ("Mesh".to_owned(), data_root.clone()),
        ],
        data_block_names: vec![("data".to_owned(), format!("{data_root}.name"))],
        lists: BTreeMap::from([(
            "material_slots".to_owned(),
            ListContent {
                rows: vec!["Material".to_owned()],
                active: Some(0),
                arrival: None,
                checks: Vec::new(),
                icons: Vec::new(),
            },
        )]),
        ..PropertiesContent::default()
    }
}

fn shown_object_panels(atlas: &mut GlyphAtlas) -> PropertiesEditor {
    let mut editor = PropertiesEditor::new(360.0, 900.0);

    editor.set_content(object_content());
    editor.show_tab("object");

    if let Some(region) = editor.active_panels_mut() {
        if region.needs_values(REVISION) {
            region.adopt_values(REVISION, HashMap::new());
        }

        region.laid_out(atlas);
    }

    editor
}

fn grip_rects(region: &InterfaceRegion) -> Vec<(String, PointRect)> {
    region
        .targets()
        .iter()
        .filter_map(|target| match &target.action {
            HitAction::DragArea { control_id } => Some((control_id.clone(), target.rect)),
            _ => None,
        })
        .collect()
}

fn drag(region: &mut InterfaceRegion, from: RegionPoint, to: RegionPoint) {
    region.respond(&RegionEvent::PointerPressed {
        point: from,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    for step in 1..=8_u32 {
        let share = step as f32 / 8.0;
        let point = RegionPoint { x: from.x, y: from.y + (to.y - from.y) * share };

        region.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
    }

    region.respond(&RegionEvent::PointerReleased {
        point: to,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
}

fn drag_through_editor(editor: &mut PropertiesEditor, from: RegionPoint, to: RegionPoint) {
    editor.respond(&RegionEvent::PointerPressed {
        point: from,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });

    for step in 1..=8_u32 {
        let share = step as f32 / 8.0;
        let point = RegionPoint { x: from.x, y: from.y + (to.y - from.y) * share };

        editor.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });
    }

    editor.respond(&RegionEvent::PointerReleased {
        point: to,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
}

#[test]
fn an_order_restored_before_a_tab_is_shown_arranges_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = PropertiesEditor::new(360.0, 900.0);

    editor.restore_panel_order(vec!["OBJECT_PT_relations".to_owned(), "OBJECT_PT_transform".to_owned()]);
    editor.set_content(object_content());
    editor.show_tab("object");

    let shown: Vec<String> = {
        let Some(region) = editor.active_panels_mut() else { return Ok(()) };

        if region.needs_values(REVISION) {
            region.adopt_values(REVISION, HashMap::new());
        }

        region.laid_out(&mut atlas);

        grip_rects(region).into_iter().map(|(id, _)| id).collect()
    };

    assert_eq!(shown.first().map(String::as_str), Some("OBJECT_PT_relations"), "order now {shown:?}");

    Ok(())
}

#[test]
fn a_panel_dragged_through_the_editor_leads() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = shown_object_panels(&mut atlas);
    let content = editor.content_frame();
    let headers = {
        let Some(region) = editor.active_panels_mut() else { return Ok(()) };

        grip_rects(region)
    };

    assert!(headers.len() >= 2, "the object tab shows reorder grips: {headers:?}");

    let (second_id, second) = headers[1].clone();
    let (_, first) = headers[0].clone();
    let from =
        RegionPoint { x: content.x + second.x + 0.5 * second.width, y: content.y + second.y + 0.5 * second.height };
    let to = RegionPoint { x: from.x, y: content.y + first.y };

    drag_through_editor(&mut editor, from, to);

    let after: Vec<String> = {
        let Some(region) = editor.active_panels_mut() else { return Ok(()) };

        region.laid_out(&mut atlas);

        grip_rects(region).into_iter().map(|(id, _)| id).collect()
    };

    assert_eq!(after.first(), Some(&second_id), "dragged through the editor, order now {after:?}");

    Ok(())
}

#[test]
fn a_panel_dragged_above_the_first_one_leads() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = shown_object_panels(&mut atlas);
    let Some(region) = editor.active_panels_mut() else { return Ok(()) };

    let headers = grip_rects(region);

    assert!(headers.len() >= 2, "the object tab shows reorder grips: {headers:?}");

    let (second_id, second) = headers[1].clone();
    let (first_id, first) = headers[0].clone();
    let from = RegionPoint { x: second.x + 0.5 * second.width, y: second.y + 0.5 * second.height };
    let to = RegionPoint { x: from.x, y: first.y };

    drag(region, from, to);
    region.laid_out(&mut atlas);

    let after: Vec<String> = grip_rects(region).into_iter().map(|(id, _)| id).collect();

    assert_eq!(after.first(), Some(&second_id), "dragged {second_id} above {first_id}, order now {after:?}");

    Ok(())
}
