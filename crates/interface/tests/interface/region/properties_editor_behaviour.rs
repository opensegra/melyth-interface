use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
use std::collections::HashMap;
use std::time::Instant;

use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::panels::panel_tables::panels_of_tab;
use melyth_interface::region::properties_editor::{PropertiesEditor, TabReport};
use melyth_interface::region::properties_navigation::{
    ContextCrumb, NavigationTab, PropertiesNavigation, SWIFTUI_HOST_DRAWN_TABS,
};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REVISION: u64 = 7;
const SWITCH_BUDGET_MICROS: f64 = 500.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn tab(id: &str, title: &str, icon: &str) -> NavigationTab {
    NavigationTab {
        tab: PropertiesTab::of_id(id).unwrap_or(PropertiesTab::Tool),
        id: id.to_owned(),
        title: title.to_owned(),
        icon: icon.to_owned(),
        dimmed: false,
        crumbs: vec![ContextCrumb { title: "Scene".to_owned(), icon: "SCENE_DATA".to_owned() }],
    }
}

fn scene_navigation() -> PropertiesNavigation {
    PropertiesNavigation {
        groups: vec![
            vec![tab("tool", "Tool", "TOOL_SETTINGS")],
            vec![
                tab("render", "Render", "SCENE"),
                tab("output", "Output", "OUTPUT"),
                tab("viewLayer", "View Layer", "RENDERLAYERS"),
                tab("scene", "Scene", "SCENE_DATA"),
                tab("world", "World", "WORLD"),
            ],
            vec![tab("object", "Object", "OBJECT_DATA")],
        ]
        .into_iter()
        .map(Into::into)
        .collect(),
        rail_width_points: 44.0,
        context_height_points: 26.0,
        rail_on_right: false,
    }
}

fn editor_showing_render() -> PropertiesEditor {
    let mut editor = PropertiesEditor::new(360.0, 900.0);

    editor.set_navigation(Some(scene_navigation()));
    editor.request_tab("render");
    editor.show_tab("render");

    editor
}

fn adopt_empty_values(editor: &mut PropertiesEditor) {
    if let Some(region) = editor.active_panels_mut()
        && region.needs_values(REVISION)
    {
        region.adopt_values(REVISION, HashMap::new());
    }
}

fn press_at(x: f32, y: f32) -> RegionEvent {
    RegionEvent::PointerPressed {
        point: RegionPoint { x, y },
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn count_icons(editor: &mut PropertiesEditor, atlas: &mut GlyphAtlas, icon: &str) -> usize {
    editor
        .draw_list(atlas)
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::Icon(mark) if mark.icon == icon))
        .count()
}

#[test]
fn a_rail_click_switches_the_tab_inside_the_region_and_reports_the_choice() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();

    adopt_empty_values(&mut editor);
    editor.draw_list(&mut atlas);
    editor.take_report();

    let output_slot = editor.elements().into_iter().find(|target| target.control_id == "tab.output");
    let output_rect = output_slot.map(|target| target.rect).ok_or("the rail has an output tab")?;
    let reply = editor.respond(&press_at(output_rect.x + 2.0, output_rect.y + 2.0));

    assert!(reply.redraw);
    assert_eq!(editor.shown_tab(), "output");
    assert_eq!(editor.take_report(), Some(TabReport { shown: "output".to_owned(), chosen: Some("output".to_owned()) }));
    assert_eq!(editor.take_report(), None);
    assert_eq!(count_icons(&mut editor, &mut atlas, "OUTPUT"), 1);
    assert!(editor.active_panels_mut().is_some_and(|region| region.needs_values(REVISION)));

    Ok(())
}

#[test]
fn every_tab_has_rust_content_and_control_tab_cycles() -> TestOutcome {
    let mut editor = editor_showing_render();
    let control_tab = RegionEvent::KeyPressed {
        key: "tab".to_owned(),
        modifiers: KeyModifiers { control: true, ..KeyModifiers::default() },
    };

    editor.show_tab("object");
    assert!(editor.active_panels_mut().is_some());
    editor.respond(&control_tab);
    assert_eq!(editor.shown_tab(), "tool");
    assert!(!editor.request_tab("render"));
    assert!(editor.request_tab("world"));
    assert_eq!(editor.chosen_tab(), "world");

    Ok(())
}

#[test]
fn a_host_limited_editor_leaves_other_tabs_to_the_host() {
    let mut editor = editor_showing_render();

    editor.limit_drawn_tabs(&SWIFTUI_HOST_DRAWN_TABS);
    editor.show_tab("object");
    assert!(editor.active_panels_mut().is_none());
    editor.show_tab("world");
    assert!(editor.active_panels_mut().is_some());
}

#[test]
fn switching_between_two_laid_out_tabs_stays_under_half_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();
    let repeat_count = 200_u32;

    for tab in ["render", "output", "render"] {
        editor.show_tab(tab);
        adopt_empty_values(&mut editor);
        editor.draw_list(&mut atlas);
        editor.note_painted();
    }

    let started = Instant::now();
    let mut item_count = 0;

    for index in 0..repeat_count {
        let tab = if index % 2 == 0 { "output" } else { "render" };

        editor.show_tab(tab);
        adopt_empty_values(&mut editor);
        item_count = editor.draw_list(&mut atlas).items.len();
        editor.note_painted();
    }

    let average_micros = started.elapsed().as_secs_f64() * 1.0e6 / f64::from(repeat_count);

    println!("properties tab switch: {item_count} draw items, {average_micros:.1} us per switch and compose");
    assert!(item_count > 0);
    assert!(average_micros < SWITCH_BUDGET_MICROS, "a tab switch took {average_micros:.1} us");

    Ok(())
}

fn panel_titles_of(editor: &mut PropertiesEditor, atlas: &mut GlyphAtlas) -> Vec<String> {
    adopt_empty_values(editor);
    editor.draw_list(atlas);

    editor
        .active_panels_mut()
        .map(|region| region.panel_titles().into_iter().map(str::to_owned).collect())
        .unwrap_or_default()
}

#[test]
fn typing_in_the_header_search_leaves_only_the_named_panels() -> TestOutcome {
    use melyth_interface::hit_path::region_event::RegionCommand;
    use melyth_interface::region::properties_header::SEARCH_CONTROL_ID;

    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();
    let all_titles = panel_titles_of(&mut editor, &mut atlas);
    let search = editor.elements().into_iter().find(|target| target.control_id == SEARCH_CONTROL_ID);
    let search_rect = search.map(|target| target.rect).ok_or("the header has a search field")?;
    let started = editor.respond(&press_at(search_rect.x + 30.0, search_rect.y + 5.0));

    assert!(started.commands.contains(&RegionCommand::StartTextEditing { control_id: SEARCH_CONTROL_ID.to_owned() }));

    editor.respond(&RegionEvent::TextTyped { text: "color management".to_owned() });

    let filtered = panel_titles_of(&mut editor, &mut atlas);

    assert!(filtered.len() < all_titles.len(), "{filtered:?} against {all_titles:?}");
    assert!(filtered.iter().any(|title| title == "Color Management"), "{filtered:?}");

    let tab_alpha = |editor: &mut PropertiesEditor, atlas: &mut GlyphAtlas, icon: &str| {
        editor.draw_list(atlas).items.iter().find_map(|drawn| match drawn {
            DrawItem::Icon(mark) if mark.icon == icon => Some(mark.tint.alpha),
            _ => None,
        })
    };

    assert!(
        tab_alpha(&mut editor, &mut atlas, "WORLD").is_some_and(|alpha| (alpha - 0.5).abs() < 0.001),
        "World has no match"
    );
    assert!(tab_alpha(&mut editor, &mut atlas, "SCENE").is_some_and(|alpha| alpha > 0.9), "Render has the match");

    let ended =
        editor.respond(&RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() });

    assert!(ended.commands.contains(&RegionCommand::EndTextEditing));
    assert_eq!(editor.search_query(), "");
    assert_eq!(panel_titles_of(&mut editor, &mut atlas), all_titles);

    let editor_type = editor.elements().into_iter().find(|target| target.control_id.ends_with("editor_type"));
    let editor_type_rect = editor_type.map(|target| target.rect).ok_or("the header has an editor type button")?;
    let menu = editor.respond(&press_at(editor_type_rect.x + 4.0, editor_type_rect.y + 4.0));

    assert!(matches!(
        menu.commands.first(),
        Some(RegionCommand::RunOperator { operation }) if operation.opens_editor_type_menu()
    ));

    Ok(())
}

#[test]
fn a_hover_change_keeps_the_controls_pressable_until_the_next_draw() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();

    adopt_empty_values(&mut editor);
    editor.draw_list(&mut atlas);

    let region = editor.active_panels_mut().ok_or("the render tab shows no panels")?;
    let first = region.targets().first().ok_or("the render tab has no controls")?;
    let point = RegionPoint { x: first.rect.x + 0.5 * first.rect.width, y: first.rect.y + 0.5 * first.rect.height };

    region.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() });

    assert!(region.targets().iter().any(|target| target.rect.contains(point)));

    Ok(())
}

#[test]
fn a_redraw_measures_the_header_once_and_a_search_asks_for_new_items() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();

    adopt_empty_values(&mut editor);
    editor.draw_list(&mut atlas);

    let first = editor.header_item_builds();

    assert_eq!(first, 1, "the header's items are built once for the first layout");

    editor.forget_painting();
    editor.draw_list(&mut atlas);

    assert_eq!(editor.header_item_builds(), first, "a redraw built the header's item list again");

    editor.set_search_query("bevel".to_owned());
    editor.draw_list(&mut atlas);

    assert_eq!(editor.header_item_builds(), first + 1, "a typed search left the header showing the old query");

    Ok(())
}

#[test]
fn scrolling_the_panels_does_not_rebuild_their_layout() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();

    adopt_empty_values(&mut editor);
    editor.draw_list(&mut atlas);

    let built = editor.active_panels_mut().map(|region| region.layouts_built()).unwrap_or_default();

    assert!(built >= 1, "the first draw lays the panels out once");

    editor.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 200.0, y: 500.0 },
        delta_x_points: 0.0,
        delta_y_points: -40.0,
    });
    editor.draw_list(&mut atlas);

    let after = editor.active_panels_mut().map(|region| region.layouts_built()).unwrap_or_default();

    assert_eq!(after, built, "a scroll rebuilt the panel layout although only the offset moved");

    Ok(())
}

const SHORT_EDITOR_HEIGHT_POINTS: f32 = 150.0;

fn short_editor_showing_render() -> PropertiesEditor {
    let mut editor = PropertiesEditor::new(360.0, SHORT_EDITOR_HEIGHT_POINTS);

    editor.set_navigation(Some(scene_navigation()));
    editor.request_tab("render");
    editor.show_tab("render");

    editor
}

fn tab_rect(editor: &mut PropertiesEditor, atlas: &mut GlyphAtlas, control_id: &str) -> Option<PointRect> {
    editor.draw_list(atlas);
    editor.elements().into_iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn rail_wheel(by_points: f32) -> RegionEvent {
    RegionEvent::Scrolled { point: RegionPoint { x: 20.0, y: 80.0 }, delta_x_points: 0.0, delta_y_points: -by_points }
}

#[test]
fn a_wheel_over_the_tab_rail_scrolls_the_cut_off_tabs_into_reach_and_clamps() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = short_editor_showing_render();
    let resting_first = tab_rect(&mut editor, &mut atlas, "tab.tool").ok_or("the rail has a tool tab")?;
    let resting_last = tab_rect(&mut editor, &mut atlas, "tab.object").ok_or("the rail has an object tab")?;

    assert!(
        resting_last.max_y() > SHORT_EDITOR_HEIGHT_POINTS,
        "seven tabs do not fit a 150-point editor, so the lower ones start out of reach"
    );
    assert!(editor.respond(&rail_wheel(40.0)).redraw);

    let lifted_first = tab_rect(&mut editor, &mut atlas, "tab.tool").ok_or("the rail has a tool tab")?;
    let lifted_last = tab_rect(&mut editor, &mut atlas, "tab.object").ok_or("the rail has an object tab")?;

    assert_eq!(lifted_first.y, resting_first.y - 40.0, "the hit targets move with the icons");
    assert_eq!(lifted_last.y, resting_last.y - 40.0);
    assert_eq!(lifted_first.x, resting_first.x, "the rail scrolls only up and down");

    editor.respond(&rail_wheel(4000.0));

    let furthest_last = tab_rect(&mut editor, &mut atlas, "tab.object").ok_or("the rail has an object tab")?;

    assert_eq!(
        furthest_last.max_y(),
        SHORT_EDITOR_HEIGHT_POINTS,
        "the rail stops with its last tab against the bottom edge"
    );
    assert!(!editor.respond(&rail_wheel(4000.0)).redraw, "the rail clamps at its far end");

    editor.respond(&rail_wheel(-4000.0));

    assert_eq!(tab_rect(&mut editor, &mut atlas, "tab.tool").map(|rect| rect.y), Some(resting_first.y));
    assert!(!editor.respond(&rail_wheel(-4000.0)).redraw, "the rail clamps at its near end");

    Ok(())
}

#[test]
fn a_rail_with_room_for_every_tab_does_not_scroll() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_showing_render();
    let resting = tab_rect(&mut editor, &mut atlas, "tab.object").ok_or("the rail has an object tab")?;

    assert!(!editor.respond(&rail_wheel(60.0)).redraw);
    assert_eq!(tab_rect(&mut editor, &mut atlas, "tab.object"), Some(resting));

    Ok(())
}

#[test]
fn the_rail_is_drawn_inside_its_own_frame() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = short_editor_showing_render();

    adopt_empty_values(&mut editor);
    editor.respond(&rail_wheel(40.0));

    let clips = editor
        .draw_list(&mut atlas)
        .items
        .iter()
        .filter(|drawn| matches!(drawn, DrawItem::ClipPush(_) | DrawItem::ClipPop))
        .count();

    assert!(clips >= 2, "a scrolled rail is clipped, so no tab icon is drawn over the header or the panels");

    Ok(())
}

#[test]
fn every_row_of_the_output_tab_is_live() {
    let panels = panels_of_tab("output");

    assert!(!panels.is_empty());

    for panel in panels {
        let rows = format!("{:?}{:?}", panel.header, panel.body);

        assert!(!rows.contains("rrives in"), "{} still has a row that waits for an issue", panel.id);
    }
}
