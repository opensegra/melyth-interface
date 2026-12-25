use melyth_application::engine_connection::connect_application_engine;
use melyth_hosting::ffi_outliner::melyth_outliner_snapshot::outliner_popup_content;
use melyth_interface::outliner::outliner_context_menu::OutlinerPopup;
use melyth_interface::popup::menu_list_spec::{MenuListSpec, MenuRow};
use melyth_operators::select_core::engine::engine_core::Engine;

const SUBMENU_MARK: char = '\u{25b8}';

fn context_menu() -> MenuListSpec {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    outliner_popup_content(&*engine.published_snapshot(), &OutlinerPopup::of_menu("OUTLINER_MT_context_menu", None))
        .unwrap_or_else(|| panic!("the Outliner's context menu"))
}

fn labels_under(rows: &[MenuRow], found: &mut Vec<String>) {
    for row in rows {
        found.push(row.label.clone());
        labels_under(&row.submenu, found);
    }
}

#[test]
fn an_outliner_submenu_is_a_row_of_its_own_that_holds_its_items() {
    let menu = context_menu();
    let nested: Vec<&MenuRow> = menu.rows.iter().filter(|row| !row.submenu.is_empty()).collect();

    assert!(!nested.is_empty(), "a submenu is one row holding its own items, not items folded into the parent");
    assert!(
        nested.iter().any(|row| row.key == "OUTLINER_MT_context_menu_view"),
        "the View submenu is reached as a submenu, as the reference reaches it"
    );
}

#[test]
fn no_outliner_menu_label_names_a_character_the_interface_font_cannot_draw() {
    let menu = context_menu();
    let mut labels = Vec::new();

    labels_under(&menu.rows, &mut labels);

    let marked: Vec<&String> = labels.iter().filter(|label| label.contains(SUBMENU_MARK)).collect();

    assert!(labels.len() > 10, "the context menu lists its items");
    assert!(marked.is_empty(), "a breadcrumb arrow is geometry the region draws, never text in a label: {marked:?}");
}
