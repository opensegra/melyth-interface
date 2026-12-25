use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::app_windows::command_search_region::{QUERY_PATH, RESULTS_LIST, command_search_layout};
use melyth_interface::app_windows::dialog_windows::check_views_window::{RUNNING_PATH, VIEWS_LIST, check_views_layout};
use melyth_interface::app_windows::dialog_windows::proposal_window::{PART_PATH_PREFIX, PARTS_LIST, proposal_layout};
use melyth_interface::app_windows::dialog_windows::quadriflow_window::{
    MODE_PATH, quadriflow_defaults, quadriflow_layout,
};
use melyth_interface::app_windows::dialog_windows::report_banner_window::{BANNER_TEXT, report_banner_layout};
use melyth_interface::app_windows::dialog_windows::studio_light_windows::{LIGHTS_LIST, studio_light_chooser_layout};
use melyth_interface::panels::panel_row::{PanelRow, RegionLayout};

fn controls_of(rows: &[PanelRow], shown: &mut Vec<String>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } => shown.push(field.path().to_owned()),
            PanelRow::Operator { operation, label, .. } => shown.push(format!("{}={label}", operation.control_id())),
            PanelRow::Label { text, .. } if !text.is_empty() => shown.push(text.clone()),
            _ => controls_of(row.child_rows(), shown),
        }
    }
}

fn controls(layout: &RegionLayout) -> Vec<String> {
    let mut shown = Vec::new();

    for panel in layout.panels.iter() {
        controls_of(&panel.body, &mut shown);
    }

    shown
}

fn entry(id: &str, label: &str, picture: u64) -> ListedEntry {
    ListedEntry { id: id.to_owned(), label: label.to_owned(), detail: String::new(), enabled: true, picture }
}

#[test]
fn quadriflow_rows_follow_the_table_and_its_mode_condition() {
    let faces = controls(&quadriflow_layout(&quadriflow_defaults()));
    let ratio = controls(&quadriflow_layout(
        &quadriflow_defaults().with_value(MODE_PATH, ShownValue::Choice("RATIO".to_owned())),
    ));

    assert_eq!(
        faces,
        [
            "QuadriFlow Remesh",
            "use_mesh_symmetry",
            "use_preserve_sharp",
            "use_preserve_boundary",
            "preserve_attributes",
            "smooth_normals",
            "mode",
            "target_faces",
            "seed",
            "quadriflow.cancel=Cancel",
            "quadriflow.confirm=OK",
        ]
    );
    assert_eq!(ratio[7], "target_ratio");
}

#[test]
fn proposal_rows_name_each_part_and_count_the_chosen_ones() {
    let snapshot = AppWindowSnapshot::default()
        .with_list(PARTS_LIST, vec![entry("arm", "Arm", 0), entry("leg", "Leg", 2)])
        .with_value(&format!("{PART_PATH_PREFIX}arm"), ShownValue::Flag(true));
    let shown = controls(&proposal_layout(&snapshot));

    assert_eq!(shown[0], "proposal.part.arm");
    assert_eq!(shown[1], "proposal.part.leg");
    assert_eq!(shown[3], "proposal.dismiss=Dismiss");
    assert_eq!(shown[4], "proposal.add=Add 1 Part");
}

#[test]
fn studio_light_choices_fill_rows_of_four_and_say_when_none_are_installed() {
    let lights = (1..=5).map(|index| entry(&index.to_string(), &format!("Light {index}"), 0)).collect();
    let layout = studio_light_chooser_layout(&AppWindowSnapshot::default().with_list(LIGHTS_LIST, lights));
    let rows = &layout.panels[0].body;

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].child_rows().len(), 4);
    assert_eq!(controls(&layout)[4], "studio_light.choose.5=Light 5");
    assert_eq!(controls(&studio_light_chooser_layout(&AppWindowSnapshot::default())), ["No lights are installed."]);
}

#[test]
fn check_views_cards_fill_rows_of_three_and_the_footer_follows_the_running_state() {
    let views = (1..=4).map(|index| entry(&format!("view{index}"), &format!("View {index}"), 0)).collect();
    let snapshot = AppWindowSnapshot::default().with_list(VIEWS_LIST, views);
    let idle = controls(&check_views_layout(&snapshot));
    let running = controls(&check_views_layout(&snapshot.with_value(RUNNING_PATH, ShownValue::Flag(true))));

    assert_eq!(idle[0], "Check Views");
    assert_eq!(&idle[idle.len() - 2..], ["check.again=Check Again", "check.done=Done"]);
    assert!(running.contains(&"check.stop=Stop".to_owned()));
    assert!(running.contains(&"check.progress".to_owned()));
}

#[test]
fn command_search_lists_its_results_or_says_nothing_matches() {
    let typed = AppWindowSnapshot::default().with_value(QUERY_PATH, ShownValue::Text("cube".to_owned()));
    let found = typed.clone().with_list(RESULTS_LIST, vec![entry("add_cube", "Add Cube", 0)]);

    assert_eq!(controls(&command_search_layout(&typed)), ["cube|", "Nothing matches \u{201c}cube\u{201d}"]);
    assert_eq!(controls(&command_search_layout(&found)), ["cube|", "search.result.add_cube=Add Cube"]);
}

#[test]
fn the_report_banner_has_no_rows_without_a_report() {
    assert!(report_banner_layout(&AppWindowSnapshot::default()).panels.is_empty());
    assert_eq!(report_banner_layout(&AppWindowSnapshot::default().with_text(BANNER_TEXT, "Saved")).panels.len(), 1);
}
