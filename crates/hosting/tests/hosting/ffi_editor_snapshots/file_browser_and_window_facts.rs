#[test]
fn the_shading_file_browser_opens_as_thumbnails_without_its_source_list_and_t_brings_it_back() {
    use melyth_foundation::file_browser_view::file_browser_settings::FileDisplayMode;
    use melyth_foundation::interface_draw_list::shown_value::ShownValue;
    use melyth_interface::data_browsers::file_browser_commands::SOURCE_LIST_PATH;
    use melyth_interface::hit_path::region_event::RegionCommand;

    use melyth_interface::data_browsers::melyth_file_browser_snapshot::{
        FileBrowserOutcome, apply_file_browser_command,
    };
    use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;

    let mut hosts = ScreenHosts::default();
    let layout = hosts.file_browser(&("layout".to_owned(), 3));

    assert!(layout.shows_places);
    assert_eq!(layout.settings.display_mode, FileDisplayMode::VerticalList);

    let shading = hosts.file_browser(&("shading".to_owned(), 1));

    assert!(!shading.shows_places);
    assert_eq!(shading.settings.display_mode, FileDisplayMode::Thumbnails);
    assert_eq!(shading.settings.display_size_points, 64);

    let shown = RegionCommand::SetProperty {
        field: SOURCE_LIST_PATH.to_owned().into(),
        value: ShownValue::Flag(true),
        gesture: None,
    };

    assert_eq!(apply_file_browser_command(shading, &shown), FileBrowserOutcome::Changed);
    assert!(shading.shows_places);
}
