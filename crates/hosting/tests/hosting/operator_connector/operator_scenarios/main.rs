use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_engine::operator_connection::OperatorIdRules;
use melyth_interface::operations::operator_routes::OperatorHost;
mod python_text;
mod recorded_scenarios;
mod scenario_record;

use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_action_values::operator_connection::operator_values::{NamedValue, OperatorValue, choices_of};
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::operator_connector::{knows, perform, prepare_operators};
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::session_library_core::blend_files::BlendFilesEngine;
use python_text::python_text_of;
use recorded_scenarios::RECORDED_SCENARIOS;
use scenario_record::{OperatorScenario, ScenarioFolders, named_values, read_expected_changes};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::panic::{AssertUnwindSafe, catch_unwind};

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the host holds no engine"))
}

fn property_reading(melyth: &mut MelythEngine, path: &str) -> Result<Option<PropertyValue>, String> {
    let parsed = PropertyPath::parse(path).map_err(|error| error.to_string())?;

    engine_of(melyth).property(&parsed).map(|reading| reading.value).map_err(|error| error.to_string())
}

const FLOOR_FILE: &str = "scenario-verified-floor.txt";
const RAISE_FLOOR: &str = "MELYTH_RAISE_SCENARIO_FLOOR";
const UNREADABLE_SUFFIXES: [(char, &str); 2] = [('#', "an item count"), ('~', "a data block's contents fingerprint")];
const SHOWN: usize = 3;

struct ScenarioVerdict {
    operator: String,
    problems: Vec<String>,
    same: usize,
}

fn reference_problems(scenario: &OperatorScenario) -> Vec<String> {
    let mut problems: Vec<String> = scenario.scenario_problems.iter().map(|problem| (*problem).to_owned()).collect();

    match scenario.expected_outcome {
        Some([ran, finished, ..]) if *ran == "RAN" && finished.starts_with("['FINISHED']") => {}
        Some([ran, returned, ..]) if *ran == "RAN" => {
            problems.push(format!("reference: the operator returned {returned}, not FINISHED"))
        }
        Some(outcome) => problems.push(format!("reference: the record has no finished call ({outcome:?})")),
        None => problems.push("reference: the record has no call of this operator".to_owned()),
    }

    problems
}

fn entered_mode(melyth: &mut MelythEngine, mode: &str) -> Result<(), String> {
    if mode == "OBJECT" {
        return Ok(());
    }

    let values = [NamedValue { name: "mode".to_owned(), value: OperatorValue::Choice(mode.to_owned()) }];
    let outcome = performed_by_melyth(melyth, OperatorId::OBJECT_MODE_SET, &values);

    match outcome {
        Some(OperatorOutcome::Performed) => Ok(()),
        other => Err(format!("start: Melyth could not enter {mode}: {other:?}")),
    }
}

fn performed_by_melyth(melyth: &mut MelythEngine, id: OperatorId, values: &[NamedValue]) -> Option<OperatorOutcome> {
    let place = OperatorPlace::default();
    let choice = choices_of(values)
        .into_iter()
        .map(|choice| OperatorChoice::parse_choice(&choice))
        .find(|choice| knows(id, &OperatorCall { choice, place, values }))?;

    Some(perform(melyth, id, &OperatorCall { choice: &choice, place, values }))
}

fn compared_changes(
    melyth: &mut MelythEngine,
    changes: &BTreeMap<String, String>,
    folders: &ScenarioFolders,
) -> (usize, Vec<String>) {
    let (mut same, mut different, mut not_asked) = (0, Vec::new(), Vec::new());

    for (path, reference_text) in changes {
        if let Some(written) = path.strip_prefix("file:") {
            if folders.outputs.join(written).exists() {
                same += 1;
            } else {
                different.push(format!("{path}: reference {reference_text} Melyth the file is not on disk"));
            }

            continue;
        }
        if let Some((_, unreadable)) = UNREADABLE_SUFFIXES.iter().find(|(suffix, _)| path.ends_with(*suffix)) {
            not_asked.push(format!("{path} ({unreadable}, which Melyth's engine does not report)"));
            continue;
        }

        match property_reading(melyth, path) {
            Err(error) => not_asked.push(format!("{path} ({error})")),
            Ok(None) => different.push(format!("{path}: reference {reference_text} Melyth unset")),
            Ok(Some(reading)) if python_text_of(&reading) == *reference_text => same += 1,
            Ok(Some(reading)) => {
                different.push(format!("{path}: reference {reference_text} Melyth {}", python_text_of(&reading)))
            }
        }
    }

    let total = changes.len();
    let mut problems = Vec::new();

    if !different.is_empty() {
        let shown = different.iter().take(SHOWN).cloned().collect::<Vec<_>>().join("; ");
        problems.push(format!("state: {} of {total} changed properties differ in Melyth: {shown}", different.len()));
    }
    if !not_asked.is_empty() {
        let shown = not_asked.iter().take(SHOWN).cloned().collect::<Vec<_>>().join("; ");
        problems.push(format!(
            "state: {} changed properties cannot be read from Melyth's engine yet: {shown}",
            not_asked.len()
        ));
    }

    (same, problems)
}

fn melyth_problems(
    scenario: &OperatorScenario,
    changes: Option<&BTreeMap<String, String>>,
    folders: &ScenarioFolders,
) -> (usize, Vec<String>) {
    let Some(id) = OperatorId::from_reference_name(scenario.operator) else {
        return (0, vec!["routing: the operator connection has no id for this operator".to_owned()]);
    };

    let values = match named_values(scenario, folders) {
        Ok(values) => values,
        Err(problem) => return (0, vec![problem]),
    };

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    if let Err(error) = engine_of(&mut melyth).open_blend_as_project(&folders.start_file(scenario)) {
        return (0, vec![format!("start: Melyth could not open {}: {error}", scenario.start_file)]);
    }
    if let Err(problem) = entered_mode(&mut melyth, scenario.mode) {
        return (0, vec![problem]);
    }

    let outcome = performed_by_melyth(&mut melyth, id, &values);

    match outcome {
        None => return (0, vec!["routing: Melyth's engine has no performer for this call".to_owned()]),
        Some(OperatorOutcome::Performed) => {}
        Some(other) => return (0, vec![format!("result: Melyth returned {other:?}, not FINISHED")]),
    }

    match changes {
        Some(changes) if !changes.is_empty() => compared_changes(&mut melyth, changes, folders),
        _ => (0, vec!["result: the call changed nothing in the project's state".to_owned()]),
    }
}

fn verdict_of(
    scenario: &OperatorScenario,
    changes: Option<&BTreeMap<String, String>>,
    folders: &ScenarioFolders,
) -> ScenarioVerdict {
    let problems = reference_problems(scenario);

    if !problems.is_empty() {
        return ScenarioVerdict { operator: scenario.operator.to_owned(), problems, same: 0 };
    }

    let ran = catch_unwind(AssertUnwindSafe(|| melyth_problems(scenario, changes, folders)));
    let (same, problems) = ran.unwrap_or_else(|panic| {
        let said = panic
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| panic.downcast_ref::<&str>().map(|text| (*text).to_owned()))
            .unwrap_or_default();

        (0, vec![format!("crash: Melyth panicked during the call: {said}")])
    });

    ScenarioVerdict { operator: scenario.operator.to_owned(), problems, same }
}

fn verdicts_text(verdicts: &[ScenarioVerdict], scenarios: &[&OperatorScenario]) -> String {
    let mut report = String::new();

    for (verdict, scenario) in verdicts.iter().zip(scenarios) {
        if verdict.problems.is_empty() {
            let _ = writeln!(
                report,
                "VERIFIED {} {} {}; {} changed properties identical in Melyth",
                verdict.operator,
                scenario.situation,
                scenario.controls.join(" "),
                verdict.same
            );
        } else {
            let _ =
                writeln!(report, "FAILED {} {} {}", verdict.operator, scenario.situation, scenario.controls.join(" "));
            for problem in &verdict.problems {
                let _ = writeln!(report, "  {problem}");
            }
        }
    }

    report
}

#[test]
fn every_operator_scenario_from_the_record_runs_and_verified_never_falls() {
    prepare_operators(OperatorHost::Melyth, &[]);

    let outputs = std::env::temp_dir().join(format!("melyth-operator-scenarios-{}", std::process::id()));

    std::fs::create_dir_all(&outputs).expect("the output folder is made");

    let folders = ScenarioFolders::of_this_checkout(outputs.clone());
    let scenarios: Vec<&OperatorScenario> = RECORDED_SCENARIOS.iter().flat_map(|chunk| chunk.iter()).collect();
    let every_operator = std::fs::read_to_string(folders.records.join("operator-ids.txt")).expect("ids are kept");
    let expected = read_expected_changes(&folders).expect("the expected changes are recorded");
    let floor_path = folders.records.join(FLOOR_FILE);
    let floor: usize =
        std::fs::read_to_string(&floor_path).expect("the floor is kept").trim().parse().expect("a count");

    assert_eq!(
        scenarios.iter().map(|scenario| scenario.operator).collect::<Vec<_>>(),
        every_operator.lines().filter(|line| !line.trim().is_empty()).collect::<Vec<_>>(),
        "every operator has exactly one generated scenario, in the ids' order"
    );
    assert!(
        scenarios.iter().all(|scenario| !scenario.controls.is_empty()),
        "every scenario is keyed by the control ids of apps/melyth/docs/map/controls.tsv"
    );

    let quiet_hook = std::panic::take_hook();

    std::panic::set_hook(Box::new(|_| {}));

    let verdicts: Vec<ScenarioVerdict> =
        scenarios.iter().map(|scenario| verdict_of(scenario, expected.get(scenario.operator), &folders)).collect();

    std::panic::set_hook(quiet_hook);

    let verified = verdicts.iter().filter(|verdict| verdict.problems.is_empty()).count();
    let report_path = outputs.join("verdicts.txt");

    std::fs::write(&report_path, verdicts_text(&verdicts, &scenarios)).expect("the verdicts are written");
    println!("{verified} of {} VERIFIED; verdicts in {}", scenarios.len(), report_path.display());

    if verified > floor && std::env::var_os(RAISE_FLOOR).is_some() {
        std::fs::write(&floor_path, format!("{verified}\n")).expect("the floor rises");
    }

    assert!(verified >= floor, "{verified} VERIFIED is below the floor of {floor}; see {}", report_path.display());
}
