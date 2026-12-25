use melyth_action_values::operator_connection::operator_values::{NamedValue, OperatorValue};
use melyth_io_formats::json_files::{JsonFileError, decoded_json_text};
use serde::Deserialize;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

pub const OUTPUT_TOKEN: &str = "${OUTPUT}";
pub const INPUT_TOKEN: &str = "${INPUT}";

#[derive(Clone, Copy, Debug)]
pub struct OperatorScenario {
    pub operator: &'static str,
    pub situation: &'static str,
    pub controls: &'static [&'static str],
    pub mode: &'static str,
    pub start_file: &'static str,
    pub arguments: &'static [ScenarioArgument],
    pub expected_outcome: Option<&'static [&'static str]>,
    pub scenario_problems: &'static [&'static str],
}

#[derive(Clone, Copy, Debug)]
pub struct ScenarioArgument {
    pub name: &'static str,
    pub value: ScenarioValue,
}

#[derive(Clone, Copy, Debug)]
pub enum ScenarioValue {
    Switch(bool),
    Whole(i64),
    Number(f64),
    Numbers(&'static [f64]),
    Choice(&'static str),
    Text(&'static str),
    Unconvertible,
}

#[derive(Debug, Deserialize)]
struct ExpectedRecord {
    operator: String,
    changes: BTreeMap<String, String>,
}

pub struct ScenarioFolders {
    pub records: PathBuf,
    pub inputs: PathBuf,
    pub outputs: PathBuf,
}

impl ScenarioFolders {
    pub fn of_this_checkout(outputs: PathBuf) -> Self {
        let records = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../melyth-engine/crates/engine/reference-record/operators");
        let inputs = records.join("start-files/inputs");

        Self { records, inputs, outputs }
    }

    pub fn start_file(&self, scenario: &OperatorScenario) -> PathBuf {
        self.records.join("start-files").join(scenario.start_file)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ScenarioRecordError {
    #[error("{path} could not be read: {source}")]
    Unreadable { path: PathBuf, source: std::io::Error },
    #[error("a line of {path} is not a record: {source}")]
    NotARecord { path: PathBuf, source: JsonFileError },
    #[error("the expected record is not gzip text: {0}")]
    NotGzipText(String),
}

fn lines_of(bytes: &[u8]) -> Result<Vec<String>, ScenarioRecordError> {
    let text = std::str::from_utf8(bytes).map_err(|error| ScenarioRecordError::NotGzipText(error.to_string()))?;

    Ok(text.lines().filter(|line| !line.trim().is_empty()).map(str::to_owned).collect())
}

fn records_of(path: &Path, lines: &[String]) -> Result<Vec<ExpectedRecord>, ScenarioRecordError> {
    lines
        .iter()
        .map(|line| {
            decoded_json_text(line).map_err(|source| ScenarioRecordError::NotARecord { path: path.to_owned(), source })
        })
        .collect()
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, ScenarioRecordError> {
    std::fs::read(path).map_err(|source| ScenarioRecordError::Unreadable { path: path.to_owned(), source })
}

pub fn read_expected_changes(
    folders: &ScenarioFolders,
) -> Result<HashMap<String, BTreeMap<String, String>>, ScenarioRecordError> {
    let path = folders.records.join("expected.jsonl.gz");
    let unpacked = gunzipped(&read_bytes(&path)?)?;
    let lines = lines_of(&unpacked)?;
    let records = records_of(&path, &lines)?;

    Ok(records.into_iter().map(|record| (record.operator, record.changes)).collect())
}

fn gunzipped(packed: &[u8]) -> Result<Vec<u8>, ScenarioRecordError> {
    const EXTRA: u8 = 4;
    const NAME: u8 = 8;
    const COMMENT: u8 = 16;
    const HEADER_CHECK: u8 = 2;

    if packed.get(..2) != Some(&[0x1f, 0x8b][..]) || packed.len() < 10 {
        return Err(ScenarioRecordError::NotGzipText("no gzip header".to_owned()));
    }

    let flags = packed[3];
    let mut start = 10;

    if flags & EXTRA != 0 {
        start += 2 + usize::from(u16::from_le_bytes([packed[start], packed[start + 1]]));
    }

    for flag in [NAME, COMMENT] {
        if flags & flag != 0 {
            let field_end = packed[start..].iter().position(|byte| *byte == 0);

            start +=
                field_end.ok_or_else(|| ScenarioRecordError::NotGzipText("a text field never ends".to_owned()))? + 1;
        }
    }

    if flags & HEADER_CHECK != 0 {
        start += 2;
    }

    miniz_oxide::inflate::decompress_to_vec(&packed[start..])
        .map_err(|error| ScenarioRecordError::NotGzipText(format!("{error:?}")))
}

pub fn named_values(scenario: &OperatorScenario, folders: &ScenarioFolders) -> Result<Vec<NamedValue>, String> {
    scenario.arguments.iter().map(|argument| named_value(argument, folders)).collect()
}

fn named_value(argument: &ScenarioArgument, folders: &ScenarioFolders) -> Result<NamedValue, String> {
    let operator_value = match argument.value {
        ScenarioValue::Switch(switch) => OperatorValue::Switch(switch),
        ScenarioValue::Whole(whole) => OperatorValue::Whole(whole),
        ScenarioValue::Number(number) => OperatorValue::Number(number),
        ScenarioValue::Numbers(numbers) => OperatorValue::Numbers(numbers.to_vec()),
        ScenarioValue::Choice(identifier) => OperatorValue::Choice(identifier.to_owned()),
        ScenarioValue::Text(text) => OperatorValue::Text(placed_path(text, folders)),
        ScenarioValue::Unconvertible => {
            return Err(format!(
                "argument {}: a unconvertible value the operator connection does not carry",
                argument.name
            ));
        }
    };

    Ok(NamedValue { name: argument.name.to_owned(), value: operator_value })
}

fn placed_path(text: &str, folders: &ScenarioFolders) -> String {
    if let Some(relative) = text.strip_prefix(INPUT_TOKEN) {
        return format!("{}{relative}", folders.inputs.display());
    }
    if let Some(relative) = text.strip_prefix(OUTPUT_TOKEN) {
        return format!("{}{relative}", folders.outputs.display());
    }

    text.to_owned()
}
