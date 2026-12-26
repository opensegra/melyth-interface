use std::collections::{BTreeMap, HashMap};

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::keymap::pointer_binding::generated_pointer_bindings;
use melyth_actions::keymap::shortcut::ModifierFlags;
use melyth_actions::mask::mask_action::{MaskAction, MaskSelectMode};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::mask_drawing::{MaskDrawing, MaskSplineShown};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::image_editor::image_area_settings::{ImageAreaSettings, SidebarTab};
use melyth_interface::image_editor::image_editor_controls::{
    MASK_BROWSE, MASK_NAME, MODE_MENU, TOOL_GROUP_PREFIX, TOOL_PREFIX,
};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_snapshot::{
    ImageEditorSnapshot, ImageEntry, MaskLayerShown, MaskShown, ShownPicture,
};
use melyth_interface::image_editor::mask_editor_tools::MaskEditorTool;
use melyth_interface::image_editor::sidebar_layout::sidebar_tabs;
use melyth_interface::image_editor::tool_column::{active_tool_title, tool_groups};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::mask_overlay::mask_canvas_shown::MaskCanvasShown;
use melyth_interface::region::canvas_answer::CanvasAnswer;
use melyth_interface::screen::editor_part::ImageMode;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const PIXELS_PER_POINT: f32 = 2.0;
const HEADER_POINTS: f32 = 26.0;
const MASK_ID: u64 = 3;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, PIXELS_PER_POINT)?)
}

fn plain() -> KeyModifiers {
    KeyModifiers::default()
}

fn press(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers: plain(), clicks: 1 }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers: plain() }
}

fn moved(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point: at, modifiers: plain() }
}

fn chosen(control_id: &str, identifier: &str) -> RegionEvent {
    RegionEvent::MenuChosen { control_id: control_id.to_owned(), choice: MenuChoice::Value(identifier.to_owned()) }
}

fn mask_snapshot() -> ImageEditorSnapshot {
    ImageEditorSnapshot {
        images: vec![ImageEntry { id: 7, name: "Checker".to_owned(), ..ImageEntry::default() }].into(),
        picture: Some(ShownPicture {
            image: 7,
            width_pixels: 256,
            height_pixels: 256,
            display_aspect: [1.0, 1.0],
            has_pixels: true,
        }),
        mask: MaskShown {
            masks: BTreeMap::from([(MASK_ID, "Mask".to_owned())]),
            active: Some(MASK_ID),
            frame_start: 1,
            frame_end: 100,
            layers: vec![MaskLayerShown { name: "MaskLayer".to_owned(), alpha: 1.0, invert: false }],
            active_layer: Some(0),
            has_active_spline: false,
            has_active_point: false,
            live: HashMap::new(),
            canvas: MaskCanvasShown { selection_median: Some([0.5, 0.5]), ..MaskCanvasShown::default() },
        },
        ..ImageEditorSnapshot::default()
    }
}

fn region_in_mask_mode(snapshot: ImageEditorSnapshot, atlas: &mut GlyphAtlas) -> ImageEditorRegion {
    let mut region = ImageEditorRegion::new(false);

    region.respond(&RegionEvent::Resized {
        width_points: REGION_VIEW.width_points,
        height_points: REGION_VIEW.height_points,
        pixels_per_point: PIXELS_PER_POINT,
    });
    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);
    region.respond(&chosen(MODE_MENU, ImageEditorMode::Mask.identifier()));
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn target_rect(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<PointRect> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits.targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn header_controls(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.hits
        .targets
        .iter()
        .filter(|target| target.rect.max_y() <= HEADER_POINTS)
        .map(|target| target.control_id.clone())
        .collect()
}

fn centre_of(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn drag(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, path: &[RegionPoint]) -> Vec<RegionCommand> {
    let Some((first, rest)) = path.split_first() else { return Vec::new() };

    let mut commands = region.respond(&press(*first)).commands;

    for at in rest {
        commands.extend(region.respond(&moved(*at)).commands);
        region.laid_out(&REGION_VIEW, atlas);
    }

    commands.extend(region.respond(&release(*rest.last().unwrap_or(first))).commands);

    commands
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

fn pick_mask_tool(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas, tool: MaskEditorTool) -> TestOutcome {
    let control_id = format!("{TOOL_PREFIX}{}", tool.title());

    match target_rect(region, atlas, &control_id) {
        Some(rect) => {
            let at = centre_of(rect);

            region.respond(&moved(at));
            region.respond(&press(at));
            region.respond(&release(at));
        }
        None => {
            region.respond(&chosen(&format!("{TOOL_GROUP_PREFIX}Select Box"), tool.title()));
        }
    }

    region.laid_out(&REGION_VIEW, atlas);
    assert_eq!(region.settings().mask_tool, tool, "picking {} sets the area's mask tool", tool.title());

    Ok(())
}

fn reference_operation(tool: MaskEditorTool) -> Option<String> {
    generated_pointer_bindings()
        .iter()
        .find(|binding| {
            binding.keymap == tool.keymap()
                && binding.event_type == "LEFTMOUSE"
                && binding.modifiers == ModifierFlags::NONE
        })
        .map(|binding| binding.operation().to_owned())
}

#[test]
fn the_mode_list_is_view_paint_and_mask_as_the_reference_names_them() {
    let raw: Vec<&str> = ImageEditorMode::ALL_CASES.iter().map(|mode| mode.raw_value()).collect();

    assert_eq!(raw, vec!["VIEW", "PAINT", "MASK"], "property_definitions.tsv:18816 SpaceImageEditor.ui_mode");
    assert_eq!(ImageEditorMode::from_identifier("mask"), Some(ImageEditorMode::Mask));
    assert_eq!(ImageMode::of_shown(false, ImageEditorMode::Mask), ImageMode::Mask);
    assert_eq!(ImageMode::of_shown(true, ImageEditorMode::Mask), ImageMode::Uv, "the UV Editor has no ui_mode");
}

#[test]
fn choosing_mask_in_the_mode_menu_sets_the_areas_mode() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let region = region_in_mask_mode(mask_snapshot(), &mut atlas);

    assert_eq!(region.settings().chosen_mode, Some(ImageEditorMode::Mask));
    assert_eq!(region.image_mode(), ImageMode::Mask);
    assert_eq!(region.active_tool().as_deref(), Some("Select Box"), "wm_toolsystem.cc:1141 starts on Select Box");

    Ok(())
}

#[test]
fn mask_mode_tool_groups_are_the_references() {
    let settings = ImageAreaSettings { chosen_mode: Some(ImageEditorMode::Mask), ..ImageAreaSettings::default() };
    let snapshot = ImageEditorSnapshot::default();
    let groups: Vec<Vec<Vec<&str>>> = tool_groups(&snapshot, &settings)
        .iter()
        .map(|group| group.iter().map(|slot| slot.members.iter().map(|member| member.title).collect()).collect())
        .collect();

    assert_eq!(
        groups,
        vec![
            vec![vec!["Tweak", "Select Box", "Select Circle", "Select Lasso"], vec!["Cursor"]],
            vec![vec!["Move"], vec!["Rotate"], vec!["Scale"], vec!["Transform"]],
            vec![vec!["Annotate", "Annotate Line", "Annotate Polygon", "Annotate Eraser"]],
        ],
        "space_toolsystem_toolbar.py:3580 _tools['MASK']"
    );
    assert_eq!(active_tool_title(&snapshot, &settings).as_deref(), Some("Select Box"));
}

#[test]
fn the_header_shows_the_mask_selector_only_in_mask_mode() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let in_mask = header_controls(&mut region, &mut atlas);

    assert!(in_mask.iter().any(|control| control == MASK_BROWSE), "space_image.py:909 template_ID(sima, 'mask')");
    assert!(in_mask.iter().any(|control| control == MASK_NAME));

    region.respond(&chosen(MODE_MENU, ImageEditorMode::View.identifier()));

    let in_view = header_controls(&mut region, &mut atlas);

    assert!(!in_view.iter().any(|control| control == MASK_BROWSE), "show_maskedit is false outside Mask mode");

    Ok(())
}

#[test]
fn the_mask_browser_lists_masks_and_picks_one_through_the_engine() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let browse = laid.hits.targets.iter().find(|target| target.control_id == MASK_BROWSE).ok_or("mask browser")?;
    let HitAction::SetProperty { control: PropertyControl::Choice { options, .. }, .. } = &browse.action else {
        return Err("the mask browser is not a choice".into());
    };

    assert_eq!(options.iter().map(|option| option.label.as_str()).collect::<Vec<_>>(), vec!["Mask"]);

    let commands = region.respond(&chosen(MASK_BROWSE, &MASK_ID.to_string())).commands;

    assert_eq!(mask_actions(&commands), vec![MaskAction::SetActiveMask { mask: Some(MASK_ID) }]);

    Ok(())
}

#[test]
fn the_mask_tab_shows_in_mask_mode_with_a_mask() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let region = region_in_mask_mode(mask_snapshot(), &mut atlas);

    assert!(sidebar_tabs(region.snapshot(), region.settings()).contains(&SidebarTab::Mask));

    let without_mask = ImageEditorSnapshot { mask: MaskShown::default(), ..mask_snapshot() };
    let empty = region_in_mask_mode(without_mask, &mut atlas);

    assert!(
        !sidebar_tabs(empty.snapshot(), empty.settings()).contains(&SidebarTab::Mask),
        "properties_mask_common.py:60 polls space_data.mask"
    );

    Ok(())
}

#[test]
fn each_mask_tool_press_reaches_the_mask_operation_its_keymap_names() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let view = region.view_transform();
    let centre = view.point_of_uv([0.5, 0.5]);
    let right = view.point_of_uv([0.8, 0.5]);
    let above = view.point_of_uv([0.5, 0.8]);
    let farther = view.point_of_uv([0.9, 0.5]);
    let cases = [
        (MaskEditorTool::Tweak, vec![centre]),
        (MaskEditorTool::SelectBox, vec![view.point_of_uv([0.2, 0.2]), view.point_of_uv([0.6, 0.6])]),
        (MaskEditorTool::SelectCircle, vec![centre]),
        (MaskEditorTool::SelectLasso, vec![view.point_of_uv([0.2, 0.2]), view.point_of_uv([0.6, 0.2]), above]),
        (MaskEditorTool::Move, vec![centre, right]),
        (MaskEditorTool::Rotate, vec![right, above]),
        (MaskEditorTool::Scale, vec![right, farther]),
    ];

    for (tool, path) in cases {
        pick_mask_tool(&mut region, &mut atlas, tool)?;

        let commands = drag(&mut region, &mut atlas, &path);
        let actions = mask_actions(&commands);
        let reference =
            reference_operation(tool).ok_or(format!("pointer_table.tsv has no row for {}", tool.keymap()))?;
        let reached = actions
            .iter()
            .filter_map(MaskAction::operator_id)
            .find(|idname| reference.starts_with(idname))
            .ok_or(format!("{} sent {actions:?}, the reference runs {reference}", tool.title()))?;

        assert!(!reached.is_empty());
    }

    Ok(())
}

#[test]
fn a_select_box_drag_sends_the_box_in_mask_space() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let view = region.view_transform();
    let path = [view.point_of_uv([0.25, 0.25]), view.point_of_uv([0.75, 0.5])];
    let actions = mask_actions(&drag(&mut region, &mut atlas, &path));
    let [MaskAction::SelectBox { xmin: Some(xmin), xmax: Some(xmax), ymin: Some(ymin), ymax: Some(ymax), mode }] =
        actions.as_slice()
    else {
        return Err(format!("expected one box select, got {actions:?}").into());
    };

    assert!((xmin - 0.25).abs() < 1e-3 && (xmax - 0.75).abs() < 1e-3);
    assert!((ymin - 0.25).abs() < 1e-3 && (ymax - 0.5).abs() < 1e-3);
    assert_eq!(*mode, Some(MaskSelectMode::Set));

    Ok(())
}

#[test]
fn a_move_drag_is_one_gesture_of_translate_steps() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);

    pick_mask_tool(&mut region, &mut atlas, MaskEditorTool::Move)?;

    let view = region.view_transform();
    let path = [view.point_of_uv([0.5, 0.5]), view.point_of_uv([0.55, 0.5]), view.point_of_uv([0.6, 0.5])];
    let actions = mask_actions(&drag(&mut region, &mut atlas, &path));
    let total: f32 = actions
        .iter()
        .filter_map(|action| match action {
            MaskAction::Transform { translate: Some(step), gesture: Some(_), .. } => Some(step[0]),
            _ => None,
        })
        .sum();

    assert!(actions.iter().all(|action| matches!(action, MaskAction::Transform { .. })));
    assert!((total - 0.1).abs() < 1e-3, "the steps add up to the drag, got {total}");

    Ok(())
}

#[test]
fn the_shown_masks_are_found_by_their_id() {
    let shown = mask_snapshot().mask;

    assert!(shown.has_mask(MASK_ID));
    assert!(!shown.has_mask(MASK_ID + 1));
    assert_eq!(shown.active_name(), Some("Mask"));
    assert_eq!(MaskShown::default().active_name(), None);
}

#[test]
fn every_mask_tool_names_the_idname_the_reference_toolbar_gives_it() {
    assert_eq!(
        MaskEditorTool::Tweak.idname(),
        "builtin.select",
        "space_toolsystem_toolbar.py _defs_image_mask_select.select"
    );
    assert_eq!(MaskEditorTool::Move.idname(), "builtin.move", "_defs_image_mask_transform.translate");

    for tool in MaskEditorTool::ALL {
        let named = MaskEditorTool::ALL.into_iter().find(|other| other.idname() == tool.idname());

        assert_eq!(named, Some(tool), "{} has its own idname", tool.title());
    }
}

fn drawn_lines(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas) -> usize {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::Line(_))).count()
}

#[test]
fn mask_mode_draws_the_splines_and_hides_them_with_their_setting() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let spline = MaskSplineShown {
        in_active_layer: true,
        active: true,
        selected: true,
        cyclic: false,
        curve: vec![[0.25, 0.5], [0.75, 0.5]],
        feathers: Vec::new(),
        feather_points: Vec::new(),
        points: Vec::new(),
        centre: None,
    };
    let mut shown = mask_snapshot();

    shown.mask.canvas.drawing = MaskDrawing { splines: vec![spline] };

    let mut hidden = shown.clone();

    hidden.mask.canvas.shows_spline = false;

    let with_spline = drawn_lines(&mut region_in_mask_mode(shown, &mut atlas), &mut atlas);
    let without = drawn_lines(&mut region_in_mask_mode(hidden, &mut atlas), &mut atlas);

    assert_eq!(with_spline, without + 2, "an outlined segment is one wide black line and one coloured line");

    Ok(())
}

fn mask_operator(operator: OperatorId) -> PressedOperation {
    PressedOperation::Operator { operator, choice: OperatorChoice::default() }
}

#[test]
fn a_press_with_select_box_can_slide_a_point_instead() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let view = region.view_transform();
    let (from, to) = (view.point_of_uv([0.25, 0.25]), view.point_of_uv([0.75, 0.5]));

    region.respond(&press(from));
    assert!(region.leaves_press_at(from), "the press reaches the keymap");

    let Some(CanvasAnswer::Tried { slide }) = region.answer_mask_operator(&mask_operator(OperatorId::MASK_SLIDE_POINT))
    else {
        return Err("the slide waits for the engine's answer".into());
    };

    region.hold_mask_slide(slide);

    let mut commands = region.respond(&moved(to)).commands;

    commands.extend(region.respond(&release(to)).commands);
    assert!(matches!(mask_actions(&commands).as_slice(), [MaskAction::SlidePoint { to: Some(_), .. }]));

    Ok(())
}

#[test]
fn the_box_select_key_waits_for_a_press() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let view = region.view_transform();
    let path = [view.point_of_uv([0.25, 0.25]), view.point_of_uv([0.75, 0.5])];

    pick_mask_tool(&mut region, &mut atlas, MaskEditorTool::Move)?;
    region.respond(&moved(path[0]));
    assert_eq!(region.answer_mask_operator(&mask_operator(OperatorId::MASK_SELECT_BOX)), Some(CanvasAnswer::Taken));
    assert!(region.holds_mask_keys());

    let actions = mask_actions(&drag(&mut region, &mut atlas, &path));

    assert!(matches!(actions.as_slice(), [MaskAction::SelectBox { .. }]), "{actions:?}");

    Ok(())
}

#[test]
fn the_move_key_follows_the_pointer_until_a_press() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_in_mask_mode(mask_snapshot(), &mut atlas);
    let view = region.view_transform();
    let (from, to) = (view.point_of_uv([0.5, 0.5]), view.point_of_uv([0.6, 0.5]));

    region.respond(&moved(from));

    let started = region.answer_mask_operator(&mask_operator(OperatorId::TRANSFORM_TRANSLATE));

    assert!(matches!(started, Some(CanvasAnswer::Applied { passes_on: false, .. })), "{started:?}");

    let steps = mask_actions(&region.respond(&moved(to)).commands);

    assert!(matches!(steps.as_slice(), [MaskAction::Transform { translate: Some(_), .. }]), "{steps:?}");
    region.respond(&press(to));
    assert!(!region.holds_mask_keys(), "a press confirms the move");

    Ok(())
}
