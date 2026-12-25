use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::data_browsers::file_browser_commands::{
    FILENAME_PATH, FileBrowserCommand, SELECT_CANCEL, SELECT_EXECUTE,
};
use melyth_interface::data_browsers::file_browser_region::FileBrowserRegion;
use melyth_interface::data_browsers::file_browser_snapshot::{BrowserEntry, FileBrowserSnapshot, FileSelectBar};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 900.0, height_points: 600.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn selecting(filename: &str, overwrites: bool) -> FileBrowserSnapshot {
    FileBrowserSnapshot {
        directory: "/work".to_owned(),
        thumbnail_points: 96.0,
        shows_places: true,
        shows_path_bar: true,
        entries: vec![BrowserEntry {
            path: "/work/cube.obj".to_owned(),
            name: "cube.obj".to_owned(),
            icon: "FILE_3D".to_owned(),
            ..BrowserEntry::default()
        }],
        select: Some(FileSelectBar {
            action_title: "Export OBJ".to_owned(),
            filename: filename.to_owned(),
            names_file: true,
            overwrites,
        }),
        ..FileBrowserSnapshot::default()
    }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: KeyModifiers::default() }
}

fn parsed(commands: &[RegionCommand]) -> Vec<FileBrowserCommand> {
    commands.iter().filter_map(FileBrowserCommand::of_region_command).collect()
}

fn target_of(region: &mut FileBrowserRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<HitTarget> {
    region.laid_out(&VIEW, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

fn centre(target: &HitTarget) -> RegionPoint {
    RegionPoint { x: target.rect.x + 0.5 * target.rect.width, y: target.rect.y + 0.5 * target.rect.height }
}

#[test]
fn a_file_select_shows_the_file_name_cancel_and_action_along_the_bottom() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = FileBrowserRegion::new();

    region.adopt(selecting("cube.obj", false));

    let field = target_of(&mut region, &mut atlas, FILENAME_PATH).ok_or("no file name field")?;
    let cancel = target_of(&mut region, &mut atlas, SELECT_CANCEL).ok_or("no cancel button")?;
    let action = target_of(&mut region, &mut atlas, SELECT_EXECUTE).ok_or("no action button")?;

    assert!(field.rect.max_y() <= VIEW.height_points && field.rect.y > VIEW.height_points - 40.0);
    assert!(field.rect.max_x() < cancel.rect.x && cancel.rect.max_x() < action.rect.x);
    assert_eq!(action.tooltip.as_deref(), Some("Export OBJ"));

    Ok(())
}

#[test]
fn an_existing_name_turns_the_action_into_overwrite() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = FileBrowserRegion::new();

    region.adopt(selecting("cube.obj", true));

    let action = target_of(&mut region, &mut atlas, SELECT_EXECUTE).ok_or("no action button")?;

    assert_eq!(action.tooltip.as_deref(), Some("Overwrite"));

    Ok(())
}

#[test]
fn return_runs_the_action_and_escape_cancels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = FileBrowserRegion::new();

    region.adopt(selecting("cube.obj", false));
    region.laid_out(&VIEW, &mut atlas);

    assert_eq!(parsed(&region.respond(&key("return")).commands), vec![FileBrowserCommand::ExecuteSelect]);
    assert_eq!(parsed(&region.respond(&key("escape")).commands), vec![FileBrowserCommand::CancelSelect]);

    Ok(())
}

#[test]
fn return_in_the_file_name_sets_it_and_runs_the_action() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = FileBrowserRegion::new();

    region.adopt(selecting("", false));

    let field = target_of(&mut region, &mut atlas, FILENAME_PATH).ok_or("no file name field")?;
    let at = centre(&field);

    region.respond(&RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    region.laid_out(&VIEW, &mut atlas);
    region.respond(&RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
    region.respond(&RegionEvent::TextTyped { text: "sphere.obj".to_owned() });

    let committed = parsed(&region.respond(&key("return")).commands);

    assert_eq!(
        committed,
        vec![FileBrowserCommand::SetFilename("sphere.obj".to_owned()), FileBrowserCommand::ExecuteSelect]
    );

    Ok(())
}
