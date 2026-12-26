use std::collections::{BTreeMap, BTreeSet, HashMap};

use melyth_actions::mask::mask_action::{MaskAction, MaskPropertyOwner};
use melyth_actions::operator_ids::Action;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::image_editor::image_area_settings::{ImageAreaSettings, SidebarTab};
use melyth_interface::image_editor::image_editor_controls::{
    DISPLAY_ASPECT_X, DISPLAY_ASPECT_Y, IMAGE_FILEPATH, IMAGE_PACK_TOGGLE, IMAGE_RELOAD, IMAGE_SAVE, IMAGE_SOURCE,
    MASK_FRAME_START, MASK_LAYER_INVERT, MODE_MENU, SHOW_PIXEL_COORDINATES, SHOW_REPEAT, SIDEBAR_TAB, UV_CURSOR_X,
    UV_CURSOR_Y,
};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_shown::ImageDetails;
use melyth_interface::image_editor::image_editor_snapshot::{
    CORNER_VERTEX_SELECTED, ImageEditorSnapshot, ImageEntry, MaskLayerShown, MaskShown, ShownPicture, UvMeshShown,
};
use melyth_interface::image_editor::sidebar_tables::{SidebarContent, panels_closed_at_first, sidebar_content};
use melyth_interface::image_editor::sidebar_template_rows::SidebarFacts;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::mask_overlay::mask_canvas_shown::MaskCanvasShown;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::recorded_tables::recorded_panels_of_tab;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const PIXELS_PER_POINT: f32 = 2.0;
const MASK_ID: u64 = 3;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn picture() -> ShownPicture {
    ShownPicture { image: 7, width_pixels: 400, height_pixels: 200, display_aspect: [1.0, 1.0], has_pixels: true }
}

fn uv_snapshot() -> ImageEditorSnapshot {
    let mut mesh = UvMeshShown { object: "Grid".to_owned(), ..UvMeshShown::default() };

    mesh.corner_counts.push(4);
    mesh.uvs.extend([[0.2, 0.2], [0.6, 0.2], [0.6, 0.6], [0.2, 0.6]]);
    mesh.corner_flags.extend([CORNER_VERTEX_SELECTED; 4]);
    mesh.face_selected.push(true);

    ImageEditorSnapshot {
        is_uv_editor: true,
        in_edit_mode: true,
        uv_meshes: vec![mesh],
        picture: Some(picture()),
        ..ImageEditorSnapshot::default()
    }
}

fn mask_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        images: vec![ImageEntry { id: 7, name: "Checker".to_owned(), ..ImageEntry::default() }].into(),
        picture: Some(picture()),
        mask: MaskShown {
            masks: BTreeMap::from([(MASK_ID, "Mask".to_owned())]),
            active: Some(MASK_ID),
            frame_start: 1,
            frame_end: 100,
            layers: vec![MaskLayerShown { name: "MaskLayer".to_owned(), alpha: 1.0, invert: false }],
            active_layer: Some(0),
            has_active_spline: true,
            has_active_point: true,
            live: HashMap::new(),
            canvas: MaskCanvasShown { selection_median: Some([0.5, 0.5]), ..MaskCanvasShown::default() },
        },
        ..ImageEditorSnapshot::default()
    }
}

fn content_of(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings, tab: SidebarTab) -> SidebarContent {
    let facts = SidebarFacts { snapshot, settings, waveform: None, vectorscope: None, slot_rename: None };

    sidebar_content(&facts, tab, &panels_closed_at_first())
}

fn panel_ids(content: &SidebarContent) -> Vec<String> {
    content.layout.panels.iter().map(|panel| panel.id.clone()).collect()
}

fn panel_titles(content: &SidebarContent) -> Vec<String> {
    content.layout.panels.iter().map(|panel| panel.title.clone()).collect()
}

fn recorded_ids(tab: &str) -> Vec<String> {
    recorded_panels_of_tab(tab).iter().map(|panel| panel.id.clone()).collect()
}

fn recorded_titles(tab: &str) -> Vec<String> {
    recorded_panels_of_tab(tab).iter().map(|panel| panel.title.clone()).collect()
}

fn property_paths(rows: &[PanelRow], found: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } => found.push(field.path().to_owned()),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Inactive { children } => property_paths(children, found),
            _ => {}
        }
    }
}

fn panel_paths(content: &SidebarContent, panel_id: &str) -> Vec<String> {
    let mut found = Vec::new();

    for panel in content.layout.panels.iter().filter(|panel| panel.id == panel_id) {
        property_paths(&panel.body, &mut found);
    }

    found
}

fn chosen(control_id: &str, identifier: &str) -> RegionEvent {
    RegionEvent::MenuChosen { control_id: control_id.to_owned(), choice: MenuChoice::Value(identifier.to_owned()) }
}

fn pressed_at(region: &mut ImageEditorRegion, at: RegionPoint) -> Vec<RegionCommand> {
    let modifiers = KeyModifiers::default();
    let button = LogicalPointerButton::Primary;

    region.respond(&RegionEvent::PointerMoved { point: at, modifiers });

    let pressed = RegionEvent::PointerPressed { point: at, button, modifiers, clicks: 1 };
    let mut commands = region.respond(&pressed).commands;

    commands.extend(region.respond(&RegionEvent::PointerReleased { point: at, button, modifiers }).commands);

    commands
}

fn target_rect(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn region_on_tab(
    (is_uv_editor, snapshot): (bool, ImageEditorSnapshot),
    mode: Option<ImageEditorMode>,
    tab: SidebarTab,
    atlas: &mut GlyphAtlas,
) -> ImageEditorRegion {
    let mut region = ImageEditorRegion::new(is_uv_editor);

    region.respond(&RegionEvent::Resized {
        width_points: REGION_VIEW.width_points,
        height_points: REGION_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);
    if let Some(mode) = mode {
        region.respond(&chosen(MODE_MENU, mode.identifier()));
    }
    if !region.settings().shows_sidebar {
        region.respond(&RegionEvent::KeyPressed { key: "n".to_owned(), modifiers: KeyModifiers::default() });
    }

    let tab_target = format!("{SIDEBAR_TAB}:{}", tab.identifier());
    let Some(rect) = target_rect(&mut region, atlas, &tab_target) else {
        panic!("sidebar tab {tab_target} missing");
    };

    pressed_at(&mut region, centre_of(rect));
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn mask_actions(commands: &[RegionCommand]) -> Vec<MaskAction> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::ImageEditor(command) } => {
                command.action().cloned()
            }
            _ => None,
        })
        .filter_map(|action| match action {
            Action::Mask(mask) => Some(mask),
            _ => None,
        })
        .collect()
}

#[test]
fn the_uv_view_tab_shows_its_recorded_panels_and_rows() {
    let settings =
        ImageAreaSettings { shows_pixel_coordinates: true, uv_cursor: [0.25, 0.5], ..ImageAreaSettings::default() };
    let content = content_of(&uv_snapshot(), &settings, SidebarTab::View);

    assert_eq!(panel_ids(&content), recorded_ids("sidebar.uv.view"));
    assert_eq!(panel_titles(&content), recorded_titles("sidebar.uv.view"));
    assert_eq!(
        panel_paths(&content, "IMAGE_PT_view_display"),
        vec![DISPLAY_ASPECT_X, DISPLAY_ASPECT_Y, SHOW_REPEAT, SHOW_PIXEL_COORDINATES]
    );
    assert_eq!(panel_paths(&content, "IMAGE_PT_uv_cursor"), vec![UV_CURSOR_X, UV_CURSOR_Y]);
    assert_eq!(content.values.get(UV_CURSOR_X), Some(&ShownValue::Real(100.0)), "the cursor is shown in pixels");
    assert_eq!(content.values.get(UV_CURSOR_Y), Some(&ShownValue::Real(100.0)));
    assert!(
        content.layout.panels.iter().any(|panel| panel.id == "IMAGE_PT_annotation" && panel.closed),
        "the annotation panel starts closed as recorded"
    );
}

#[test]
fn the_scopes_and_mask_tabs_show_their_recorded_panels() {
    let snapshot = mask_snapshot();
    let settings = ImageAreaSettings { image: Some(7), ..ImageAreaSettings::default() };
    let scopes = content_of(&snapshot, &settings, SidebarTab::Scopes);
    let mask = content_of(&snapshot, &settings, SidebarTab::Mask);

    assert_eq!(panel_ids(&scopes), recorded_ids("sidebar.image.scopes"));
    assert_eq!(panel_ids(&mask), recorded_ids("sidebar.image.mask"));
    assert_eq!(panel_titles(&mask), recorded_titles("sidebar.image.mask"));
    assert!(panel_paths(&mask, "IMAGE_PT_mask").contains(&MASK_FRAME_START.to_owned()));
    assert!(panel_paths(&mask, "IMAGE_PT_mask_layers").contains(&MASK_LAYER_INVERT.to_owned()));
    assert_eq!(mask.values.get(MASK_FRAME_START), Some(&ShownValue::Real(1.0)));
}

#[test]
fn the_mask_s_other_rows_show_the_active_layer_and_spline() {
    let mut snapshot = mask_snapshot();
    let blend = r#"masks["Mask"].layers.active.blend"#;
    let fill = r#"masks["Mask"].layers.active.splines.active.use_fill"#;
    let shown = |value: ShownValue| LiveProperty { value, control: None, settable: true, arrives: None };

    snapshot.mask.live = HashMap::from([
        (blend.to_owned(), shown(ShownValue::Choice("ADD".to_owned()))),
        (fill.to_owned(), shown(ShownValue::Flag(true))),
    ]);

    let mask = content_of(&snapshot, &ImageAreaSettings::default(), SidebarTab::Mask);

    assert!(panel_paths(&mask, "IMAGE_PT_mask_layers").contains(&blend.to_owned()));
    assert!(panel_paths(&mask, "IMAGE_PT_active_mask_spline").contains(&fill.to_owned()));
}

#[test]
fn the_mask_layer_invert_row_writes_its_typed_property_once() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_on_tab((false, mask_snapshot()), Some(ImageEditorMode::Mask), SidebarTab::Mask, &mut atlas);
    let rect = target_rect(&mut region, &mut atlas, MASK_LAYER_INVERT).ok_or("invert row missing")?;
    let actions = mask_actions(&pressed_at(&mut region, centre_of(rect)));

    assert_eq!(actions.len(), 1, "one press is one undo step: {actions:?}");
    assert!(matches!(
        &actions[0],
        MaskAction::SetProperty { owner: MaskPropertyOwner::Layer, property, value: ShownValue::Flag(true), .. }
            if property == "invert"
    ));

    Ok(())
}

#[test]
fn the_pixel_coordinates_row_flips_its_view_setting() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_on_tab((true, uv_snapshot()), None, SidebarTab::View, &mut atlas);
    let before = region.settings().shows_pixel_coordinates;
    let rect = target_rect(&mut region, &mut atlas, SHOW_PIXEL_COORDINATES).ok_or("pixel coordinates row missing")?;

    pressed_at(&mut region, centre_of(rect));

    assert_eq!(region.settings().shows_pixel_coordinates, !before);

    Ok(())
}

#[test]
fn the_uv_vertex_panel_follows_its_c_poll_on_the_edited_mesh() {
    let settings = ImageAreaSettings::default();
    let shows_uv = |snapshot: &ImageEditorSnapshot| {
        panel_ids(&content_of(snapshot, &settings, SidebarTab::Image)).contains(&"IMAGE_PT_uv".to_owned())
    };
    let mut no_uvs = uv_snapshot();

    if let Some(mesh) = no_uvs.uv_meshes.first_mut() {
        mesh.uvs.clear();
    }

    assert!(shows_uv(&uv_snapshot()), "UV mode, an edited mesh with a face and a UV map");
    assert!(!shows_uv(&ImageEditorSnapshot { in_edit_mode: false, ..uv_snapshot() }), "no edit object");
    assert!(!shows_uv(&no_uvs), "image_panel_uv_poll needs a UV layer");
    assert!(
        !shows_uv(&ImageEditorSnapshot { is_uv_editor: false, ..uv_snapshot() }),
        "the image editor is not in UV mode"
    );
}

fn shown_texts(rows: &[PanelRow], found: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Label { text, .. } => found.push(text.clone()),
            other => shown_texts(other.child_rows(), found),
        }
    }
}

fn metadata_content(is_render_result: bool, fields: &[(&str, &str)]) -> SidebarContent {
    let settings = ImageAreaSettings { image: Some(7), ..ImageAreaSettings::default() };
    let entry = ImageEntry { id: 7, name: "Shot".to_owned(), is_render_result, ..ImageEntry::default() };
    let snapshot = ImageEditorSnapshot {
        images: vec![entry].into(),
        picture: Some(picture()),
        picture_metadata: fields.iter().map(|(name, text)| ((*name).to_owned(), (*text).to_owned())).collect(),
        ..ImageEditorSnapshot::default()
    };

    let facts =
        SidebarFacts { snapshot: &snapshot, settings: &settings, waveform: None, vectorscope: None, slot_rename: None };

    sidebar_content(&facts, SidebarTab::Image, &BTreeSet::new())
}

fn metadata_body(content: &SidebarContent) -> Vec<PanelRow> {
    content
        .layout
        .panels
        .iter()
        .find(|panel| panel.id == "IMAGE_PT_metadata")
        .map(|panel| panel.body.clone())
        .unwrap_or_default()
}

#[test]
fn the_metadata_panel_lists_every_field_of_the_shown_picture_as_name_and_text() {
    let fields = [("File", "shot: final.melyth"), ("FrameRange", "1:250"), ("Hostname", "studio")];

    for is_render_result in [true, false] {
        let mut texts = Vec::new();

        shown_texts(&metadata_body(&metadata_content(is_render_result, &fields)), &mut texts);

        assert_eq!(texts, ["File", "shot: final.melyth", "FrameRange", "1:250", "Hostname", "studio"]);
    }
}

#[test]
fn the_metadata_panel_is_the_last_of_its_tab_in_both_editors() {
    let settings = ImageAreaSettings { image: Some(7), ..ImageAreaSettings::default() };
    let in_uv_editor = panel_ids(&content_of(&uv_snapshot(), &settings, SidebarTab::Image));
    let in_image_editor = panel_ids(&metadata_content(false, &[]));

    assert_eq!(in_uv_editor.first().map(String::as_str), Some("IMAGE_PT_uv"));
    assert_eq!(in_uv_editor.last().map(String::as_str), Some("IMAGE_PT_metadata"));
    assert_eq!(in_image_editor.last().map(String::as_str), Some("IMAGE_PT_metadata"));
}

#[test]
fn a_picture_without_metadata_shows_an_empty_panel() {
    assert!(metadata_body(&metadata_content(false, &[])).is_empty());
}

#[test]
fn the_scopes_panels_hide_while_an_object_is_edited_as_their_poll_reads() {
    let settings = ImageAreaSettings { image: Some(7), ..ImageAreaSettings::default() };
    let viewing = mask_snapshot();
    let editing = ImageEditorSnapshot { in_edit_mode: true, ..mask_snapshot() };

    assert!(
        panel_ids(&content_of(&viewing, &settings, SidebarTab::Scopes)).contains(&"IMAGE_PT_view_histogram".to_owned())
    );
    assert!(
        !panel_ids(&content_of(&editing, &settings, SidebarTab::Scopes))
            .contains(&"IMAGE_PT_view_histogram".to_owned())
    );
}

fn drawn_controls(rows: &[PanelRow], found: &mut Vec<(String, bool)>) {
    for row in rows {
        match row {
            PanelRow::Property { field, enabled, .. } => found.push((field.path().to_owned(), *enabled)),
            PanelRow::Operator { operation, enabled, .. } => found.push((operation.control_id(), *enabled)),
            other => drawn_controls(other.child_rows(), found),
        }
    }
}

fn image_template_controls(details: ImageDetails) -> Vec<(String, bool)> {
    let snapshot =
        ImageEditorSnapshot { details: Some(details), picture: Some(picture()), ..ImageEditorSnapshot::default() };
    let settings = ImageAreaSettings { image: Some(7), ..ImageAreaSettings::default() };
    let content = content_of(&snapshot, &settings, SidebarTab::Image);
    let mut found = Vec::new();

    for panel in content.layout.panels.iter().filter(|panel| panel.id == "IMAGE_PT_image_properties") {
        drawn_controls(&panel.body, &mut found);
    }

    found
}

#[test]
fn a_dirty_image_offers_save_and_discard_above_its_disabled_template() {
    let found = image_template_controls(ImageDetails { is_dirty: true, ..ImageDetails::default() });

    assert_eq!(
        found.iter().take(2).cloned().collect::<Vec<_>>(),
        vec![(IMAGE_SAVE.to_owned(), true), (IMAGE_RELOAD.to_owned(), true)],
        "Save and Discard lead the template: {found:?}"
    );
    assert!(found.iter().any(|(path, _)| path == IMAGE_SOURCE), "the source row is drawn: {found:?}");
    assert!(found.iter().skip(2).all(|(_, enabled)| !enabled), "the rest is disabled while unsaved: {found:?}");
}

#[test]
fn a_saved_file_image_draws_its_file_rows_enabled_from_the_form_table() {
    let found = image_template_controls(ImageDetails::default());
    let paths: Vec<&str> = found.iter().map(|(path, _)| path.as_str()).collect();

    assert_eq!(&paths[..2], &[IMAGE_SOURCE, IMAGE_FILEPATH], "{paths:?}");
    assert!(paths.contains(&IMAGE_PACK_TOGGLE) && paths.contains(&IMAGE_RELOAD), "{paths:?}");
    assert!(!paths.contains(&IMAGE_SAVE), "a saved image offers no Save: {paths:?}");
    assert!(found.iter().all(|(_, enabled)| *enabled), "{found:?}");
}
