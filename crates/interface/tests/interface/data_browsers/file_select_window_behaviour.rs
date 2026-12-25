use std::collections::BTreeSet;
use std::time::Instant;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_foundation::file_browser_view::file_bookmarks::FileBookmarkMove;
use melyth_foundation::file_browser_view::file_browser_settings::FileBrowserSettings;
use melyth_foundation::file_browser_view::file_name_number::incremented_file_name;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::data_browsers::file_browser_commands::{
    BrowserSelectAll, FileBrowserCommand, SELECT_CANCEL, SELECT_EXECUTE,
};
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::melyth_file_browser_snapshot::{
    FileBrowserOutcome, apply_file_browser_command, file_browser_snapshot,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::view_state::file_browser_view_state::FileBrowserViewState;
use melyth_interface::view_state::file_select_operation::{
    FileSelectFlag, FileSelectFormat, FileSelectOperation, FileSelectRequest,
};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1000.0, height_points: 600.0, scroll_y_points: 0.0 };
const HOME: &str = "/work";
const INTERACTION_BUDGET_MILLISECONDS: f64 = 1.0;
const WINDOW_DRAW_BUDGET_MILLISECONDS: f64 = 2.0;
const TIMED_RUNS: usize = 21;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn selecting(operation: FileSelectOperation) -> FileBrowserViewState {
    let mut state = FileBrowserViewState::new(HOME, BTreeSet::new(), FileBrowserSettings::default());

    state.begin_file_select(FileSelectRequest::of_operation(operation));

    state
}

fn ran(command: FileBrowserCommand) -> RegionCommand {
    RegionCommand::RunOperator { operation: PressedOperation::FileBrowser(command) }
}

fn pressed(operator: OperatorId, choice: &str) -> RegionCommand {
    RegionCommand::RunOperator {
        operation: PressedOperation::Operator { operator, choice: OperatorChoice::parse_choice(choice) },
    }
}

fn region_of(state: &mut FileBrowserViewState, atlas: &mut GlyphAtlas) -> FileBrowserRegion {
    let mut region = FileBrowserRegion::new();

    region.adopt(file_browser_snapshot(state));
    region.laid_out(&VIEW, atlas);

    region
}

fn control_ids(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region.laid_out(&VIEW, atlas).hits.targets.iter().map(|target| target.control_id.clone()).collect()
}

fn median_milliseconds(mut timings: Vec<f64>) -> f64 {
    timings.sort_by(f64::total_cmp);

    timings[timings.len() / 2]
}

fn file_select_operations() -> Vec<(FileSelectOperation, &'static str, bool)> {
    vec![
        (FileSelectOperation::OpenProject, "Open", false),
        (FileSelectOperation::RecoverAutoSave, "Recover Auto Save", false),
        (FileSelectOperation::SaveProjectAs, "Save As", false),
        (FileSelectOperation::Link, "Link", true),
        (FileSelectOperation::Append, "Append", true),
        (FileSelectOperation::Import(FileSelectFormat::Obj), "Import Wavefront OBJ", true),
        (FileSelectOperation::Export(FileSelectFormat::Obj), "Export Wavefront OBJ", true),
        (FileSelectOperation::Import(FileSelectFormat::Ply), "Import PLY", true),
        (FileSelectOperation::Export(FileSelectFormat::Ply), "Export PLY", true),
        (FileSelectOperation::Import(FileSelectFormat::Stl), "Import STL", true),
        (FileSelectOperation::Export(FileSelectFormat::Stl), "Export STL", true),
        (FileSelectOperation::Import(FileSelectFormat::Usd), "Import USD", true),
        (FileSelectOperation::Export(FileSelectFormat::Usd), "Export USD", true),
        (FileSelectOperation::Import(FileSelectFormat::Alembic), "Import Alembic", true),
        (FileSelectOperation::Export(FileSelectFormat::Alembic), "Export Alembic", true),
        (FileSelectOperation::Import(FileSelectFormat::Fbx), "Import FBX", true),
        (FileSelectOperation::Import(FileSelectFormat::FbxLegacy), "Import FBX", true),
        (FileSelectOperation::Export(FileSelectFormat::Fbx), "Export FBX", true),
        (FileSelectOperation::Import(FileSelectFormat::Gltf), "Import glTF 2.0", true),
        (FileSelectOperation::Export(FileSelectFormat::Gltf), "Export glTF 2.0", true),
        (FileSelectOperation::Import(FileSelectFormat::MotionCapture), "Import BVH", true),
        (FileSelectOperation::Export(FileSelectFormat::MotionCapture), "Export BVH", true),
        (FileSelectOperation::Import(FileSelectFormat::Svg), "Import SVG as Curves", true),
        (FileSelectOperation::OpenText, "Open Text", false),
    ]
}

#[test]
fn every_file_select_operator_names_its_typed_operation() {
    for (operation, _, _) in file_select_operations() {
        let operator = operation.operator().unwrap_or(OperatorId::WM_SPLASH);

        assert_eq!(FileSelectOperation::of_operator(operator), Some(operation.clone()), "{}", operator.idname());
    }

    assert_eq!(FileSelectOperation::of_operator(OperatorId::FILE_REFRESH), None);
}

#[test]
fn each_file_select_opens_the_browser_with_execute_and_the_operator_s_label() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for (operation, title, shows_tool_props) in file_select_operations() {
        let mut state = selecting(operation.clone());
        let snapshot = file_browser_snapshot(&mut state);
        let mut region = region_of(&mut state, &mut atlas);
        let targets = region.laid_out(&VIEW, &mut atlas).hits.targets.clone();
        let execute = targets.iter().find(|target| target.control_id == SELECT_EXECUTE).ok_or("no execute button")?;

        assert_eq!(snapshot.select.as_ref().map(|select| select.action_title.as_str()), Some(title), "{title}");
        assert_eq!(execute.tooltip.as_deref(), Some(title), "{title}");
        assert!(targets.iter().any(|target| target.control_id == SELECT_CANCEL), "{title} has no Cancel");
        assert_eq!(snapshot.operator_panel.is_some(), shows_tool_props, "{title}");

        for flag in operation.flags() {
            assert!(targets.iter().any(|target| target.control_id == flag.path()), "{title} lacks {}", flag.label());
        }
    }

    Ok(())
}

#[test]
fn the_operator_panel_sits_right_of_the_files_above_the_execute_bar() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut state = selecting(FileSelectOperation::Link);
    let mut region = region_of(&mut state, &mut atlas);
    let targets = region.laid_out(&VIEW, &mut atlas).hits.targets.clone();
    let rect_of =
        |control_id: &str| targets.iter().find(|target| target.control_id == control_id).map(|target| target.rect);
    let relative = rect_of(&FileSelectFlag::RelativePath.path()).ok_or("no Relative Path row")?;
    let execute = rect_of(SELECT_EXECUTE).ok_or("no execute button")?;

    assert!(relative.x >= VIEW.width_points - 250.0, "the operator panel is not in the right-hand column");
    assert!(relative.max_y() < execute.y, "the operator panel runs into the execute bar");

    Ok(())
}

#[test]
fn execute_yields_the_chosen_path_and_cancel_closes() {
    let mut saving = selecting(FileSelectOperation::SaveProjectAs);

    assert_eq!(
        apply_file_browser_command(&mut saving, &ran(FileBrowserCommand::ExecuteSelect)),
        FileBrowserOutcome::FileSelected(vec![format!("{HOME}/untitled.melyth")])
    );

    let mut opening = selecting(FileSelectOperation::OpenProject);

    apply_file_browser_command(&mut opening, &ran(FileBrowserCommand::SetFilename("scene.blend".to_owned())));

    assert_eq!(
        apply_file_browser_command(&mut opening, &pressed(OperatorId::FILE_EXECUTE, "")),
        FileBrowserOutcome::FileSelected(vec![format!("{HOME}/scene.blend")])
    );
    assert_eq!(
        apply_file_browser_command(&mut opening, &pressed(OperatorId::FILE_CANCEL, "")),
        FileBrowserOutcome::SelectCancelled
    );
}

#[test]
fn an_export_names_its_file_with_the_format_s_extension() {
    let mut exporting = selecting(FileSelectOperation::Export(FileSelectFormat::Stl));

    apply_file_browser_command(&mut exporting, &ran(FileBrowserCommand::SetFilename("part".to_owned())));

    assert_eq!(
        apply_file_browser_command(&mut exporting, &ran(FileBrowserCommand::ExecuteSelect)),
        FileBrowserOutcome::FileSelected(vec![format!("{HOME}/part.stl")])
    );
}

#[test]
fn the_header_path_bar_and_places_rows_are_drawn_in_operator_mode() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut state = selecting(FileSelectOperation::Import(FileSelectFormat::Obj));
    let mut region = region_of(&mut state, &mut atlas);
    let shown = control_ids(&mut region, &mut atlas);

    for wanted in [
        "menu.FILEBROWSER_MT_view",
        "menu.FILEBROWSER_MT_select",
        OperatorId::FILE_PREVIOUS.idname(),
        OperatorId::FILE_NEXT.idname(),
        OperatorId::FILE_PARENT.idname(),
        OperatorId::FILE_REFRESH.idname(),
        OperatorId::FILE_DIRECTORY_NEW.idname(),
        OperatorId::FILE_BOOKMARK_ADD.idname(),
        "file_browser.directory",
        "file_browser.filter_search",
        "file_browser.display_type",
        "file_browser.use_filter",
    ] {
        assert!(shown.iter().any(|control_id| control_id == wanted), "{wanted} is not drawn");
    }

    Ok(())
}

#[test]
fn each_file_operator_press_becomes_its_typed_browser_command() {
    let presses = [
        (OperatorId::FILE_PREVIOUS, "", FileBrowserCommand::GoBack),
        (OperatorId::FILE_NEXT, "", FileBrowserCommand::GoForward),
        (OperatorId::FILE_PARENT, "", FileBrowserCommand::GoUp),
        (OperatorId::FILE_REFRESH, "", FileBrowserCommand::Refresh),
        (OperatorId::FILE_BOOKMARK_ADD, "", FileBrowserCommand::AddBookmark),
        (OperatorId::FILE_BOOKMARK_CLEANUP, "", FileBrowserCommand::CleanupBookmarks),
        (OperatorId::FILE_BOOKMARK_MOVE, "", FileBrowserCommand::MoveBookmark(FileBookmarkMove::Top)),
        (OperatorId::FILE_BOOKMARK_MOVE, "bottom", FileBrowserCommand::MoveBookmark(FileBookmarkMove::Bottom)),
        (OperatorId::FILE_BOOKMARK_MOVE, "up", FileBrowserCommand::MoveBookmark(FileBookmarkMove::Up)),
        (OperatorId::FILE_BOOKMARK_MOVE, "down", FileBrowserCommand::MoveBookmark(FileBookmarkMove::Down)),
        (OperatorId::FILE_RESET_RECENT, "", FileBrowserCommand::ResetRecent),
        (OperatorId::FILE_HIDEDOT, "", FileBrowserCommand::ToggleHiddenFiles),
        (OperatorId::FILE_FILENUM, "", FileBrowserCommand::IncrementFilename(1)),
        (OperatorId::FILE_FILENUM, "increment_-1", FileBrowserCommand::IncrementFilename(-1)),
        (OperatorId::FILE_SELECT_ALL, "", FileBrowserCommand::SelectAll(BrowserSelectAll::Toggle)),
        (OperatorId::FILE_SELECT_ALL, "select", FileBrowserCommand::SelectAll(BrowserSelectAll::Select)),
        (OperatorId::FILE_SELECT_ALL, "deselect", FileBrowserCommand::SelectAll(BrowserSelectAll::Deselect)),
        (OperatorId::FILE_SELECT_ALL, "invert", FileBrowserCommand::SelectAll(BrowserSelectAll::Invert)),
        (OperatorId::FILE_DIRECTORY_NEW, "", FileBrowserCommand::NewFolder),
        (OperatorId::FILE_RENAME, "", FileBrowserCommand::StartRename),
        (OperatorId::FILE_DELETE, "", FileBrowserCommand::Delete),
        (OperatorId::FILE_EXECUTE, "", FileBrowserCommand::ExecuteSelect),
        (OperatorId::FILE_CANCEL, "", FileBrowserCommand::CancelSelect),
    ];

    for (operator, choice, expected) in presses {
        assert_eq!(
            FileBrowserCommand::of_region_command(&pressed(operator, choice)),
            Some(expected),
            "{}.{choice}",
            operator.idname()
        );
    }

    assert_eq!(FileBrowserCommand::of_region_command(&pressed(OperatorId::WM_SPLASH, "")), None);
}

#[test]
fn bookmarks_recent_hidden_and_file_numbers_change_the_browser_state() {
    let mut state = selecting(FileSelectOperation::SaveProjectAs);

    state.bookmarks = vec!["/elsewhere".to_owned(), HOME.to_owned()];
    state.recent_files = vec!["/elsewhere/scene.melyth".to_owned()];

    let hidden_before = state.settings.shows_hidden;

    apply_file_browser_command(&mut state, &pressed(OperatorId::FILE_BOOKMARK_MOVE, ""));
    apply_file_browser_command(&mut state, &pressed(OperatorId::FILE_RESET_RECENT, ""));
    apply_file_browser_command(&mut state, &pressed(OperatorId::FILE_HIDEDOT, ""));
    apply_file_browser_command(&mut state, &pressed(OperatorId::FILE_FILENUM, ""));

    assert_eq!(state.bookmarks, vec![HOME.to_owned(), "/elsewhere".to_owned()]);
    assert!(state.recent_files.is_empty());
    assert_eq!(state.settings.shows_hidden, !hidden_before);
    assert_eq!(state.select.as_ref().map(|select| select.filename.as_str()), Some("untitled1.melyth"));
}

#[test]
fn a_file_number_moves_as_the_reference_s_sequence_encoding_does() {
    let cases = [
        ("untitled.melyth", 1, "untitled1.melyth"),
        ("untitled.melyth", -1, "untitled.melyth"),
        ("shot009.png", 1, "shot010.png"),
        ("shot10.png", -1, "shot9.png"),
        ("take_01.abc", -5, "take_00.abc"),
        ("v2_final.obj", 1, "v3_final.obj"),
    ];

    for (name, increment, expected) in cases {
        assert_eq!(incremented_file_name(name, increment), expected, "{name} {increment:+}");
    }
}

#[test]
fn an_operator_flag_toggles_through_its_typed_command_and_reaches_both_areas() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut state = selecting(FileSelectOperation::Append);
    let mut first = region_of(&mut state, &mut atlas);
    let mut second = region_of(&mut state, &mut atlas);
    let path = FileSelectFlag::FakeUser.path();
    let set = RegionCommand::SetProperty { field: path.clone().into(), value: ShownValue::Flag(true), gesture: None };

    assert_eq!(
        FileBrowserCommand::of_region_command(&set),
        Some(FileBrowserCommand::SetOperatorFlag { flag: FileSelectFlag::FakeUser, shown: true })
    );
    assert_eq!(apply_file_browser_command(&mut state, &set), FileBrowserOutcome::Changed);
    assert!(state.select_properties.fake_user);

    first.note_painted();
    second.note_painted();

    let snapshot = file_browser_snapshot(&mut state);

    for region in [&mut first, &mut second] {
        region.adopt(snapshot.clone());

        let flags = region.snapshot().operator_panel.as_ref().map(|panel| panel.flags.clone()).unwrap_or_default();

        assert!(region.needs_paint());
        assert!(flags.iter().any(|flag| flag.path == path && flag.shown));
        assert!(control_ids(region, &mut atlas).contains(&path));
    }

    Ok(())
}

#[test]
fn a_format_setting_changes_the_export_and_restore_defaults_brings_it_back() {
    let mut state = selecting(FileSelectOperation::Export(FileSelectFormat::Gltf));
    let set = RegionCommand::SetProperty {
        field: "file_browser.format.export_format".to_owned().into(),
        value: ShownValue::Choice("GLTF_SEPARATE".to_owned()),
        gesture: None,
    };
    let starting = state.format_settings.clone();
    let name_of = |state: &FileBrowserViewState| state.select.as_ref().map(|select| select.filename.clone());

    assert!(starting.is_some());
    assert_eq!(apply_file_browser_command(&mut state, &set), FileBrowserOutcome::Changed);
    assert_ne!(state.format_settings, starting);
    assert!(name_of(&state).is_some_and(|name| name.ends_with(".gltf")));

    let restore = pressed(OperatorId::WM_OPERATOR_DEFAULTS, "");

    assert_eq!(apply_file_browser_command(&mut state, &restore), FileBrowserOutcome::Changed);
    assert_eq!(state.format_settings, starting);
    assert!(name_of(&state).is_some_and(|name| name.ends_with(".glb")));
}

#[test]
fn the_operator_mode_window_meets_the_draw_and_interaction_budgets() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut state = selecting(FileSelectOperation::Link);
    let mut region = region_of(&mut state, &mut atlas);
    let press = RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() };

    let draws = (0..TIMED_RUNS)
        .map(|_| {
            region.forget_painting();

            let started = Instant::now();

            region.laid_out(&VIEW, &mut atlas);

            started.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    let interactions = (0..TIMED_RUNS)
        .map(|_| {
            let started = Instant::now();
            let reply = region.respond(&press);
            let command = reply.commands.first().and_then(FileBrowserCommand::of_region_command);
            let elapsed = started.elapsed().as_secs_f64() * 1000.0;

            assert_eq!(command, Some(FileBrowserCommand::ExecuteSelect));

            elapsed
        })
        .collect();
    let draw_milliseconds = median_milliseconds(draws);
    let interaction_milliseconds = median_milliseconds(interactions);

    println!("operator-mode browser: draw {draw_milliseconds:.3} ms, press {interaction_milliseconds:.3} ms");
    assert!(draw_milliseconds < WINDOW_DRAW_BUDGET_MILLISECONDS);
    assert!(interaction_milliseconds < INTERACTION_BUDGET_MILLISECONDS);

    Ok(())
}
