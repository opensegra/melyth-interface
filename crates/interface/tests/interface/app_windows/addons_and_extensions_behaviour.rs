use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::app_window::AppWindow;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::app_windows::preferences_pages::{
    addons_page, drivers_page, file_paths_page, get_extensions_page, save_and_load_page,
};
use melyth_interface::app_windows::preferences_region::REQUESTED_SECTION_TEXT;
use melyth_interface::app_windows::preferences_sections::{ADDONS_SECTION, GET_EXTENSIONS_SECTION};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::layout::region_view::RegionView;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const PAGE_VIEW: RegionView = RegionView { width_points: 720.0, height_points: 6000.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, 2.0)?)
}

fn open_page(section: &str, snapshot: AppWindowSnapshot) -> Result<AppWindow, Box<dyn std::error::Error>> {
    let mut window = AppWindow::preferences_page(section)?;

    window.adopt(snapshot);

    Ok(window)
}

fn open_preferences(section: &str, snapshot: AppWindowSnapshot) -> Result<AppWindow, Box<dyn std::error::Error>> {
    let mut window = AppWindow::open("preferences")?;

    window.adopt(snapshot.with_text(REQUESTED_SECTION_TEXT, section));

    Ok(window)
}

fn target(window: &mut AppWindow, control_id: &str, atlas: &mut GlyphAtlas) -> Option<HitTarget> {
    window.laid_out(&PAGE_VIEW, atlas).hits.targets.iter().find(|found| found.control_id == control_id).cloned()
}

fn has_target(window: &mut AppWindow, control_id: &str, atlas: &mut GlyphAtlas) -> bool {
    target(window, control_id, atlas).is_some()
}

fn click(window: &mut AppWindow, found: &HitTarget) {
    let point = RegionPoint { x: found.rect.x + found.rect.width * 0.5, y: found.rect.y + found.rect.height * 0.5 };
    let modifiers = KeyModifiers::default();

    window.respond(&RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 });
    window.respond(&RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers });
}

fn entry(id: &str, label: &str, detail: &str, enabled: bool) -> ListedEntry {
    ListedEntry { id: id.to_owned(), label: label.to_owned(), detail: detail.to_owned(), enabled, picture: 0 }
}

fn one_addon(expanded: bool, enabled: bool) -> AppWindowSnapshot {
    let module = "mirror_pose";

    AppWindowSnapshot::default()
        .with_list(addons_page::ADDONS_LIST, vec![entry(module, "Rigging: Mirror Pose", "", enabled)])
        .with_value(&format!("{}{module}", addons_page::EXPANDED_PATH_PREFIX), ShownValue::Flag(expanded))
        .with_text(&format!("{}{module}", addons_page::SUPPORT_TEXT_PREFIX), addons_page::COMMUNITY_SUPPORT)
        .with_text(&format!("{}{module}", addons_page::DESCRIPTION_TEXT_PREFIX), "Mirrors the selected bones")
        .with_text(&format!("{}{module}", addons_page::LOCATION_TEXT_PREFIX), "Pose ▸ Mirror")
        .with_text(&format!("{}{module}", addons_page::FILE_TEXT_PREFIX), "/addons/mirror_pose.py")
        .with_text(&format!("{}{module}", addons_page::AUTHOR_TEXT_PREFIX), "A Rigger")
        .with_text(&format!("{}{module}", addons_page::VERSION_TEXT_PREFIX), "1.0.0")
        .with_value(&format!("{}{module}", addons_page::DOCUMENTATION_PATH_PREFIX), ShownValue::Flag(true))
        .with_value(&format!("{}{module}", addons_page::USER_ADDON_PATH_PREFIX), ShownValue::Flag(true))
}

#[test]
fn the_add_ons_section_draws_the_header_and_one_box_per_add_on() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page(ADDONS_SECTION, one_addon(false, false))?;

    for control in [
        addons_page::OFFICIAL_SUPPORT_PATH,
        addons_page::COMMUNITY_SUPPORT_PATH,
        addons_page::TESTING_SUPPORT_PATH,
        addons_page::ENABLED_ONLY_PATH,
        addons_page::CATEGORY_FILTER_PATH,
        addons_page::SEARCH_PATH,
        addons_page::INSTALL_OPERATOR,
        addons_page::REFRESH_OPERATOR,
    ] {
        assert!(
            has_target(&mut window, control, &mut atlas),
            "space_userpref.py:2454-2469 draws {control} in the Add-ons header"
        );
    }

    assert!(
        has_target(&mut window, &format!("{}mirror_pose", addons_page::EXPAND_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2578-2582 draws the disclosure arrow per add-on"
    );
    assert!(
        has_target(&mut window, &format!("{}mirror_pose", addons_page::ENABLE_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2584-2588 draws preferences.addon_enable while the add-on is off"
    );
    assert!(
        !has_target(&mut window, &format!("{}mirror_pose", addons_page::DISABLE_OPERATOR_PREFIX), &mut atlas),
        "the same row carries one of the two operators, never both"
    );
    assert!(
        !has_target(&mut window, &format!("{}mirror_pose", addons_page::REMOVE_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2648-2651 draws Remove only inside the expanded box"
    );

    Ok(())
}

#[test]
fn an_expanded_add_on_shows_its_details_the_links_and_remove() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page(ADDONS_SECTION, one_addon(true, true))?;

    assert!(
        has_target(&mut window, &format!("{}mirror_pose", addons_page::DISABLE_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2584-2588 draws preferences.addon_disable while the add-on is on"
    );
    assert!(
        has_target(&mut window, &format!("{}mirror_pose", addons_page::DOCUMENTATION_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2630-2637 draws Documentation when doc_url is set"
    );
    assert!(
        !has_target(&mut window, &format!("{}mirror_pose", addons_page::TRACKER_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2638-2643 draws Report a Bug only when tracker_url is set"
    );
    assert!(
        has_target(&mut window, &format!("{}mirror_pose", addons_page::REMOVE_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2645-2651 draws Remove for an add-on in a user folder"
    );

    Ok(())
}

#[test]
fn a_missing_python_driver_offers_to_install_it_and_leaves_the_choice_usable() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot = one_addon(false, false)
        .with_value(addons_page::PYTHON_MISSING_PATH, ShownValue::Flag(true))
        .with_text(addons_page::PYTHON_REASON_TEXT, "Python 3.13 was not found.");
    let mut window = open_preferences(ADDONS_SECTION, snapshot)?;
    let prompt = target(&mut window, addons_page::INSTALL_PYTHON_OPERATOR, &mut atlas)
        .ok_or("D-1509 asks for an Install prompt when the driver is missing")?;

    assert!(prompt.enabled, "the Install prompt is the machine's state, not unbuilt work (R-7, D-1509)");

    let checkbox = target(&mut window, &format!("{}mirror_pose", addons_page::ENABLE_OPERATOR_PREFIX), &mut atlas)
        .ok_or("the enable checkbox is drawn whether Python is installed or not")?;

    assert!(checkbox.enabled, "addon_enable keeps the choice either way, so its checkbox stays live");

    click(&mut window, &prompt);
    assert!(
        has_target(&mut window, drivers_page::REFRESH_OPERATOR, &mut atlas),
        "the prompt opens the Drivers section, where the Python driver is installed"
    );
    assert!(
        !has_target(&mut window, addons_page::INSTALL_PYTHON_OPERATOR, &mut atlas),
        "the Add-ons page is no longer drawn once the Drivers section opens"
    );

    Ok(())
}

#[test]
fn the_duplicate_and_missing_script_warnings_are_drawn() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot = AppWindowSnapshot::default()
        .with_list(addons_page::DUPLICATE_ADDONS_LIST, vec![entry("0", "Mirror Pose", "/addons/mirror_pose.py", true)])
        .with_list(addons_page::MISSING_ADDONS_LIST, vec![entry("gone_addon", "gone_addon", "", true)]);
    let mut window = open_page(ADDONS_SECTION, snapshot)?;

    assert!(
        has_target(&mut window, &format!("{}0", addons_page::FIRST_FOLDER_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2512-2530 offers to open the folder of each duplicate"
    );
    assert!(
        has_target(&mut window, &format!("{}gone_addon", addons_page::DISABLE_OPERATOR_PREFIX), &mut atlas),
        "space_userpref.py:2690-2700 draws the disable checkbox for a missing script file"
    );

    Ok(())
}

fn two_repositories() -> AppWindowSnapshot {
    AppWindowSnapshot::default()
        .with_list(
            get_extensions_page::REPOSITORIES_LIST,
            vec![entry("0", "extensions.melyth.org", "", true), entry("1", "User Default", "", false)],
        )
        .with_value(&format!("{}0", get_extensions_page::REPOSITORY_REMOTE_PATH_PREFIX), ShownValue::Flag(true))
        .with_value(&format!("{}0", get_extensions_page::REPOSITORY_ACTIVE_PATH_PREFIX), ShownValue::Flag(true))
        .with_value(&format!("{}0", get_extensions_page::REPOSITORY_UNUSABLE_PATH_PREFIX), ShownValue::Flag(true))
        .with_value(get_extensions_page::ACTIVE_REPOSITORY_PATH, ShownValue::Flag(true))
        .with_value(get_extensions_page::ACTIVE_REMOTE_PATH, ShownValue::Flag(true))
        .with_value(get_extensions_page::USE_ACCESS_TOKEN_PATH, ShownValue::Flag(true))
        .with_value(get_extensions_page::ALLOW_ONLINE_PATH, ShownValue::Flag(true))
}

#[test]
fn the_repositories_list_badges_an_unusable_repository_and_draws_the_active_one_s_rows() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page(GET_EXTENSIONS_SECTION, two_repositories())?;

    for control in [
        get_extensions_page::REMOTE_URL_PATH,
        get_extensions_page::ACCESS_TOKEN_PATH,
        get_extensions_page::SYNC_ON_STARTUP_PATH,
        get_extensions_page::ADD_REMOTE_OPERATOR,
        get_extensions_page::REMOVE_REPOSITORY_OPERATOR,
        get_extensions_page::REMOVE_REPOSITORY_FILES_OPERATOR,
    ] {
        assert!(
            has_target(&mut window, control, &mut atlas),
            "space_userpref.py:2259-2345 draws {control} for the active repository"
        );
    }

    for repository in ["0", "1"] {
        let activate = format!("{}{repository}", get_extensions_page::REPOSITORY_ACTIVATE_OPERATOR_PREFIX);
        let enabled = format!("{}{repository}", get_extensions_page::REPOSITORY_ENABLED_PATH_PREFIX);

        assert!(
            has_target(&mut window, &activate, &mut atlas) && has_target(&mut window, &enabled, &mut atlas),
            "space_userpref.py:1760-1773 draws each repository's name and its enabled checkbox"
        );
    }

    Ok(())
}

#[test]
fn the_advanced_sub_panel_draws_the_directory_authentication_cache_and_module() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot =
        two_repositories().with_value(get_extensions_page::USE_CUSTOM_DIRECTORY_PATH, ShownValue::Flag(true));
    let mut window = open_page(GET_EXTENSIONS_SECTION, snapshot)?;
    let advanced = target(&mut window, "extensions.repository_advanced", &mut atlas).ok_or("no Advanced panel")?;

    click(&mut window, &advanced);

    for control in [
        get_extensions_page::USE_CUSTOM_DIRECTORY_PATH,
        get_extensions_page::CUSTOM_DIRECTORY_PATH,
        get_extensions_page::CLEANS_FILES_PATH,
        get_extensions_page::MODULE_PATH,
    ] {
        assert!(
            has_target(&mut window, control, &mut atlas),
            "space_userpref.py:2347-2382 draws {control} in the Advanced sub-panel"
        );
    }

    assert!(
        !has_target(&mut window, get_extensions_page::SOURCE_PATH, &mut atlas),
        "space_userpref.py:2370-2375 draws Source only for a local repository"
    );
    assert!(
        !has_target(&mut window, get_extensions_page::DIRECTORY_PATH, &mut atlas),
        "space_userpref.py:2357-2368 shows the read-only directory only without a custom one"
    );

    Ok(())
}

#[test]
fn an_extension_row_offers_install_then_update_and_uninstall() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let key = "0.mirror_pose";
    let listed = two_repositories()
        .with_list(get_extensions_page::PACKAGES_LIST, vec![entry(key, "Mirror Pose", "1.0.0 → 1.1.0", true)]);
    let mut window = open_page(GET_EXTENSIONS_SECTION, listed.clone())?;

    assert!(
        has_target(&mut window, &format!("{}{key}", get_extensions_page::PACKAGE_INSTALL_OPERATOR_PREFIX), &mut atlas),
        "mel_extension_ui.py:1377-1381 draws Install for a package that is not installed"
    );

    let installed = listed
        .with_value(&format!("{}{key}", get_extensions_page::PACKAGE_INSTALLED_PATH_PREFIX), ShownValue::Flag(true))
        .with_value(&format!("{}{key}", get_extensions_page::PACKAGE_OUTDATED_PATH_PREFIX), ShownValue::Flag(true))
        .with_value(&format!("{}{key}", get_extensions_page::PACKAGE_SHOWN_PATH_PREFIX), ShownValue::Flag(true));

    window.adopt(installed);

    assert!(
        has_target(&mut window, &format!("{}{key}", get_extensions_page::PACKAGE_INSTALL_OPERATOR_PREFIX), &mut atlas),
        "mel_extension_ui.py:1368-1374 reuses extensions.package_install as Update"
    );
    assert!(
        has_target(
            &mut window,
            &format!("{}{key}", get_extensions_page::PACKAGE_UNINSTALL_OPERATOR_PREFIX),
            &mut atlas
        ),
        "mel_extension_ui.py:2008-2016 offers Uninstall for an installed package"
    );

    Ok(())
}

#[test]
fn the_online_notice_is_shown_until_the_question_is_answered() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page(GET_EXTENSIONS_SECTION, AppWindowSnapshot::default())?;

    assert!(
        has_target(&mut window, get_extensions_page::ALLOW_ONLINE_OPERATOR, &mut atlas)
            && has_target(&mut window, get_extensions_page::CONTINUE_OFFLINE_OPERATOR, &mut atlas),
        "mel_extension_ui.py:1249-1257 offers Continue Offline and Allow Online Access"
    );

    window.adopt(
        AppWindowSnapshot::default().with_value(get_extensions_page::ONLINE_HANDLED_PATH, ShownValue::Flag(true)),
    );

    assert!(
        !has_target(&mut window, get_extensions_page::ALLOW_ONLINE_OPERATOR, &mut atlas),
        "use_online_access_handled stops the notice being drawn again"
    );

    Ok(())
}

#[test]
fn the_script_directories_table_names_each_folder_and_offers_add_and_remove() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let mut window = open_page("file_paths", AppWindowSnapshot::default())?;

    assert!(
        has_target(&mut window, file_paths_page::SCRIPT_DIRECTORY_ADD_OPERATOR, &mut atlas),
        "space_userpref.py:1631-1633 draws a lone Add while the list is empty"
    );
    assert!(
        !has_target(&mut window, &format!("{}0", file_paths_page::SCRIPT_DIRECTORY_NAME_PREFIX), &mut atlas),
        "no row is drawn while the list is empty"
    );

    window.adopt(AppWindowSnapshot::default().with_list(
        file_paths_page::SCRIPT_DIRECTORIES_LIST,
        vec![entry("0", "melyth-scripts", "/Users/me/melyth-scripts", true)],
    ));

    for control in [
        format!("{}0", file_paths_page::SCRIPT_DIRECTORY_NAME_PREFIX),
        format!("{}0", file_paths_page::SCRIPT_DIRECTORY_PATH_PREFIX),
        format!("{}0", file_paths_page::SCRIPT_DIRECTORY_REMOVE_OPERATOR_PREFIX),
    ] {
        assert!(
            has_target(&mut window, &control, &mut atlas),
            "space_userpref.py:1653-1663 draws {control} for each script directory"
        );
    }

    Ok(())
}

#[test]
fn the_excluded_paths_list_offers_a_path_a_wildcard_toggle_and_a_remove() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot = AppWindowSnapshot::default()
        .with_value(save_and_load_page::AUTO_RUN_SCRIPTS_PATH, ShownValue::Flag(true))
        .with_list(
            save_and_load_page::EXCLUDED_AUTO_RUN_PATHS_LIST,
            vec![entry("0", "/Users/me/untrusted/", "", true)],
        );
    let mut window = open_page("save_and_load", snapshot)?;

    for control in [
        save_and_load_page::AUTO_RUN_SCRIPTS_PATH.to_owned(),
        save_and_load_page::EXCLUDED_PATH_ADD_OPERATOR.to_owned(),
        format!("{}0", save_and_load_page::EXCLUDED_PATH_PREFIX),
        format!("{}0", save_and_load_page::EXCLUDED_GLOB_PREFIX),
        format!("{}0", save_and_load_page::EXCLUDED_PATH_REMOVE_OPERATOR_PREFIX),
    ] {
        assert!(
            has_target(&mut window, &control, &mut atlas),
            "space_userpref.py:1744-1756 draws {control} in Auto Run Python Scripts"
        );
    }

    Ok(())
}

#[test]
fn the_duplicate_add_on_box_names_both_files_with_a_folder_button_each() -> TestOutcome {
    let mut atlas = load_atlas()?;
    let snapshot = AppWindowSnapshot::default()
        .with_list(
            addons_page::DUPLICATE_ADDONS_LIST,
            vec![entry("mirror_pose", "mirror_pose", "/addons/mirror_pose.py", true)],
        )
        .with_text(&format!("{}mirror_pose", addons_page::SECOND_FILE_TEXT_PREFIX), "/other/addons/mirror_pose.py");
    let mut window = open_page(ADDONS_SECTION, snapshot)?;

    assert!(has_target(&mut window, &format!("{}mirror_pose", addons_page::FIRST_FOLDER_OPERATOR_PREFIX), &mut atlas));
    assert!(has_target(&mut window, &format!("{}mirror_pose", addons_page::SECOND_FOLDER_OPERATOR_PREFIX), &mut atlas));

    Ok(())
}

#[test]
fn the_add_ons_page_reads_the_paths_the_window_s_producer_writes() {
    assert_eq!(addons_page::ADDONS_LIST, "addons.installed");
    assert_eq!(addons_page::DUPLICATE_ADDONS_LIST, "addons.duplicates");
    assert_eq!(addons_page::MISSING_ADDONS_LIST, "addons.missing");
    assert_eq!(addons_page::OFFICIAL_SUPPORT_PATH, "addons.support_official");
    assert_eq!(addons_page::COMMUNITY_SUPPORT_PATH, "addons.support_community");
    assert_eq!(addons_page::TESTING_SUPPORT_PATH, "addons.support_testing");
    assert_eq!(addons_page::ENABLED_ONLY_PATH, "addons.enabled_only");
    assert_eq!(addons_page::CATEGORY_FILTER_PATH, "addons.category_filter");
    assert_eq!(addons_page::SEARCH_PATH, "addons.search");
    assert_eq!(addons_page::PYTHON_MISSING_PATH, "addons.python_missing");
    assert_eq!(addons_page::PYTHON_REASON_TEXT, "addons.python_reason");
    assert_eq!(addons_page::EXPANDED_PATH_PREFIX, "addons.expanded.");
    assert_eq!(addons_page::SUPPORT_TEXT_PREFIX, "addons.support.");
    assert_eq!(addons_page::DESCRIPTION_TEXT_PREFIX, "addons.description.");
    assert_eq!(addons_page::LOCATION_TEXT_PREFIX, "addons.location.");
    assert_eq!(addons_page::FILE_TEXT_PREFIX, "addons.file.");
    assert_eq!(addons_page::AUTHOR_TEXT_PREFIX, "addons.author.");
    assert_eq!(addons_page::VERSION_TEXT_PREFIX, "addons.version.");
    assert_eq!(addons_page::WARNING_TEXT_PREFIX, "addons.warning.");
    assert_eq!(addons_page::SECOND_FILE_TEXT_PREFIX, "addons.duplicate_second_file.");
    assert_eq!(addons_page::DOCUMENTATION_PATH_PREFIX, "addons.has_documentation.");
    assert_eq!(addons_page::TRACKER_PATH_PREFIX, "addons.has_tracker.");
    assert_eq!(addons_page::USER_ADDON_PATH_PREFIX, "addons.is_user_addon.");
    assert_eq!(addons_page::INSTALL_OPERATOR, "addons.install");
    assert_eq!(addons_page::REFRESH_OPERATOR, "addons.refresh");
    assert_eq!(addons_page::EXPAND_OPERATOR_PREFIX, "addons.expand.");
    assert_eq!(addons_page::ENABLE_OPERATOR_PREFIX, "addons.enable.");
    assert_eq!(addons_page::DISABLE_OPERATOR_PREFIX, "addons.disable.");
    assert_eq!(addons_page::REMOVE_OPERATOR_PREFIX, "addons.remove.");
    assert_eq!(addons_page::DOCUMENTATION_OPERATOR_PREFIX, "addons.documentation.");
    assert_eq!(addons_page::TRACKER_OPERATOR_PREFIX, "addons.tracker.");
    assert_eq!(addons_page::FIRST_FOLDER_OPERATOR_PREFIX, "addons.duplicate_first_folder.");
    assert_eq!(addons_page::SECOND_FOLDER_OPERATOR_PREFIX, "addons.duplicate_second_folder.");
}
