use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::text_buffer::syntax_language::SyntaxLanguage;
use std::time::{Duration, Instant};

use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::actions_text::text_editor_settings::TextEditorSettingsChange;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::text_editors::melyth_text_editors_snapshot::text_action_of;
use melyth_interface::text_editors::text_buffer::CharacterTextPosition;
use melyth_interface::text_editors::text_editor_region::TextEditorRegion;
use melyth_interface::text_editors::text_editor_snapshot::{ShownText, TextEditorSnapshot, TextSpot};
use melyth_interface::text_editors::text_editors_operators::TEXT_BODY_CONTROL;
use melyth_interface::text_editors::text_operator_ids::{TextDeleteStep, TextMoveStep, TextOperator};
use melyth_interface_draw::draw_list::{DrawItem, TextFace};
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 640.0, height_points: 420.0, scroll_y_points: 0.0 };
const HEADER_HEIGHT: f32 = 26.0;
const LINE_HEIGHT: f32 = 15.0;
const TEXT_POINTS: f32 = 12.0;
const LAYOUT_BUDGET: Duration = Duration::from_millis(1);

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn snapshot_with(body: &str) -> TextEditorSnapshot {
    TextEditorSnapshot {
        text: Some(ShownText {
            name: "Text".to_owned(),
            body: body.to_owned(),
            revision: 1,
            file_path: None,
            language: Some(SyntaxLanguage::Python),
            caret: TextSpot::default(),
            anchor: TextSpot::default(),
        }),
        texts: vec!["Text".to_owned()],
        runs_scripts: false,
        needs_python: None,
        shows_footer: true,
        shows_sidebar: false,
        tab_width: 4,
        reads: Vec::new(),
    }
}

fn snapshot_at(body: &str, caret: TextSpot, anchor: TextSpot) -> TextEditorSnapshot {
    let mut snapshot = snapshot_with(body);

    if let Some(text) = snapshot.text.as_mut() {
        text.caret = caret;
        text.anchor = anchor;
        text.revision += 1;
    }

    snapshot
}

fn ran(commands: &[RegionCommand]) -> Vec<String> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn ran_key(region: &mut TextEditorRegion, name: &str, modifiers: KeyModifiers) -> Vec<String> {
    ran(&region.respond(&key_with(name, modifiers)).commands)
}

fn no_modifiers() -> KeyModifiers {
    KeyModifiers::default()
}

fn region_with(body: &str, atlas: &mut GlyphAtlas) -> TextEditorRegion {
    let mut region = TextEditorRegion::new();

    region.adopt(snapshot_with(body));
    region.laid_out(&REGION_VIEW, atlas);

    region
}

fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn line_centre_y(line: usize) -> f32 {
    HEADER_HEIGHT + line as f32 * LINE_HEIGHT + 0.5 * LINE_HEIGHT
}

fn press(at: RegionPoint, clicks: u8, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::PointerPressed { point: at, button: LogicalPointerButton::Primary, modifiers, clicks }
}

fn release(at: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point: at, button: LogicalPointerButton::Primary, modifiers: no_modifiers() }
}

fn key(name: &str) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers: no_modifiers() }
}

fn key_with(name: &str, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers }
}

fn command() -> KeyModifiers {
    KeyModifiers { command: true, ..no_modifiers() }
}

fn text_runs(region: &mut TextEditorRegion, atlas: &mut GlyphAtlas) -> Vec<(String, f32, f32)> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some((run.text.clone(), run.baseline_origin.x, run.baseline_origin.y)),
            DrawItem::StyledText(styled) => {
                Some((styled.run.text.clone(), styled.run.baseline_origin.x, styled.run.baseline_origin.y))
            }
            _ => None,
        })
        .collect()
}

fn click(region: &mut TextEditorRegion, atlas: &mut GlyphAtlas, at: RegionPoint) -> Vec<RegionCommand> {
    let mut commands = region.respond(&press(at, 1, no_modifiers())).commands;

    commands.extend(region.respond(&release(at)).commands);
    region.laid_out(&REGION_VIEW, atlas);

    commands
}

#[test]
fn a_click_sends_the_clicked_byte_column_to_the_engine() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with("def main():\n    return 1\n", &mut atlas);
    let runs = text_runs(&mut region, &mut atlas);
    let (_, return_x, _) = runs.iter().find(|(text, _, _)| text == "return").ok_or("no run for the keyword")?.clone();
    let ret_width: f32 =
        "ret".chars().map(|character| atlas.measure_width_points(&character.to_string(), TEXT_POINTS)).sum();
    let u_width = atlas.measure_width_points("u", TEXT_POINTS);

    let commands = click(&mut region, &mut atlas, point(return_x + ret_width + 0.3 * u_width, line_centre_y(1)));

    assert_eq!(
        ran(&commands),
        vec![TextOperator::CursorSet { line: 1, column_bytes: 7 }.operator_id()],
        "melyth_default.py:3060 binds a press to text.cursor_set, so a click sets the engine's caret"
    );
    assert!(commands.contains(&RegionCommand::StartTextEditing { control_id: TEXT_BODY_CONTROL.to_owned() }));
    assert!(region.is_focused());

    assert_eq!(
        ran(&click(&mut region, &mut atlas, point(600.0, line_centre_y(0)))),
        vec![TextOperator::CursorSet { line: 0, column_bytes: 11 }.operator_id()]
    );
    assert_eq!(
        ran(&click(&mut region, &mut atlas, point(600.0, line_centre_y(20)))),
        vec![TextOperator::CursorSet { line: 2, column_bytes: 0 }.operator_id()]
    );

    region.adopt(snapshot_at("def main():\n    return 1\n", TextSpot::new(1, 7), TextSpot::new(1, 7)));
    assert_eq!(region.buffer().cursor(), CharacterTextPosition::new(1, 7), "the drawn caret is the engine's");

    Ok(())
}

#[test]
fn dragging_and_double_clicking_send_the_engines_selection_operators() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with("alpha beta\ngamma delta\n", &mut atlas);
    let start = point(1.0, line_centre_y(0));
    let end = point(600.0, line_centre_y(1));

    region.respond(&press(start, 1, no_modifiers()));

    let dragged = ran(&region.respond(&RegionEvent::PointerMoved { point: end, modifiers: no_modifiers() }).commands);

    assert_eq!(
        dragged,
        vec![TextOperator::SelectionSet { line: 1, column_bytes: 11 }.operator_id()],
        "melyth_default.py:3059 binds a click-drag to text.selection_set"
    );
    region.respond(&release(end));

    let double = ran(&region.respond(&press(point(600.0, line_centre_y(0)), 2, no_modifiers())).commands);

    assert_eq!(
        double,
        vec![
            TextOperator::CursorSet { line: 0, column_bytes: 10 }.operator_id(),
            TextOperator::SelectWord.operator_id(),
        ],
        "melyth_default.py:2984 binds a double click to text.select_word, which selects at the caret"
    );

    region.adopt(snapshot_at("alpha beta\ngamma delta\n", TextSpot::new(1, 11), TextSpot::new(0, 0)));
    assert_eq!(region.buffer().selected_text().as_deref(), Some("alpha beta\ngamma delta"));

    Ok(())
}

#[test]
fn typing_and_editing_keys_become_the_engines_text_actions() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with("def main():", &mut atlas);
    let shift = KeyModifiers { shift: true, ..no_modifiers() };

    click(&mut region, &mut atlas, point(600.0, line_centre_y(0)));

    assert_eq!(ran_key(&mut region, "return", no_modifiers()), vec![TextOperator::LineBreak.operator_id()]);
    assert_eq!(
        ran(&region.respond(&RegionEvent::TextTyped { text: "pass".to_owned() }).commands),
        vec![TextOperator::Insert { text: "pass".to_owned() }.operator_id()],
        "melyth_default.py:3070 binds typing to text.insert, one undo step each (text_ops.cc:3742)"
    );
    assert_eq!(
        ran_key(&mut region, "delete", no_modifiers()),
        vec![TextOperator::Delete { step: TextDeleteStep::PreviousCharacter }.operator_id()]
    );
    assert_eq!(
        ran_key(&mut region, "delete", command()),
        vec![TextOperator::Delete { step: TextDeleteStep::PreviousWord }.operator_id()],
        "melyth_default.py:3052 binds ctrl with Backspace to PREVIOUS_WORD"
    );
    assert_eq!(
        ran_key(&mut region, "forward_delete", no_modifiers()),
        vec![TextOperator::Delete { step: TextDeleteStep::NextCharacter }.operator_id()]
    );
    assert_eq!(
        ran_key(&mut region, "left", no_modifiers()),
        vec![TextOperator::Move { step: TextMoveStep::PreviousCharacter, extends_selection: false }.operator_id()]
    );
    assert_eq!(
        ran_key(&mut region, "up", shift),
        vec![TextOperator::Move { step: TextMoveStep::PreviousLine, extends_selection: true }.operator_id()],
        "melyth_default.py:3032 binds shift with an arrow to text.move_select"
    );
    assert_eq!(
        ran_key(&mut region, "end", command()),
        vec![TextOperator::Move { step: TextMoveStep::FileBottom, extends_selection: false }.operator_id()]
    );
    assert_eq!(ran_key(&mut region, "tab", no_modifiers()), vec![TextOperator::IndentOrAutocomplete.operator_id()]);
    assert_eq!(ran_key(&mut region, "tab", shift), vec![TextOperator::Unindent.operator_id()]);
    assert_eq!(ran_key(&mut region, "/", command()), vec![TextOperator::CommentToggle.operator_id()]);
    assert_eq!(
        ran_key(&mut region, "d", command()),
        vec![TextOperator::DuplicateLine.operator_id()],
        "melyth_default.py:2981 binds ctrl D to text.duplicate_line"
    );
    assert_eq!(
        ran_key(&mut region, "up", KeyModifiers { shift: true, command: true, ..no_modifiers() }),
        vec![TextOperator::MoveLines { upwards: true }.operator_id()]
    );

    let paged = ran_key(&mut region, "page_down", no_modifiers());
    let lines = ((REGION_VIEW.height_points - HEADER_HEIGHT - 26.0) / LINE_HEIGHT).floor() as usize;

    assert_eq!(
        paged,
        vec![TextOperator::Move { step: TextMoveStep::NextPage { lines }, extends_selection: false }.operator_id()],
        "text_draw.cc:1561 gives the operator the drawn region's line count, so the region carries it"
    );

    assert!(region.respond(&key("escape")).commands.contains(&RegionCommand::EndTextEditing));
    assert!(!region.is_focused());
    assert!(
        ran(&region.respond(&RegionEvent::TextTyped { text: "ignored".to_owned() }).commands).is_empty(),
        "typing into an unfocused body reaches no engine action"
    );

    Ok(())
}

#[test]
fn copy_cut_and_paste_become_commands() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with("one two", &mut atlas);

    click(&mut region, &mut atlas, point(600.0, line_centre_y(0)));

    assert_eq!(ran_key(&mut region, "a", command()), vec![TextOperator::SelectAll.operator_id()]);
    assert_eq!(
        ran_key(&mut region, "a", KeyModifiers { shift: true, command: true, ..no_modifiers() }),
        vec![TextOperator::SelectLine.operator_id()]
    );
    assert_eq!(ran_key(&mut region, "c", command()), vec![TextOperator::Copy.operator_id()]);
    assert_eq!(
        ran_key(&mut region, "x", command()),
        vec![TextOperator::Copy.operator_id(), TextOperator::Cut.operator_id()],
        "text_ops.cc:1159 makes TEXT_OT_cut one undo step, and the clipboard is the engine's own selection"
    );
    assert_eq!(ran_key(&mut region, "v", command()), vec![TextOperator::Paste { text: None }.operator_id()]);
    assert_eq!(
        ran(&region.respond(&RegionEvent::TextTyped { text: "one\ntwo".to_owned() }).commands),
        vec![TextOperator::Paste { text: Some("one\ntwo".to_owned()) }.operator_id()],
        "the clipboard the app hands back is pasted with TEXT_OT_paste, not typed character by character"
    );
    assert_eq!(
        ran(&region.respond(&RegionEvent::TextTyped { text: "typed".to_owned() }).commands),
        vec![TextOperator::Insert { text: "typed".to_owned() }.operator_id()],
        "only the paste the region asked for is a paste"
    );

    let every = [
        TextOperator::Insert { text: "a:b".to_owned() },
        TextOperator::Delete { step: TextDeleteStep::NextWord },
        TextOperator::Move { step: TextMoveStep::PreviousPage { lines: 24 }, extends_selection: true },
        TextOperator::Move { step: TextMoveStep::LineBegin, extends_selection: false },
        TextOperator::CursorSet { line: 3, column_bytes: 9 },
        TextOperator::SelectionSet { line: 0, column_bytes: 0 },
        TextOperator::Jump { line: Some(12) },
        TextOperator::Jump { line: None },
        TextOperator::LineNumber { typed: "40".to_owned() },
        TextOperator::MoveLines { upwards: true },
        TextOperator::MoveLines { upwards: false },
        TextOperator::Replace { every_match: true },
        TextOperator::ToObject { one_per_line: true },
        TextOperator::Paste { text: None },
    ];

    for operator in every {
        assert_eq!(TextOperator::parse(&operator.operator_id()), Some(operator.clone()), "{operator:?}");
    }

    assert_eq!(
        TextOperator::parse("text.move_lines.up"),
        Some(TextOperator::MoveLines { upwards: true }),
        "recorded_menus_editors.tsv names the Move Line(s) Up row text.move_lines.up"
    );
    assert_eq!(
        TextOperator::parse("text.move_select.file_top"),
        Some(TextOperator::Move { step: TextMoveStep::FileTop, extends_selection: true })
    );
    assert_eq!(TextOperator::parse("text.nothing"), None);

    Ok(())
}

fn numbered_file(line_count: usize) -> String {
    (0..line_count)
        .map(|line| format!("value_{line} = compute({line}, \"label\")  # note"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn scrolling_moves_and_clamps_the_body() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(&numbered_file(2_000), &mut atlas);
    let inside = point(300.0, 200.0);

    region.respond(&RegionEvent::Scrolled { point: inside, delta_x_points: 0.0, delta_y_points: -150.0 });
    assert_eq!(region.scroll_y_points(), 150.0);

    region.respond(&RegionEvent::Scrolled { point: inside, delta_x_points: 0.0, delta_y_points: 500.0 });
    assert_eq!(region.scroll_y_points(), 0.0);

    region.respond(&RegionEvent::Scrolled { point: inside, delta_x_points: 0.0, delta_y_points: -1.0e7 });

    let body_height = REGION_VIEW.height_points - HEADER_HEIGHT - 26.0;

    assert_eq!(region.scroll_y_points(), 2_000.0 * LINE_HEIGHT - body_height);

    click(&mut region, &mut atlas, point(600.0, line_centre_y(10)));
    region.adopt(snapshot_at(&numbered_file(2_000), TextSpot::new(1_900, 0), TextSpot::new(1_900, 0)));

    assert!(region.scroll_y_points() > 1_000.0, "the body follows the engine's caret to line 1,900");
    assert_eq!(
        ran_key(&mut region, "home", command()),
        vec![TextOperator::Move { step: TextMoveStep::FileTop, extends_selection: false }.operator_id()],
        "melyth_default.py:3016-3017 binds ctrl Home to text.move FILE_TOP"
    );

    region.adopt(snapshot_at(&numbered_file(2_000), TextSpot::default(), TextSpot::default()));

    assert_eq!(region.buffer().cursor(), CharacterTextPosition::new(0, 0));
    assert_eq!(region.scroll_y_points(), 0.0, "the body follows the engine's caret back to the top");

    Ok(())
}

#[test]
fn a_two_thousand_line_file_lays_out_its_visible_lines_within_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(&numbered_file(2_000), &mut atlas);
    let inside = point(300.0, 200.0);
    let mut slowest = Duration::ZERO;

    for step in 0..20 {
        region.respond(&RegionEvent::Scrolled {
            point: inside,
            delta_x_points: 0.0,
            delta_y_points: -(step as f32 + 1.0) * 450.0,
        });

        let started = Instant::now();

        region.laid_out(&REGION_VIEW, &mut atlas);
        slowest = slowest.max(started.elapsed());
    }

    let scroll_y = region.scroll_y_points();
    let first_visible = (scroll_y / LINE_HEIGHT).floor() as usize;
    let runs = text_runs(&mut region, &mut atlas);
    let text_x =
        runs.iter().filter(|(text, _, _)| text.starts_with("value_")).map(|(_, x, _)| *x).fold(f32::MAX, f32::min);
    let numbers: Vec<&str> = runs
        .iter()
        .filter(|(text, x, _)| *x < text_x && text.parse::<usize>().is_ok())
        .map(|(text, _, _)| text.as_str())
        .collect();

    println!("slowest 2,000-line layout: {:.3} ms", slowest.as_secs_f64() * 1_000.0);
    assert!(slowest < LAYOUT_BUDGET, "layout took {slowest:?}");
    assert!(
        numbers.contains(&(first_visible + 1).to_string().as_str()),
        "line {} not shown in {numbers:?}",
        first_visible + 1
    );
    assert!(numbers.len() < 40, "drew {} line numbers", numbers.len());
    assert!(runs.iter().any(|(text, _, _)| text.trim_end() == format!("value_{first_visible}")));

    Ok(())
}

#[test]
fn header_toggles_flip_and_new_reaches_the_engine() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();

    region.adopt(TextEditorSnapshot { text: None, ..snapshot_with("") });

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let new_button = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == OperatorId::TEXT_NEW.idname())
        .ok_or("no New button")?
        .clone();
    let toggle = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "text.show_line_numbers")
        .ok_or("no toggle")?
        .clone();
    let wrap = laid
        .hits
        .targets
        .iter()
        .find(|target| target.control_id == "text.show_word_wrap")
        .ok_or("no wrap toggle")?
        .clone();

    assert!(laid.hits.targets.iter().any(|target| target.control_id == "menu.TEXT_MT_text"));

    assert!(new_button.enabled, "space_text.py:13-53 always draws New and Open");
    assert_eq!(new_button.tooltip.as_deref(), Some("New"));
    assert!(wrap.enabled, "Word Wrap is a view setting of the editor itself, as the reference draws it");

    let centre = point(new_button.rect.x + 4.0, new_button.rect.y + 4.0);

    assert_eq!(ran(&click(&mut region, &mut atlas, centre)), vec![TextOperator::New.operator_id()]);

    assert!(region.shows_line_numbers());
    click(&mut region, &mut atlas, point(toggle.rect.x + 4.0, toggle.rect.y + 4.0));
    assert!(!region.shows_line_numbers());

    let menu_press = region.respond(&press(point(60.0, 10.0), 1, no_modifiers())).commands;

    assert!(
        matches!(menu_press.first(), Some(RegionCommand::OpenRecordedMenu { menu, .. }) if menu.starts_with("TEXT_MT_"))
    );

    Ok(())
}

#[test]
fn the_body_is_monospaced_and_zooms_with_control_scroll_and_pinch() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with("print('zoom')", &mut atlas);
    let inside = point(200.0, 100.0);
    let monospaced = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.iter().any(|draw_item| {
        matches!(draw_item, DrawItem::StyledText(styled) if styled.face == TextFace::Monospace && styled.run.text == "print")
    });

    assert!(monospaced);

    let control = KeyModifiers { control: true, ..no_modifiers() };

    region.respond(&RegionEvent::ModifiedScroll {
        point: inside,
        delta_x_points: 0.0,
        delta_y_points: 3.0,
        modifiers: control,
    });
    assert_eq!(region.text_size_points(), 13.0);
    region.respond(&RegionEvent::Magnified { point: inside, scale_delta: 0.25 });
    assert_eq!(region.text_size_points(), 16.0);
    for _ in 0..40 {
        region.respond(&RegionEvent::ModifiedScroll {
            point: inside,
            delta_x_points: 0.0,
            delta_y_points: -1.0,
            modifiers: control,
        });
    }

    assert_eq!(region.text_size_points(), 8.0);

    let sized = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.iter().any(|draw_item| {
        matches!(draw_item, DrawItem::StyledText(styled) if styled.run.text == "print" && styled.run.size_points == 8.0)
    });

    assert!(sized);

    Ok(())
}

#[test]
fn the_sidebar_shows_the_text_panels_beside_the_body() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();

    region.adopt(TextEditorSnapshot { shows_sidebar: true, ..snapshot_with("one line") });

    let runs = text_runs(&mut region, &mut atlas);

    assert_eq!(region.sidebar_panel_titles(), vec!["Properties", "Find & Replace"]);
    assert!(runs.iter().any(|(text, x, _)| text == "Properties" && *x > REGION_VIEW.width_points - 280.0));
    assert!(runs.iter().any(|(text, x, _)| text == "one line" && *x < REGION_VIEW.width_points - 280.0));
    assert!(!region.sidebar_property_paths().is_empty());

    click(&mut region, &mut atlas, point(REGION_VIEW.width_points - 20.0, line_centre_y(0)));
    assert!(!region.is_focused());
    click(&mut region, &mut atlas, point(100.0, line_centre_y(0)));
    assert!(region.is_focused());

    Ok(())
}

fn shown_menu_ids(region: &mut TextEditorRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(&REGION_VIEW, atlas)
        .hits
        .targets
        .iter()
        .filter_map(|target| target.control_id.strip_prefix("menu."))
        .filter(|menu_id| menu_id.starts_with("TEXT_MT_"))
        .map(str::to_owned)
        .collect()
}

#[test]
fn without_a_text_the_header_keeps_view_text_templates_new_and_open_and_the_footer_is_blank() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();

    region.adopt(TextEditorSnapshot { text: None, ..snapshot_with("") });

    assert_eq!(shown_menu_ids(&mut region, &mut atlas), ["TEXT_MT_view", "TEXT_MT_text", "TEXT_MT_templates"]);

    let laid = region.laid_out(&REGION_VIEW, &mut atlas);

    assert!(laid.hits.targets.iter().any(|target| target.control_id == OperatorId::TEXT_NEW.idname()));
    assert!(laid.hits.targets.iter().any(|target| target.control_id == OperatorId::TEXT_OPEN.idname()));
    assert!(!text_runs(&mut region, &mut atlas).iter().any(|(text, _, _)| text == "Text: Internal"));

    region.adopt(snapshot_with("x = 1"));

    assert_eq!(shown_menu_ids(&mut region, &mut atlas).len(), 6);
    assert!(text_runs(&mut region, &mut atlas).iter().any(|(text, _, _)| text == "Text: Internal"));

    Ok(())
}

fn target_named(region: &mut TextEditorRegion, atlas: &mut GlyphAtlas, control_id: &str) -> Option<HitTarget> {
    region.laid_out(&REGION_VIEW, atlas).hits.targets.iter().find(|target| target.control_id == control_id).cloned()
}

#[test]
fn word_wrap_turns_a_long_line_into_rows_and_numbers_only_its_first() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let long_line = "print('".to_owned() + &"abcdefgh ".repeat(30) + "')";
    let mut region = region_with(&format!("{long_line}\nsecond = 2\n"), &mut atlas);
    let rows_of_long_line = |region: &mut TextEditorRegion, atlas: &mut GlyphAtlas| {
        let mut tops: Vec<i32> = text_runs(region, atlas)
            .iter()
            .filter(|(text, _, _)| text.contains("abcdefgh"))
            .map(|(_, _, y)| y.round() as i32)
            .collect();

        tops.sort_unstable();
        tops.dedup();

        tops
    };
    let numbered = |region: &mut TextEditorRegion, atlas: &mut GlyphAtlas, number: &str| {
        text_runs(region, atlas).iter().filter(|(text, _, _)| text.trim() == number).count()
    };

    assert!(!region.wraps_words(), "the editor starts unwrapped, as the reference's space does");
    assert_eq!(rows_of_long_line(&mut region, &mut atlas).len(), 1, "an unwrapped line is one row");

    let wrap = target_named(&mut region, &mut atlas, "text.show_word_wrap").ok_or("no wrap toggle")?;

    click(&mut region, &mut atlas, point(wrap.rect.x + 4.0, wrap.rect.y + 4.0));

    assert!(region.wraps_words());

    let wrapped = rows_of_long_line(&mut region, &mut atlas);

    assert!(wrapped.len() > 1, "a line too long for the body is drawn over rows: {wrapped:?}");
    assert_eq!(numbered(&mut region, &mut atlas, "1"), 1, "a wrapped line numbers only its first row");

    let second_line_top = text_runs(&mut region, &mut atlas)
        .iter()
        .filter(|(text, _, _)| text.contains("second"))
        .map(|(_, _, y)| y.round() as i32)
        .min()
        .ok_or("no second line")?;

    assert!(
        second_line_top > *wrapped.last().unwrap_or(&0),
        "the wrapped rows push the next line below them: {second_line_top} against {wrapped:?}"
    );

    Ok(())
}

#[test]
fn run_script_greys_for_a_text_the_reference_would_not_highlight() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();
    let named = |name: &str| TextEditorSnapshot {
        runs_scripts: true,
        text: Some(ShownText { name: name.to_owned(), ..ShownText::default() }),
        ..snapshot_with("")
    };

    region.adopt(named("Text.001"));

    let numbered =
        target_named(&mut region, &mut atlas, OperatorId::TEXT_RUN_SCRIPT.idname()).ok_or("no Run Script")?;
    let syntax = target_named(&mut region, &mut atlas, "text.show_syntax_highlight").ok_or("no Syntax Highlight")?;

    assert!(numbered.enabled, "a numbered name is treated as Python, as the reference treats it");
    assert!(syntax.enabled);

    region.adopt(named("notes.txt"));

    let plain = target_named(&mut region, &mut atlas, OperatorId::TEXT_RUN_SCRIPT.idname()).ok_or("no Run Script")?;
    let plain_syntax = target_named(&mut region, &mut atlas, "text.show_syntax_highlight").ok_or("no toggle")?;

    assert!(plain.enabled, "space_text.py: the row is only inactive, so Run Script still runs");
    assert_eq!(plain.tooltip.as_deref(), Some("Run Script"));
    assert!(plain_syntax.enabled, "Syntax Highlight is inactive with it, never disabled");

    Ok(())
}

#[test]
fn a_shader_text_offers_update_shader_in_place_of_run_script() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();

    region.adopt(TextEditorSnapshot {
        runs_scripts: true,
        text: Some(ShownText { name: "wood.osl".to_owned(), ..ShownText::default() }),
        ..snapshot_with("")
    });

    assert!(
        target_named(&mut region, &mut atlas, OperatorId::TEXT_RUN_SCRIPT.idname()).is_none(),
        "a shader text runs no script"
    );

    let update =
        target_named(&mut region, &mut atlas, OperatorId::TEXT_UPDATE_SHADER.idname()).ok_or("no Update Shader")?;

    assert!(update.enabled, "space_text.py:28-43 draws Update Shader as a live header button for a shader text");
    assert_eq!(update.tooltip.as_deref(), Some("Update Shader"));

    Ok(())
}

#[test]
fn run_script_without_the_python_driver_names_the_driver_rather_than_an_arrival() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();
    let reason = "Python 3.13 was not found.".to_owned();

    region.adopt(TextEditorSnapshot {
        runs_scripts: false,
        needs_python: Some(reason.clone()),
        text: Some(ShownText {
            name: "script.py".to_owned(),
            language: Some(SyntaxLanguage::Python),
            ..ShownText::default()
        }),
        ..snapshot_with("")
    });

    let run = target_named(&mut region, &mut atlas, OperatorId::TEXT_RUN_SCRIPT.idname()).ok_or("no Run Script")?;

    assert!(!run.enabled);
    assert_eq!(run.tooltip.as_deref(), Some(format!("Run Script: {reason}").as_str()));

    Ok(())
}

#[test]
fn the_shown_text_button_lists_every_text_and_a_choice_shows_it_in_the_editor() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = TextEditorRegion::new();

    region
        .adopt(TextEditorSnapshot { texts: vec!["Text".to_owned(), "notes.txt".to_owned()], ..snapshot_with("x = 1") });

    let browse = target_named(&mut region, &mut atlas, &TextOperator::Browse.operator_id()).ok_or("no text browse")?;

    assert_eq!(shown_menu_ids(&mut region, &mut atlas).len(), 6);

    let centre = point(browse.rect.x + 4.0, browse.rect.y + 4.0);
    let opened = click(&mut region, &mut atlas, centre);
    let [RegionCommand::OpenOperationMenu { choices, .. }] = opened.as_slice() else {
        return Err(format!("the text button opened {opened:?}").into());
    };

    let labels: Vec<&str> = choices.iter().map(|choice| choice.option.label.as_str()).collect();

    assert_eq!(labels, ["Text", "notes.txt"]);
    assert_eq!(
        choices.iter().map(|choice| choice.operation.control_id()).collect::<Vec<_>>(),
        [TextOperator::Show { name: "Text".to_owned() }, TextOperator::Show { name: "notes.txt".to_owned() }]
            .map(|operator| operator.operator_id())
    );
    assert_eq!(
        text_action_of(TextOperator::Show { name: "notes.txt".to_owned() }),
        Some(TextAction::EditorSet {
            settings: TextEditorSettingsChange {
                text: Some("notes.txt".to_owned()),
                ..TextEditorSettingsChange::default()
            }
        })
    );

    Ok(())
}
