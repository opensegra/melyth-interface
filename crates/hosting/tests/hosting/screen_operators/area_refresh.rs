use melyth_application::engine_host::started_engine_host;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::ffi_screen::melyth_screen_refresh::refresh_area_values;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::outliner::outliner_operator::OutlinerOperator;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_area_tree::{ScreenAreaFrame, ScreenEditor};
use melyth_interface::view_state::melyth_screen_hosts::{AreaKey, SavedOutlinerView, ScreenHosts};
use melyth_interface_draw::point_rect::PointRect;

fn search_key() -> RegionEvent {
    RegionEvent::KeyPressed {
        key: "f".to_owned(),
        modifiers: KeyModifiers { command: true, ..KeyModifiers::default() },
    }
}

fn typed_refreshes(area: &mut ScreenArea, text: &str) -> bool {
    area.respond(&RegionEvent::TextTyped { text: text.to_owned() }).commands.iter().any(|command| {
        matches!(command.run_operation(), Some(PressedOperation::Outliner(OutlinerOperator::RefreshView)))
    })
}

#[test]
fn a_forgotten_outliner_reads_again_without_dropping_the_search_being_typed() {
    let mut melyth = MelythEngine::started(started_engine_host(0));
    let mut hosts = ScreenHosts::default();
    let key: AreaKey = ("layout".to_owned(), -3);
    let placed = ScreenAreaFrame {
        id: -3,
        editor: ScreenEditor::Outliner { display: "viewLayer".to_owned() },
        rect: PointRect::new(0.0, 0.0, 300.0, 400.0),
        meets_window_top: false,
    };
    let mut area = ScreenArea::new(&placed, 1.0, "");

    hosts.outliner_saved.insert("layout".to_owned(), SavedOutlinerView::default());
    refresh_area_values(&mut melyth, &mut area, 1, None, &mut hosts, &key);
    area.respond(&search_key());

    assert!(typed_refreshes(&mut area, "Cu"));

    area.read_revision = None;
    refresh_area_values(&mut melyth, &mut area, 2, None, &mut hosts, &key);

    assert!(typed_refreshes(&mut area, "b"), "the outliner forgot the search it was editing");
}
