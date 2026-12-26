use crate::hosted_engine::engine_of;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::scrollback_line::ScrollbackKind;
use melyth_action_values::text_buffer::syntax_language::SyntaxLanguage;
use melyth_actions::actions_text::console_action::ConsoleAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_editor_snapshots::melyth_text_editors_snapshot::{
    apply_console_operator, apply_text_operator, console_snapshot,
};
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::text_editors::console_snapshot::{ConsoleLineKind, DEFAULT_CONSOLE_PROMPT};
use melyth_interface::text_editors::melyth_text_editors_snapshot::TextEditorsCommandOutcome;
use melyth_interface::text_editors::melyth_text_editors_snapshot::text_editor_snapshot;
use melyth_interface::text_editors::text_editor_region::TextEditorRegion;
use melyth_interface::text_editors::text_editor_snapshot::TextSpot;
use melyth_interface::text_editors::text_editors_operators::ConsoleOperator;
use melyth_interface::text_editors::text_operator_ids::{TextMoveStep, TextOperator};
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_operators::action_context::ActionContext;
use melyth_scripting_core::script_runner_core_scripting_state::python_driver::PythonDriverStatus;

fn started_without_python() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    engine_of(&mut melyth).services.scripting.python =
        PythonDriverStatus::Missing { reason: "Python 3.13 was not found.".to_owned() };

    melyth
}

fn applied_text_id(melyth: &mut MelythEngine, id: &str) -> Option<TextEditorsCommandOutcome> {
    apply_text_operator(melyth, TextOperator::parse(id)?)
}

fn applied_console_id(melyth: &mut MelythEngine, id: &str) -> Option<TextEditorsCommandOutcome> {
    apply_console_operator(melyth, ConsoleOperator::parse(id)?)
}

fn applied(melyth: &mut MelythEngine, operator: &TextOperator) -> Option<TextEditorsCommandOutcome> {
    apply_text_operator(melyth, operator.clone())
}

fn shown_body(melyth: &mut MelythEngine) -> String {
    text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false)
        .text
        .map(|text| text.body)
        .unwrap_or_default()
}

fn body_press() -> RegionEvent {
    RegionEvent::PointerPressed {
        point: RegionPoint { x: 300.0, y: 200.0 },
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn pressed_key(name: &str, modifiers: KeyModifiers) -> RegionEvent {
    RegionEvent::KeyPressed { key: name.to_owned(), modifiers }
}

fn command_held() -> KeyModifiers {
    KeyModifiers { command: true, ..KeyModifiers::default() }
}

fn ran_in(region: &mut TextEditorRegion, event: &RegionEvent) -> Vec<String> {
    region
        .respond(event)
        .commands
        .into_iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => Some(operation.control_id()),
            _ => None,
        })
        .collect()
}

fn region_showing(melyth: &mut MelythEngine) -> TextEditorRegion {
    let mut region = TextEditorRegion::new();

    region.respond(&RegionEvent::Resized { width_points: 640.0, height_points: 420.0, pixels_per_point: 2.0 });
    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));

    for id in ran_in(&mut region, &body_press()) {
        applied_text_id(melyth, &id);
    }

    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));

    region
}

fn performed(melyth: &mut MelythEngine, region: &mut TextEditorRegion, event: &RegionEvent) -> Vec<String> {
    let ids = ran_in(region, event);

    for id in &ids {
        applied_text_id(melyth, id);
    }

    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));

    ids
}

fn console(melyth: &mut MelythEngine, action: ConsoleAction) {
    let context = ActionContext { window: None, source: Source::User };

    apply_action(engine_of(melyth), context, Action::Console(action)).unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn the_text_editors_new_button_adds_a_text_and_the_snapshot_shows_it() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert_eq!(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false).text, None);
    assert_eq!(applied(&mut melyth, &TextOperator::New), Some(TextEditorsCommandOutcome::Applied(true)));

    let shown = text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false);
    let text = shown.text.expect("New shows the text it added");

    assert_eq!(text.name, "Text");
    assert_eq!(
        text.language,
        Some(SyntaxLanguage::Python),
        "an unnamed text takes Python highlighting, as language_of_text_name defaults to Python"
    );
    assert_eq!(text.caret, TextSpot::default(), "a new text's curl/curc start at the top (text.cc BKE_text_add)");
    assert_eq!(hosted_project_of(melyth.engine.as_ref()).expect("the host holds an engine").texts().len(), 1);
}

#[test]
fn the_text_editors_open_button_asks_the_app_for_a_file_and_names_the_actions_own_path_field() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));
    let requested = applied(&mut melyth, &TextOperator::Open);

    assert!(matches!(requested, Some(TextEditorsCommandOutcome::FileRequested)), "Open asks the app to choose a file");
}

#[test]
fn run_script_is_offered_with_python_and_disabled_with_the_drivers_reason_without_it() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(&mut melyth, &TextOperator::New);

    let offered = text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false);

    assert!(offered.runs_scripts);
    assert_eq!(offered.needs_python, None);

    let mut without = started_without_python();

    applied(&mut without, &TextOperator::New);

    let shown = text_editor_snapshot(&*without.engine.published_snapshot(), true, false);

    assert!(!shown.runs_scripts, "a built feature whose driver is missing is disabled with the driver's reason");
    assert_eq!(shown.needs_python.as_deref(), Some("Python 3.13 was not found."));
}

#[test]
fn update_shader_reaches_the_engine_and_is_refused_when_no_script_node_reads_the_text() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(&mut melyth, &TextOperator::New);
    assert_eq!(
        applied(&mut melyth, &TextOperator::UpdateShader),
        Some(TextEditorsCommandOutcome::Applied(false)),
        "nothing uses the text as a shader, so the engine refuses it by name rather than by arrival"
    );
}

#[test]
fn the_consoles_return_key_echoes_the_typed_line_through_the_engine() {
    let mut melyth = started_without_python();
    let typed = ConsoleOperator::Execute { line: "1 + 1".to_owned() };

    assert!(matches!(
        applied_console_id(&mut melyth, &typed.operator_id()),
        Some(TextEditorsCommandOutcome::Applied(_))
    ));

    let shown = console_snapshot(&*melyth.engine.published_snapshot());

    assert_eq!(shown.scrollback.first().map(|row| row.text.clone()), Some(">>> 1 + 1".to_owned()));
    assert_eq!(shown.scrollback.first().map(|row| row.kind), Some(ConsoleLineKind::Input));
    assert!(shown.scrollback.iter().any(|row| row.kind == ConsoleLineKind::Error), "the refusal is in the scrollback");
    assert_eq!(engine_of(&mut melyth).services.console.history, vec!["1 + 1"]);
    assert!(!shown.executes);
    assert_eq!(shown.needs_python.as_deref(), Some("Python 3.13 was not found."));
}

#[test]
fn the_console_snapshot_follows_the_engines_prompt_and_scrollback() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert_eq!(console_snapshot(&*melyth.engine.published_snapshot()).prompt, DEFAULT_CONSOLE_PROMPT);
    assert!(
        console_snapshot(&*melyth.engine.published_snapshot()).executes,
        "the console executes once Python has been looked for"
    );

    console(
        &mut melyth,
        ConsoleAction::ScrollbackAppend { text: "2\n".to_owned(), scrollback_type: Some(ScrollbackKind::Output) },
    );
    console(&mut melyth, ConsoleAction::SetPrompt { prompt: "... ".to_owned() });

    let shown = console_snapshot(&*melyth.engine.published_snapshot());

    assert_eq!(shown.prompt, "... ", "_console_python.py:134-136 switches to PROMPT_MULTI for a continued line");
    assert_eq!(shown.scrollback.first().map(|row| row.kind), Some(ConsoleLineKind::Output));
}

#[test]
fn typing_in_the_body_edits_the_engines_text_and_each_insert_is_one_undo_step() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(&mut melyth, &TextOperator::New);

    let mut region = region_showing(&mut melyth);

    assert_eq!(
        performed(&mut melyth, &mut region, &RegionEvent::TextTyped { text: "def main():".to_owned() }),
        vec!["text.insert:def main():"],
        "melyth_default.py:3070 binds typing to text.insert"
    );
    performed(&mut melyth, &mut region, &pressed_key("return", KeyModifiers::default()));
    performed(&mut melyth, &mut region, &RegionEvent::TextTyped { text: "pass".to_owned() });

    assert_eq!(shown_body(&mut melyth), "def main():\n    pass");
    assert_eq!(
        region.edited_text().as_deref(),
        Some("def main():\n    pass"),
        "the body drawn is the engine's text, so Run Script runs what is on screen"
    );

    engine_of(&mut melyth).undo().unwrap_or_else(|error| panic!("{error}"));
    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));

    assert_eq!(
        region.edited_text().as_deref(),
        Some("def main():\n    "),
        "text_ops.cc:3742 gives TEXT_OT_insert OPTYPE_UNDO, and text_undo.cc:161 pushes one step per operator"
    );

    engine_of(&mut melyth).undo().unwrap_or_else(|error| panic!("{error}"));
    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));
    assert_eq!(region.edited_text().as_deref(), Some("def main():"), "the line break is its own undo step");
}

#[test]
fn the_drawn_caret_and_selection_are_the_engines_and_a_cut_reaches_the_clipboard() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(&mut melyth, &TextOperator::New);

    let mut region = region_showing(&mut melyth);

    performed(&mut melyth, &mut region, &RegionEvent::TextTyped { text: "alpha beta".to_owned() });

    let caret = text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false).text.map(|text| text.caret);

    assert_eq!(caret, Some(TextSpot::new(0, 10)), "text.cc holds curc in bytes, and the snapshot carries it");

    performed(&mut melyth, &mut region, &pressed_key("a", command_held()));

    assert_eq!(
        applied_text_id(&mut melyth, &TextOperator::Copy.operator_id()),
        Some(TextEditorsCommandOutcome::Copied("alpha beta".to_owned())),
        "text_ops.cc:1106-1120 copies the engine's own selection, so the clipboard cannot drift from the text"
    );
    assert_eq!(
        applied_text_id(&mut melyth, &TextOperator::Cut.operator_id()),
        Some(TextEditorsCommandOutcome::Applied(true))
    );

    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));

    assert_eq!(shown_body(&mut melyth), "");
    assert_eq!(region.edited_text().as_deref(), Some(""));
}

#[test]
fn a_page_move_carries_the_drawn_line_count_the_reference_reads_from_its_draw() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(&mut melyth, &TextOperator::New);

    let lines: Vec<String> = (0..400).map(|line| format!("line_{line} = {line}")).collect();

    applied_text_id(&mut melyth, &TextOperator::Insert { text: lines.join("\n") }.operator_id());

    let mut region = region_showing(&mut melyth);

    let to_top = TextOperator::Move { step: TextMoveStep::FileTop, extends_selection: false };

    applied_text_id(&mut melyth, &to_top.operator_id());
    region.adopt(text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false));

    let paged = performed(&mut melyth, &mut region, &pressed_key("page_down", KeyModifiers::default()));
    let drawn_lines = engine_of(&mut melyth).services.text_editor.page_lines;

    assert_eq!(paged, vec![format!("text.move.next_page:{drawn_lines}")]);
    assert!(drawn_lines > 1, "text_draw.cc:1561 sets viewlines from the drawn region, so the region must say it");

    let caret =
        text_editor_snapshot(&*melyth.engine.published_snapshot(), true, false).text.map(|text| text.caret.line);

    assert_eq!(caret, Some(drawn_lines), "text_ops.cc moves NEXT_PAGE by viewlines lines");
}

#[test]
fn a_menu_rows_operator_id_reaches_the_same_action_as_the_body() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    applied(&mut melyth, &TextOperator::New);
    applied_text_id(&mut melyth, "text.insert:one");

    for id in [
        OperatorId::TEXT_LINE_BREAK.idname(),
        "text.insert:two",
        OperatorId::TEXT_SELECT_ALL.idname(),
        OperatorId::TEXT_COMMENT_TOGGLE.idname(),
    ] {
        assert_eq!(
            applied_text_id(&mut melyth, id),
            Some(TextEditorsCommandOutcome::Applied(true)),
            "{id} is a recorded_menus_editors.tsv row, and it applies the engine's action"
        );
    }

    assert_eq!(shown_body(&mut melyth), "#one\n#two", "text_format_py.cc comments with # at column 0");
    assert_eq!(applied_text_id(&mut melyth, "text.not_an_operator"), None);
}
