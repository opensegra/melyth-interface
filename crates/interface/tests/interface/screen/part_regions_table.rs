use std::collections::BTreeSet;
use std::path::PathBuf;

use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::screen::melyth_screen_tree::other_screen_editor_of;
use melyth_interface::screen::part_region_factory::region_frames_of;
use melyth_interface::screen::screen_area_tree::ScreenEditor;
use melyth_screen_values::screen_layout::editor_kind::EditorFamily;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

const TABLE_PATH: &str = "apps/melyth/docs/map/melyth-part-regions.tsv";
const HEADER_LINE: &str = "space\tregion\tfamily\tscreen_editor";

fn table_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..").join(TABLE_PATH)
}

fn every_screen_editor() -> Vec<ScreenEditor> {
    let mut editors = vec![
        ScreenEditor::Viewport,
        ScreenEditor::Properties { tab: "object".to_owned() },
        ScreenEditor::Outliner { display: "view_layer".to_owned() },
        ScreenEditor::Timeline,
        ScreenEditor::TopBar,
        ScreenEditor::StatusBar,
        ScreenEditor::Preferences,
    ];

    editors.extend(OtherEditor::ALL_CASES.into_iter().filter_map(other_screen_editor_of));

    editors
}

fn reference_space_of(editor: &ScreenEditor) -> Option<&'static str> {
    match editor {
        ScreenEditor::TopBar => Some("TOPBAR"),
        ScreenEditor::StatusBar => Some("STATUSBAR"),
        _ => editor.family().editor_family().and_then(EditorFamily::space),
    }
}

fn variant_name(editor: &ScreenEditor) -> String {
    let shown = format!("{editor:?}");

    shown.split([' ', '{']).next().unwrap_or_default().to_owned()
}

fn written_table() -> String {
    let mut rows = BTreeSet::new();

    for editor in every_screen_editor() {
        let Some(space) = reference_space_of(&editor) else {
            continue;
        };

        for frame in region_frames_of(&editor, "", None).frames() {
            rows.insert(format!(
                "{space}\t{}\t{}\t{}",
                frame.region.reference_name(),
                editor.family().name(),
                variant_name(&editor)
            ));
        }
    }

    let mut table = String::from(HEADER_LINE);

    for row in rows {
        table.push('\n');
        table.push_str(&row);
    }

    table.push('\n');

    table
}

#[test]
fn the_part_regions_table_matches_the_region_frames_of_every_editor() {
    let table = written_table();

    if std::env::var_os("MELYTH_WRITE_SNAPSHOTS").is_some() {
        std::fs::write(table_file(), &table).unwrap_or_else(|error| panic!("write {TABLE_PATH}: {error}"));
    }

    let kept = std::fs::read_to_string(table_file()).unwrap_or_else(|error| panic!("read {TABLE_PATH}: {error}"));

    assert_eq!(kept, table, "{TABLE_PATH} is stale: rerun with MELYTH_WRITE_SNAPSHOTS=1");
}

#[test]
fn the_top_bar_and_the_status_bar_draw_in_one_header_region() {
    for editor in [ScreenEditor::TopBar, ScreenEditor::StatusBar] {
        let regions: Vec<RegionType> =
            region_frames_of(&editor, "", None).frames().iter().map(|frame| frame.region).collect();

        assert_eq!(regions, [RegionType::Header], "{editor:?} draws in the regions the record shows");
    }
}
