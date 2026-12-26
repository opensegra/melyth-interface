use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editor_paths::{
    AREA_ONLY_ERRORS, AREA_ONLY_SELECTED, AREA_SHOW_HIDDEN, AREA_SHOW_MISSING_NLA, AREA_SHOWS_SCENE_STRIP_RANGE,
    OVERLAYS_POPOVER, PROPORTIONAL_ACTION, PROPORTIONAL_CURVES, SNAP_KEYS,
};
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_popover::AnimationPopoverRegion;
use melyth_interface::animation_editors::animation_popover_kind::AnimationPopover;
use melyth_interface::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, HeaderFacts};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::popup::hosted_key::HostedPopoverOpening;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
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

fn header_snapshot() -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        header: HeaderFacts { mode: "dope_sheet".to_owned(), proportional: true, ..HeaderFacts::default() },
        ..AnimationEditorsSnapshot::default()
    }
}

fn opened_popovers(
    editor: AnimationEditorKind,
    control_ids: &[&str],
) -> Result<Vec<AnimationPopover>, Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = AnimationEditorsRegion::new(editor, "layout#1");
    let mut opened = Vec::new();

    region.adopt(header_snapshot());
    region.laid_out(&REGION_VIEW, &mut atlas);

    for control_id in control_ids {
        let laid = region.laid_out(&REGION_VIEW, &mut atlas);
        let target =
            laid.hits.targets.iter().find(|target| target.control_id == *control_id).ok_or("missing header control")?;
        let at =
            RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height };
        let mut commands = region.respond(&press(at)).commands;

        region.laid_out(&REGION_VIEW, &mut atlas);
        commands.extend(region.respond(&release(at)).commands);

        for command in commands {
            if let RegionCommand::OpenHostedPopover {
                popover: HostedPopoverOpening::Animation { popover, search_focused: false },
                ..
            } = command
            {
                opened.push(popover);
            }
        }
    }

    Ok(opened)
}

fn popover_with(popover: AnimationPopover, snapshot: AnimationEditorsSnapshot) -> AnimationPopoverRegion {
    let mut region = AnimationPopoverRegion::new(popover);

    region.adopt(snapshot);

    region
}

fn click_row(
    region: &mut AnimationPopoverRegion,
    atlas: &mut GlyphAtlas,
    path: &str,
) -> Result<Vec<RegionCommand>, Box<dyn std::error::Error>> {
    let (width_points, height_points) = region.preferred_size_points();
    let view = RegionView { width_points, height_points, scroll_y_points: 0.0 };
    let target = region
        .laid_out(&view, atlas)
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == path)
        .ok_or("missing popover row")?;
    let at = RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height };
    let mut commands = region.respond(&press(at)).commands;

    region.laid_out(&view, atlas);
    commands.extend(region.respond(&release(at)).commands);

    Ok(commands)
}

fn set_properties(commands: &[RegionCommand]) -> Vec<(String, ShownValue)> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::SetProperty { field: path, value: shown, .. } => {
                Some((path.path().to_owned(), shown.clone()))
            }
            _ => None,
        })
        .collect()
}

fn row_labels(region: &AnimationPopoverRegion) -> Vec<&'static str> {
    region.rows().into_iter().map(|row| row.label).collect()
}

#[test]
fn every_header_popover_button_opens_a_known_animation_popover() -> TestOutcome {
    for editor in AnimationEditorKind::ALL {
        let mut controls =
            vec![AnimationPopover::filters_of(editor).control_id(), AnimationPopover::snapping_of(editor).control_id()];

        if editor.has_proportional_editing() {
            controls.push(AnimationPopover::proportional_of(editor).control_id());
        }
        if editor == AnimationEditorKind::DopeSheet {
            controls.push(OVERLAYS_POPOVER);
        }

        let opened = opened_popovers(editor, &controls)?;

        assert_eq!(opened.len(), controls.len(), "{editor:?} did not open every popover");

        for (popover, control_id) in opened.iter().zip(&controls) {
            assert_eq!(popover.control_id(), *control_id, "{control_id} opened another popover");
        }
    }

    Ok(())
}

#[test]
fn the_filters_popover_lists_the_generic_filters_and_toggles_them() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut dope_sheet = popover_with(AnimationPopover::DopeSheetFilters, header_snapshot());
    let hidden = click_row(&mut dope_sheet, &mut atlas, AREA_SHOW_HIDDEN)?;
    let errors = click_row(&mut dope_sheet, &mut atlas, AREA_ONLY_ERRORS)?;
    let selected = click_row(&mut dope_sheet, &mut atlas, AREA_ONLY_SELECTED)?;
    let nonlinear = popover_with(AnimationPopover::NonlinearFilters, header_snapshot());

    assert_eq!(row_labels(&dope_sheet), vec!["Only Show Selected", "Show Hidden", "Only Show Errors"]);
    assert_eq!(row_labels(&nonlinear), vec!["Only Show Selected", "Show Hidden", "Show Missing NLA"]);
    assert_eq!(set_properties(&hidden), vec![(AREA_SHOW_HIDDEN.to_owned(), ShownValue::Flag(true))]);
    assert_eq!(set_properties(&errors), vec![(AREA_ONLY_ERRORS.to_owned(), ShownValue::Flag(true))]);
    assert_eq!(set_properties(&selected), vec![(AREA_ONLY_SELECTED.to_owned(), ShownValue::Flag(false))]);

    Ok(())
}

#[test]
fn the_nonlinear_filters_popover_toggles_missing_animation_data() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut nonlinear = popover_with(AnimationPopover::NonlinearFilters, header_snapshot());
    let missing = click_row(&mut nonlinear, &mut atlas, AREA_SHOW_MISSING_NLA)?;

    assert_eq!(set_properties(&missing), vec![(AREA_SHOW_MISSING_NLA.to_owned(), ShownValue::Flag(false))]);

    Ok(())
}

#[test]
fn the_snapping_overlay_and_proportional_popovers_drive_their_settings() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapping = popover_with(AnimationPopover::DopeSheetSnapping, header_snapshot());
    let mut overlays = popover_with(AnimationPopover::DopeSheetOverlays, header_snapshot());
    let mut action = popover_with(AnimationPopover::DopeSheetProportional, header_snapshot());
    let mut curves = popover_with(AnimationPopover::GraphProportional, header_snapshot());
    let snapped = click_row(&mut snapping, &mut atlas, SNAP_KEYS)?;
    let shown = click_row(&mut overlays, &mut atlas, AREA_SHOWS_SCENE_STRIP_RANGE)?;
    let proportional_action = click_row(&mut action, &mut atlas, PROPORTIONAL_ACTION)?;
    let proportional_curves = click_row(&mut curves, &mut atlas, PROPORTIONAL_CURVES)?;

    assert_eq!(row_labels(&snapping), vec!["Snap Keys"]);
    assert_eq!(row_labels(&overlays), vec!["Show Scene Strip Range"]);
    assert_eq!(set_properties(&snapped), vec![(SNAP_KEYS.to_owned(), ShownValue::Flag(false))]);
    assert_eq!(set_properties(&shown), vec![(AREA_SHOWS_SCENE_STRIP_RANGE.to_owned(), ShownValue::Flag(false))]);
    assert_eq!(set_properties(&proportional_action), vec![(PROPORTIONAL_ACTION.to_owned(), ShownValue::Flag(false))]);
    assert_eq!(set_properties(&proportional_curves), vec![(PROPORTIONAL_CURVES.to_owned(), ShownValue::Flag(false))]);

    Ok(())
}

#[test]
fn every_popover_names_a_reference_panel_and_its_editor() -> TestOutcome {
    for popover in AnimationPopover::ALL {
        assert!(popover.control_id().ends_with(popover.panel_id()), "{popover:?}");
        assert!(!popover.title().is_empty());
        assert!(!popover.rows(&header_snapshot()).is_empty());
    }

    assert_eq!(AnimationPopover::DriverSnapping.editor(), AnimationEditorKind::Drivers);
    assert_eq!(AnimationPopover::DopeSheetFilters.panel_id(), "DOPESHEET_PT_filters");
    assert_eq!(AnimationPopover::GraphFilters.panel_id(), "GRAPH_PT_filters");
    assert_eq!(AnimationPopover::NonlinearFilters.panel_id(), "NLA_PT_filters");
    assert_eq!(AnimationPopover::DopeSheetOverlays.panel_id(), "DOPESHEET_PT_overlay");

    Ok(())
}

#[test]
fn a_header_popover_draws_the_reference_s_chevron_pair_and_no_disclosure_icon() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = AnimationEditorsRegion::new(AnimationEditorKind::DopeSheet, "layout#1");

    region.adopt(header_snapshot());

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let icons: Vec<&str> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Icon(mark) => Some(mark.icon.as_str()),
            _ => None,
        })
        .collect();
    let chevrons = laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::MenuChevron(_))).count();

    assert!(
        !icons.contains(&"DOWNARROW_HLT"),
        "ICON_DOWNARROW_HLT is the panel disclosure icon alone \
         (melyth/source/melyth/editors/interface/interface_layout.cc:5021, \
         melyth/source/melyth/editors/interface/interface_panel.cc:1151): {icons:?}"
    );
    assert!(
        chevrons > 0,
        "an icon-less forced menu draws shape_preset_trias_from_rect_menu pairs \
         (melyth/source/melyth/editors/interface/interface_layout.cc:2966-2998, \
         melyth/source/melyth/editors/interface/interface_widgets.cc:4160-4186)"
    );

    Ok(())
}

#[test]
fn ghost_curves_are_shown_disabled_with_the_issue_they_arrive_in_and_press_nothing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for (has_ghosts, title) in [(false, "Create Ghost Curves"), (true, "Clear Ghost Curves")] {
        let mut region = AnimationEditorsRegion::new(AnimationEditorKind::Graph, "animation#1");
        let arriving = PressedOperation::Arriving { issue: "#2758".to_owned(), label: title.to_owned() }.control_id();

        region.adopt(AnimationEditorsSnapshot {
            header: HeaderFacts { has_ghosts, ..HeaderFacts::default() },
            ..AnimationEditorsSnapshot::default()
        });

        let laid = region.laid_out(&REGION_VIEW, &mut atlas);
        let target = laid.hits.targets.iter().find(|target| target.control_id == arriving).ok_or("ghost curves row")?;
        let at =
            RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height };

        assert!(!target.enabled, "{title} is shown disabled");

        let mut commands = region.respond(&press(at)).commands;

        region.laid_out(&REGION_VIEW, &mut atlas);
        commands.extend(region.respond(&release(at)).commands);

        assert!(
            !commands.iter().any(|command| matches!(command, RegionCommand::RunOperator { .. })),
            "{title} presses nothing: {commands:?}"
        );
    }

    Ok(())
}
