//! Inert stand-in for the fixture campaign container simulation,
//! matching fake-mutants-simulation.ts.

use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_error::CampaignRecordError;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_definition::BoxFuture;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_key_parts::CampaignLockGuard;
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_pass_one::{
    PassExecutor,
    PassRunRequest,
    PassRunResult,
};
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_campaign_passes::TwoPassesIntegration;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::rc::Rc;

/// Container create facts compared with captured container arguments.
#[derive(Clone)]
pub struct RequestSnapshot {
    pub container_name: String,
    pub command: Vec<String>,
    pub report_directory: String,
}

/// Simulation state kept across runs of one fixture case.
#[derive(Default)]
pub struct ScenarioState {
    pub start_count: i64,
    pub scored_log: Vec<String>,
    pub requests_by_run: Vec<Vec<RequestSnapshot>>,
}

/// Test integration that runs the stand-in simulation and a no-op lock.
pub struct ScenarioIntegration {
    pub state: Rc<RefCell<ScenarioState>>,
    pub environment: BTreeMap<String, String>,
}

struct NoRelease;

impl CampaignLockGuard for NoRelease {
    fn release(&mut self) -> Result<(), CampaignRecordError> {
        return Ok(());
    }
}

fn list_of(
    environment: &BTreeMap<String, String>,
    name: &str,
) -> Vec<String> {
    let Some(value) = environment.get(name) else {
        return Vec::new();
    };
    return value
        .split(',')
        .filter(|item| return !item.is_empty())
        .map(String::from)
        .collect();
}

fn complete_lines(path: &str) -> Vec<String> {
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    if !lines.is_empty() {
        lines.pop();
    }
    return lines;
}

fn sanitized_log_name(name: &str) -> String {
    let mut result: String = String::new();
    for character in name.chars() {
        if character.is_ascii_alphanumeric() {
            result.push(character);
        } else {
            result.push('_');
        }
    }
    return result;
}

fn write_outcomes(
    out: &str,
    entries: &[JsObject],
    counts: &[i64; 4],
) {
    let mut record: JsObject = JsObject::new();
    record.set(
        String::from("outcomes"),
        JsValue::array(
            entries
                .iter()
                .map(|entry| return JsValue::object(entry.clone()))
                .collect(),
        ),
    );
    record.set(
        String::from("total_mutants"),
        JsValue::number_from_integer(entries.len() as i64),
    );
    record.set(
        String::from("caught"),
        JsValue::number_from_integer(counts[0]),
    );
    record.set(
        String::from("missed"),
        JsValue::number_from_integer(counts[1]),
    );
    record.set(
        String::from("timeout"),
        JsValue::number_from_integer(counts[2]),
    );
    record.set(
        String::from("unviable"),
        JsValue::number_from_integer(counts[3]),
    );
    record.set(String::from("success"), JsValue::number_from_integer(0));
    let text = stringify_compact(&JsValue::object(record));
    fs::write(join_path(out, "outcomes.json"), text).expect("outcomes file written");
}

fn simulate_pass(
    request: &PassRunRequest<'_>,
    environment: &BTreeMap<String, String>,
    state: &mut ScenarioState,
) -> PassRunResult {
    let mutant_names = list_of(environment, "FAKE_MUTANTS");
    let filtered: bool = request
        .command
        .iter()
        .any(|argument| return argument.starts_with("--cargo-test-arg=--filterset="));
    state.start_count += 1;
    let start: i64 = state.start_count;
    let out: String = join_path(request.report_directory, "mutants.out");
    let previously_caught: String = join_path(&out, "previously_caught.txt");
    let iterating: bool = request
        .command
        .iter()
        .any(|argument| return argument == "--iterate");
    let skipped: Vec<String> = if iterating {
        complete_lines(&previously_caught)
    } else {
        Vec::new()
    };
    if fs::metadata(&out).is_ok() {
        let old: String = join_path(request.report_directory, "mutants.out.old");
        if fs::metadata(&old).is_ok() {
            fs::remove_dir_all(&old).expect("old report removed");
        }
        fs::rename(&out, &old).expect("report rotated");
    }
    fs::create_dir_all(join_path(&out, "log")).expect("log directory created");
    fs::create_dir_all(join_path(&out, "diff")).expect("diff directory created");
    let remaining: Vec<String> = mutant_names
        .iter()
        .filter(|name| return !skipped.contains(name))
        .cloned()
        .collect();
    fs::write(
        join_path(&out, "mutants.json"),
        serde_json::to_string(&remaining).expect("mutants list json"),
    )
    .expect("mutants list written");
    if iterating {
        let mut text: String = String::new();
        for name in &skipped {
            text.push_str(name);
            text.push('\n');
        }
        fs::write(&previously_caught, text).expect("seed written");
    }
    let kill_after: Option<i64> = environment
        .get("FAKE_KILL_AFTER")
        .and_then(|value| return value.parse::<i64>().ok());
    let kill_start: i64 = environment
        .get("FAKE_KILL_START")
        .and_then(|value| return value.parse::<i64>().ok())
        .unwrap_or(1);
    let missed = list_of(environment, "FAKE_MISSED");
    let timeout = list_of(environment, "FAKE_TIMEOUT");
    let unviable = list_of(environment, "FAKE_UNVIABLE");
    let pass_one_missed = list_of(environment, "FAKE_PASS_ONE_MISSED");
    let pass_one_timeout = list_of(environment, "FAKE_PASS_ONE_TIMEOUT");
    let mut counts: [i64; 4] = [0, 0, 0, 0];
    let mut entries: Vec<JsObject> = Vec::new();
    for name in &mutant_names {
        if skipped.contains(name) {
            continue;
        }
        if kill_after == Some(entries.len() as i64) && kill_start == start {
            return PassRunResult {
                status: 137,
                signal: String::new(),
            };
        }
        let outcome: &str = if missed.contains(name) {
            "missed"
        } else if timeout.contains(name) {
            "timeout"
        } else if unviable.contains(name) {
            "unviable"
        } else if filtered && pass_one_missed.contains(name) {
            "missed"
        } else if filtered && pass_one_timeout.contains(name) {
            "timeout"
        } else {
            "caught"
        };
        match outcome {
            "caught" => counts[0] += 1,
            "missed" => counts[1] += 1,
            "timeout" => counts[2] += 1,
            _ => counts[3] += 1,
        }
        let mut mutant_obj: JsObject = JsObject::new();
        mutant_obj.set(String::from("name"), JsValue::string(name));
        let mut mutant_wrapper: JsObject = JsObject::new();
        mutant_wrapper.set(String::from("Mutant"), JsValue::object(mutant_obj));
        let mut scenario: JsObject = JsObject::new();
        scenario.set(String::from("scenario"), JsValue::object(mutant_wrapper));
        scenario.set(String::from("summary"), JsValue::string(outcome));
        entries.push(scenario);
        fs::write(
            join_path(
                &join_path(&out, "log"),
                &format!("{}.log", sanitized_log_name(name)),
            ),
            format!("{name}\n"),
        )
        .expect("mutant log written");
        write_outcomes(&out, &entries, &counts);
        let list_path: String = join_path(&out, &format!("{outcome}.txt"));
        let mut list_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&list_path)
            .expect("outcome list opened");
        list_file
            .write_all(format!("{name}\n").as_bytes())
            .expect("outcome list appended");
        state.scored_log.push(format!("{start}:{name}"));
    }
    if entries.is_empty() {
        write_outcomes(&out, &entries, &counts);
    }
    let status: i32 = if counts[2] > 0 {
        3
    } else if counts[1] > 0 {
        2
    } else {
        0
    };
    return PassRunResult {
        status,
        signal: String::new(),
    };
}

impl PassExecutor for ScenarioIntegration {
    fn execute_pass<'future>(
        &'future mut self,
        request: &'future PassRunRequest<'_>,
    ) -> BoxFuture<'future, Result<PassRunResult, CampaignRecordError>> {
        let ScenarioIntegration {
            state,
            environment,
        } = self;
        let mut state_ref = state.borrow_mut();
        let snapshot: RequestSnapshot = RequestSnapshot {
            container_name: String::from(request.container_name),
            command: request.command.to_vec(),
            report_directory: String::from(request.report_directory),
        };
        state_ref
            .requests_by_run
            .last_mut()
            .expect("current run list")
            .push(snapshot);
        let result: PassRunResult = simulate_pass(request, environment, &mut state_ref);
        return Box::pin(async move {
            return Ok(result);
        });
    }
}

impl TwoPassesIntegration for ScenarioIntegration {
    fn acquire_lock(
        &mut self,
        _evidence: &str,
    ) -> Result<Box<dyn CampaignLockGuard>, CampaignRecordError> {
        return Ok(Box::new(NoRelease));
    }
}
