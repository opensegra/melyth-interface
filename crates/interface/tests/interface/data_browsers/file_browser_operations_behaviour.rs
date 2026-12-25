use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface::data_browsers::file_browser_commands::FileBrowserCommand;
use melyth_interface::data_browsers::file_browser_popover_kind::FileBrowserPopover;
use melyth_interface::data_browsers::file_browser_popovers::FileBrowserPopoverRegion;
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::file_browser_snapshot::{
    BrowserChoice, BrowserDisplayMode, BrowserEntry, BrowserKind, BrowserKindFilter, BrowserPrompt, BrowserSortColumn,
    FileBrowserSnapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 600.0, scroll_y_points: 0.0 };
const ENTRIES_TOP: f32 = 26.0 + 34.0 + 20.0;
const LIST_LEFT: f32 = 150.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn entry(index: usize) -> BrowserEntry {
    BrowserEntry {
        path: format!("/work/entry {index}"),
        name: format!("entry {index}"),
        icon: "FILE_FOLDER".to_owned(),
        is_directory: index < 2,
        tooltip: format!("entry {index}"),
        ..BrowserEntry::default()
    }
}

fn snapshot() -> FileBrowserSnapshot {
    FileBrowserSnapshot {
        directory: "/work".to_owned(),
        thumbnail_points: 96.0,
        recursion: "NONE".to_owned(),
        recursions: vec![
            BrowserChoice { identifier: "NONE".to_owned(), title: "None".to_owned(), arrives: None },
            BrowserChoice { identifier: "ALL_1".to_owned(), title: "One Level".to_owned(), arrives: None },
        ],
        shows_size: true,
        shows_date: true,
        filters_files: true,
        kind_filters: vec![BrowserKindFilter {
            identifier: "image".to_owned(),
            title: "Image Files".to_owned(),
            icon: "FILE_IMAGE".to_owned(),
            shown: true,
        }],
        shows_places: true,
        shows_path_bar: true,
        entries: (0..8).map(entry).collect(),
        active: Some(4),
        ..FileBrowserSnapshot::default()
    }
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn press(at: RegionPoint, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks: 1 }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn parsed(commands: &[RegionCommand]) -> Vec<FileBrowserCommand> {
    commands.iter().filter_map(FileBrowserCommand::of_region_command).collect()
}

fn find_target(hits: &[HitTarget], control_id: &str) -> Option<HitTarget> {
    hits.iter().find(|target| target.control_id == control_id).cloned()
}

fn centre(target: &HitTarget) -> RegionPoint {
    point(target.rect.x + 0.5 * target.rect.width, target.rect.y + 0.5 * target.rect.height)
}

fn click_region(
    region: &mut FileBrowserRegion,
    atlas: &mut GlyphAtlas,
    control_id: &str,
) -> Result<Vec<RegionCommand>, Box<dyn std::error::Error>> {
    let target = find_target(&region.laid_out(&VIEW, atlas).hits.targets, control_id).ok_or("missing control")?;
    let at = centre(&target);

    region.respond(&RegionEvent::PointerMoved { point: at, modifiers: KeyModifiers::default() });
    region.laid_out(&VIEW, atlas);

    let mut commands = region.respond(&press(at, KeyModifiers::default())).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(region.respond(&release(at)).commands);

    Ok(commands)
}

fn click_popover(
    popover: &mut FileBrowserPopoverRegion,
    view: &RegionView,
    atlas: &mut GlyphAtlas,
    control_id: &str,
) -> Result<Vec<RegionCommand>, Box<dyn std::error::Error>> {
    let target =
        find_target(&popover.laid_out(view, atlas).hits.targets, control_id).ok_or("missing popover control")?;
    let at = centre(&target);
    let mut commands = popover.respond(&press(at, KeyModifiers::default())).commands;

    popover.laid_out(view, atlas);
    commands.extend(popover.respond(&release(at)).commands);

    Ok(commands)
}

fn region_with(shown: FileBrowserSnapshot, atlas: &mut GlyphAtlas) -> FileBrowserRegion {
    let mut region = FileBrowserRegion::new();

    region.adopt(shown);
    region.laid_out(&VIEW, atlas);

    region
}

#[test]
fn popover_buttons_open_popups_at_their_buttons() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot(), &mut atlas);
    let display_button = find_target(
        &region.laid_out(&VIEW, &mut atlas).hits.targets,
        "file_browser.open_popup:file_browser.display_settings",
    )
    .ok_or("no display settings button")?;

    let display = click_region(&mut region, &mut atlas, "file_browser.open_popup:file_browser.display_settings")?;
    let filter = click_region(&mut region, &mut atlas, "file_browser.open_popup:file_browser.filter_settings")?;

    assert_eq!(
        display,
        vec![RegionCommand::OpenPopup {
            popup: PopupIdentity::FileBrowser(FileBrowserPopover::DisplaySettings),
            anchor: display_button.rect
        }]
    );
    assert!(matches!(
        filter.as_slice(),
        [RegionCommand::OpenPopup { popup: PopupIdentity::FileBrowser(FileBrowserPopover::FilterSettings), .. }]
    ));
    assert_eq!(FileBrowserPopover::FilterSettings.popup_id(), "file_browser.filter_settings");

    Ok(())
}

#[test]
fn the_display_popover_sets_columns_sorting_and_size() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut popover = FileBrowserPopoverRegion::new(FileBrowserPopover::DisplaySettings);

    popover.adopt(snapshot());

    let (width, height) = popover.preferred_size_points();
    let view = RegionView { width_points: width, height_points: height, scroll_y_points: 0.0 };
    let date = click_popover(&mut popover, &view, &mut atlas, "file_browser.show_details_datetime")?;
    let size_element = BrowserSortColumn::ALL.iter().position(|sort| *sort == BrowserSortColumn::Size);
    let size_option = popover
        .laid_out(&view, &mut atlas)
        .hits
        .targets
        .iter()
        .find(|target| {
            target.control_id == "file_browser.sort_method"
                && matches!(target.action, HitAction::SetProperty { element, .. } if element.map(usize::from) == size_element)
        })
        .cloned()
        .ok_or("no Size sort option")?;
    let size_at = centre(&size_option);
    let mut by_size = popover.respond(&press(size_at, KeyModifiers::default())).commands;

    popover.laid_out(&view, &mut atlas);
    by_size.extend(popover.respond(&release(size_at)).commands);

    let reverse = click_popover(&mut popover, &view, &mut atlas, "file_browser.use_sort_invert")?;
    let last_row_bottom =
        popover.laid_out(&view, &mut atlas).hits.targets.iter().map(|target| target.rect.max_y()).fold(0.0, f32::max);
    let mut thumbnails = snapshot();

    thumbnails.display_mode = BrowserDisplayMode::Thumbnails;
    popover.adopt(thumbnails);

    let has_slider =
        find_target(&popover.laid_out(&view, &mut atlas).hits.targets, "file_browser.display_size").is_some();

    assert_eq!(width, 200.0);
    assert!(last_row_bottom + 0.01 < height, "the rows end inside the popover's bottom space");
    assert_eq!(parsed(&date), vec![FileBrowserCommand::SetShowsDate(false)]);
    assert_eq!(parsed(&by_size), vec![FileBrowserCommand::SetSortMethod(BrowserSortColumn::Size)]);
    assert_eq!(parsed(&reverse), vec![FileBrowserCommand::SetReversed(true)]);
    assert!(has_slider);

    Ok(())
}

#[test]
fn the_filter_popover_toggles_kinds_and_hidden_files() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut popover = FileBrowserPopoverRegion::new(FileBrowserPopover::FilterSettings);

    popover.adopt(snapshot());

    let (width, height) = popover.preferred_size_points();
    let view = RegionView { width_points: width, height_points: height, scroll_y_points: 0.0 };
    let images = click_popover(&mut popover, &view, &mut atlas, "file_browser.use_filter_image")?;
    let hidden = click_popover(&mut popover, &view, &mut atlas, "file_browser.show_hidden")?;
    let mut unfiltered = snapshot();

    unfiltered.filters_files = false;
    popover.adopt(unfiltered);

    let image_still_pressable =
        find_target(&popover.laid_out(&view, &mut atlas).hits.targets, "file_browser.use_filter_image")
            .map(|target| target.enabled);

    assert_eq!(
        parsed(&images),
        vec![FileBrowserCommand::SetKindShown { identifier: "image".to_owned(), shown: false }]
    );
    assert_eq!(parsed(&hidden), vec![FileBrowserCommand::SetShowHidden(true)]);
    assert_eq!(image_still_pressable, Some(true));

    Ok(())
}

#[test]
fn keys_and_the_new_folder_button_ask_for_file_operations() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot(), &mut atlas);

    let new_folder = click_region(&mut region, &mut atlas, OperatorId::FILE_DIRECTORY_NEW.idname())?;
    let rename = region.respond(&key("f2"));
    let delete = region.respond(&key("delete"));
    let delete_with_x = region.respond(&key("x"));

    assert_eq!(parsed(&new_folder), vec![FileBrowserCommand::NewFolder]);
    assert_eq!(parsed(&rename.commands), vec![FileBrowserCommand::StartRename]);
    assert_eq!(parsed(&delete.commands), vec![FileBrowserCommand::Delete]);
    assert_eq!(parsed(&delete_with_x.commands), vec![FileBrowserCommand::Delete]);

    Ok(())
}

#[test]
fn renaming_edits_the_name_in_place() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(snapshot(), &mut atlas);
    let mut renaming = snapshot();

    renaming.renaming = Some(4);
    region.adopt(renaming.clone());

    let field = find_target(&region.laid_out(&VIEW, &mut atlas).hits.targets, "file_browser.rename")
        .ok_or("no rename field")?;
    let typed = region.respond(&RegionEvent::TextTyped { text: "renamed".to_owned() });

    region.laid_out(&VIEW, &mut atlas);

    let committed = region.respond(&key("return"));

    region.adopt(snapshot());
    region.laid_out(&VIEW, &mut atlas);
    region.adopt(renaming);
    region.laid_out(&VIEW, &mut atlas);
    region.respond(&RegionEvent::TextTyped { text: "x".to_owned() });
    region.laid_out(&VIEW, &mut atlas);

    let cancelled = region.respond(&key("escape"));

    assert_eq!(field.rect.y, ENTRIES_TOP + 4.0 * 20.0);
    assert!(field.rect.x > LIST_LEFT);
    assert!(typed.commands.iter().any(|command| matches!(command, RegionCommand::StartTextEditing { control_id } if control_id == "file_browser.rename")));
    assert_eq!(parsed(&committed.commands), vec![FileBrowserCommand::FinishRename("renamed".to_owned())]);
    assert_eq!(parsed(&cancelled.commands), vec![FileBrowserCommand::CancelRename]);

    Ok(())
}

#[test]
fn a_missing_typed_directory_prompts_in_the_region() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut prompted = snapshot();

    prompted.prompt = Some(BrowserPrompt::CreateDirectory { path: "/work/new place".to_owned() });

    let mut region = region_with(prompted, &mut atlas);
    let created = click_region(&mut region, &mut atlas, "file.directory_create")?;
    let cancelled = click_region(&mut region, &mut atlas, "file.prompt_dismiss")?;
    let mut problem = snapshot();

    problem.prompt = Some(BrowserPrompt::Problem { message: "The folder is read-only.".to_owned() });
    region.adopt(problem);

    let dismissed = click_region(&mut region, &mut atlas, "file.prompt_dismiss")?;

    assert_eq!(parsed(&created), vec![FileBrowserCommand::CreateDirectory]);
    assert_eq!(parsed(&cancelled), vec![FileBrowserCommand::DismissPrompt]);
    assert_eq!(parsed(&dismissed), vec![FileBrowserCommand::DismissPrompt]);

    Ok(())
}

#[test]
fn a_single_click_opens_folders_when_the_preference_says_so() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut single = snapshot();

    single.opens_folders_on_single_click = true;

    let mut region = region_with(single, &mut atlas);
    let folder = point(LIST_LEFT + 100.0, ENTRIES_TOP + 10.0);
    let file = point(LIST_LEFT + 100.0, ENTRIES_TOP + 3.0 * 20.0 + 10.0);

    region.respond(&press(folder, KeyModifiers::default()));

    let opened = region.respond(&release(folder));

    region.respond(&press(file, KeyModifiers::default()));

    let selected = region.respond(&release(file));

    assert_eq!(
        parsed(&opened.commands),
        vec![
            FileBrowserCommand::Select { index: 0, extend: false, fill: false },
            FileBrowserCommand::Open { index: 0 }
        ]
    );
    assert_eq!(parsed(&selected.commands), vec![FileBrowserCommand::Select { index: 3, extend: false, fill: false }]);

    Ok(())
}

#[test]
fn both_file_browser_popovers_are_as_wide_as_the_panels_declare() -> TestOutcome {
    let display = FileBrowserPopoverRegion::new(FileBrowserPopover::DisplaySettings);
    let filter = FileBrowserPopoverRegion::new(FileBrowserPopover::FilterSettings);
    let roots = reference_scale_roots();
    let declared = roots.popover_width_points(FileBrowserPopover::DisplaySettings.width_units(), 11.0);

    assert_eq!(FileBrowserPopover::DisplaySettings.width_units(), 10.0);
    assert_eq!(FileBrowserPopover::FilterSettings.width_units(), 10.0);
    assert_eq!(declared, 200.0);
    assert_eq!(display.width_points(), declared);
    assert_eq!(filter.width_points(), declared);
    assert_eq!(display.preferred_size_points().0, declared);
    assert_eq!(filter.preferred_size_points().0, declared);

    Ok(())
}

#[test]
fn a_list_tile_pads_its_icon_and_name_as_the_reference_does() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut renaming = snapshot();

    renaming.renaming = Some(0);

    let mut region = region_with(renaming, &mut atlas);
    let roots = reference_scale_roots();
    let padding = 0.1 * roots.widget_unit_points();
    let edge = f32::from(roots.pixel_size_lines);
    let field = find_target(&region.laid_out(&VIEW, &mut atlas).hits.targets, "file_browser.rename")
        .ok_or("no rename field")?;

    assert_eq!(padding, 2.0);
    assert_eq!(field.rect.x, LIST_LEFT + padding + 16.0 + padding + edge);

    Ok(())
}

#[test]
fn the_browser_prompt_box_is_as_wide_as_the_reference_s_message_box() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut prompted = snapshot();

    prompted.prompt = Some(BrowserPrompt::Problem { message: "The folder is read-only.".to_owned() });

    let mut region = region_with(prompted, &mut atlas);
    let box_width = 28.0 * reference_scale_roots().widget_unit_points();
    let entries_width = VIEW.width_points - LIST_LEFT;
    let dismiss =
        find_target(&region.laid_out(&VIEW, &mut atlas).hits.targets, "file.prompt_dismiss").ok_or("no dismiss")?;
    let panel_left = (LIST_LEFT + 0.5 * (entries_width - box_width)).floor();

    assert_eq!(box_width, 560.0);
    assert!(box_width <= entries_width);
    assert_eq!(dismiss.rect.x, panel_left + 8.0);
    assert_eq!(dismiss.rect.width, box_width - 16.0);

    Ok(())
}

#[test]
fn the_popovers_follow_the_recorded_draw_code_for_display_mode_and_library_browsing() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut display = FileBrowserPopoverRegion::new(FileBrowserPopover::DisplaySettings);
    let mut thumbnails = snapshot();

    thumbnails.display_mode = BrowserDisplayMode::Thumbnails;
    display.adopt(thumbnails);

    let (width, height) = display.preferred_size_points();
    let view = RegionView { width_points: width, height_points: height, scroll_y_points: 0.0 };
    let thumbnail_targets = display.laid_out(&view, &mut atlas).hits.targets.clone();
    let mut filter = FileBrowserPopoverRegion::new(FileBrowserPopover::FilterSettings);

    filter.adopt(snapshot());

    let (width, height) = filter.preferred_size_points();
    let view = RegionView { width_points: width, height_points: height, scroll_y_points: 0.0 };
    let file_targets = filter.laid_out(&view, &mut atlas).hits.targets.clone();
    let mut library = snapshot();

    library.browses_library = true;
    library.filters_data_blocks = true;
    library.data_block_filters = vec![BrowserKindFilter {
        identifier: "category_object".to_owned(),
        title: "Objects & Collections".to_owned(),
        icon: "GROUP".to_owned(),
        shown: true,
    }];
    filter.adopt(library);

    let (width, height) = filter.preferred_size_points();
    let view = RegionView { width_points: width, height_points: height, scroll_y_points: 0.0 };
    let objects = click_popover(&mut filter, &view, &mut atlas, "file_browser.filter_id.category_object")?;

    assert!(find_target(&thumbnail_targets, "file_browser.display_size").is_some());
    assert!(find_target(&thumbnail_targets, "file_browser.show_details_size").is_none());
    assert!(find_target(&file_targets, "file_browser.use_filter_blendid").is_none());
    assert!(find_target(&file_targets, "file_browser.use_filter_blender").is_some());
    assert_eq!(
        parsed(&objects),
        vec![FileBrowserCommand::SetDataBlockKindShown { identifier: "category_object".to_owned(), shown: false }]
    );

    Ok(())
}

#[test]
fn the_file_popovers_read_their_traced_poll_and_hide_in_the_asset_browser() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let view = RegionView { width_points: 300.0, height_points: 600.0, scroll_y_points: 0.0 };

    for (popover, control_id) in [
        (FileBrowserPopover::DisplaySettings, "file_browser.sort_method"),
        (FileBrowserPopover::FilterSettings, "file_browser.use_filter_blender"),
    ] {
        let mut files = FileBrowserPopoverRegion::new(popover);
        let mut assets = FileBrowserPopoverRegion::new(popover);

        files.adopt(snapshot());
        assets.adopt(FileBrowserSnapshot { kind: BrowserKind::Assets, ..snapshot() });

        let file_targets = files.laid_out(&view, &mut atlas).hits.targets.clone();
        let asset_targets = assets.laid_out(&view, &mut atlas).hits.targets.clone();

        assert!(find_target(&file_targets, control_id).is_some(), "{popover:?} shows its panel while browsing files");
        assert!(find_target(&asset_targets, control_id).is_none(), "{popover:?} follows its poll: FILES only");
    }

    Ok(())
}
