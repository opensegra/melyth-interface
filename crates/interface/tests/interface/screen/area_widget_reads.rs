use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::data_owner::JOBS_OWNER;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::editor_part::{BrowserMode, EditorPart, GraphMode, ImageMode};
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::screen_area_tree::{ScreenAreaTree, ScreenEditor};
use melyth_interface::tree::read_keys::{PROJECT_MODE, any_block, any_owner, read_matches};

const WINDOW_WIDTH_POINTS: f32 = 1200.0;
const WINDOW_HEIGHT_POINTS: f32 = 800.0;
const PIXELS_PER_POINT: f32 = 2.0;
const VIEWPORT_AREA: i64 = 1;

fn painted_viewport() -> (InterfaceScreen, GlyphAtlas) {
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)
        .unwrap_or_else(|error| panic!("the interface font reads: {error}"));
    let mut screen = InterfaceScreen::new(WINDOW_WIDTH_POINTS, WINDOW_HEIGHT_POINTS, PIXELS_PER_POINT);

    screen.show("layout", Some(ScreenAreaTree::Area { id: VIEWPORT_AREA, editor: ScreenEditor::Viewport }));
    screen.painted_groups(&mut atlas);
    screen.note_painted();

    (screen, atlas)
}

#[test]
fn every_control_of_an_area_sits_in_a_shown_region_and_reads_keys() {
    let (screen, _) = painted_viewport();
    let area = screen.shown_area(VIEWPORT_AREA).expect("the viewport area is shown");
    let tree = area.widget_tree();
    let regions: Vec<_> = tree.regions().collect();

    assert!(!area.targets().is_empty());

    for target in area.targets() {
        let widget = tree.widgets().iter().find(|widget| widget.place.control_id == target.control_id);
        let widget = widget.unwrap_or_else(|| panic!("{} is not on the area's tree", target.control_id));

        assert!(!widget.reads.is_empty(), "{} reads no key", target.control_id);
        assert!(regions.contains(&widget.place.region));
    }

    for region in regions {
        assert!(tree.widgets().iter().any(|widget| widget.place.region == region), "{region:?} holds no widget");
    }
}

#[test]
fn a_key_reaches_the_area_only_when_one_of_its_widgets_reads_it() {
    let (mut screen, _) = painted_viewport();
    let jobs = DataKey::of(JOBS_OWNER, DataField::Jobs);

    if let Some(read) = screen.shown_area_mut(VIEWPORT_AREA) {
        read.read_revision = Some(0);
    }

    screen.note_readers_changed();

    let area = screen.shown_area(VIEWPORT_AREA).expect("the viewport area is shown");

    assert!(area.reads_key(PROJECT_MODE));
    assert!(!area.reads_key(jobs));
    assert!(screen.areas_reading(&[PROJECT_MODE]).contains(&VIEWPORT_AREA));
    assert!(!screen.areas_reading(&[jobs]).contains(&VIEWPORT_AREA));
}

#[test]
fn a_turn_with_no_changed_key_and_no_asked_area_reaches_no_area() {
    let (mut screen, _) = painted_viewport();
    let no_keys: [DataKey; 0] = [];

    if let Some(read) = screen.shown_area_mut(VIEWPORT_AREA) {
        read.read_revision = Some(0);
    }

    screen.note_readers_changed();
    screen.note_area_read(VIEWPORT_AREA);

    assert!(screen.areas_reading(&no_keys).is_empty());

    screen.ask_area(VIEWPORT_AREA);

    assert_eq!(screen.areas_reading(&no_keys).into_iter().collect::<Vec<_>>(), vec![VIEWPORT_AREA]);
    assert!(screen.areas_reading(&no_keys).is_empty(), "an asked area is delivered once");
}

#[test]
fn a_frame_with_no_change_paints_nothing_and_a_hover_repaints_only_its_widgets() {
    let (mut screen, mut atlas) = painted_viewport();

    assert!(screen.painted_groups(&mut atlas).is_unchanged());

    let shown = screen.shown_area(VIEWPORT_AREA).expect("the viewport area is shown");
    let every_widget = shown.widget_tree().widgets().len();
    let target = shown.targets().into_iter().next().expect("the viewport shows a control");
    let point = RegionPoint { x: target.rect.x + 1.0, y: target.rect.y + 1.0 };

    screen.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });

    let hovered = screen.painted_groups(&mut atlas);

    assert!(hovered.changed.len() < every_widget, "a hover repainted the whole area");
}

#[test]
fn a_wildcard_read_matches_only_the_owners_it_names() {
    let block_mode = DataKey::of(7, DataField::Mode);

    assert!(read_matches(any_block(DataField::Mode), block_mode));
    assert!(!read_matches(any_block(DataField::Mode), PROJECT_MODE));
    assert!(read_matches(any_owner(DataField::Mode), PROJECT_MODE));
    assert!(!read_matches(any_owner(DataField::Selection), block_mode));
}

#[test]
fn one_part_per_space_type_holds_its_modes() {
    let uv = AreaFamily::Uv.part();
    let drivers = AreaFamily::Animation(AnimationEditorKind::Drivers).part();
    let assets = AreaFamily::AssetBrowser.part();

    assert_eq!(uv, EditorPart::Image(ImageMode::Uv));
    assert_eq!(uv.name(), AreaFamily::Image.part().name());
    assert_eq!(drivers, EditorPart::Graph(GraphMode::Drivers));
    assert_eq!(drivers.name(), AreaFamily::Animation(AnimationEditorKind::Graph).part().name());
    assert_eq!(assets, EditorPart::FileBrowser(BrowserMode::Assets));
    assert_ne!(AreaFamily::Animation(AnimationEditorKind::DopeSheet).part().name(), drivers.name());
}
