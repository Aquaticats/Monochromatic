//! What:
//!  The simulated cargo-mutants report writer behind the fake Podman stand-in.
//! Why:
//!  The captured campaign evidence and scoring order come from this exact simulation.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // fake-mutants-simulation.ts
//! ```

/// Import ordered JSON builders and compact rendering.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::{
    JsObject,
    JsValue,
};
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import Node-compatible path joining.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// Import ordered environment lookup and filesystem writing.
use std::collections::BTreeMap;
use std::fs;
/// Import append mode and writing for report lists.
use std::fs::OpenOptions;
use std::io::Write;

/// What:
///  `TESTED_IMAGE_ID` is the tested image ID the stand-in reports.
/// Why:
///  The corpus uses sixty-four `a` digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'a'.repeat(64)
/// ```
pub(super) const TESTED_IMAGE_ID: &str =
    "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

/// What:
///  `CAMPAIGN_IMAGE_ID` is the campaign image ID the stand-in build writes.
/// Why:
///  The corpus uses sixty-four `b` digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'b'.repeat(64)
/// ```
pub(super) const CAMPAIGN_IMAGE_ID: &str =
    "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";

/// What:
///  `CONTAINER_ID` is the container ID the stand-in create prints.
/// Why:
///  The corpus uses sixty-four `c` digits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'c'.repeat(64)
/// ```
pub(super) const CONTAINER_ID: &str =
    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc";

/// What:
///  `FakePodmanState` keeps one fixture case's simulated container and report state.
/// Why:
///  Calls,
///  containerfiles,
///  scoring order and the created container persist across runs of one case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { calls, containerfiles, scoredLog, createdArgs, starts }
/// ```
#[derive(Default)]
pub struct FakePodmanState {
    /// Recorded Podman argument lists in call order.
    pub calls: Vec<Vec<String>>,
    /// Copied Containerfile texts in build order.
    pub containerfiles: Vec<String>,
    /// Lines the simulated cargo-mutants appended to `scored.log`.
    pub scored_log: Vec<String>,
    /// Arguments of the last `podman create` call.
    pub created_args: Option<Vec<String>>,
    /// Number of simulated cargo-mutants starts so far.
    pub starts: i64,
}

/// What:
///  `list_of` reads one comma-separated fixture environment list.
/// Why:
///  Missed,
///  timeout and mutant names arrive in this simple shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (process.env[name] || '').split(',').filter(Boolean)
/// ```
fn list_of(
    environment: &BTreeMap<String, String>,
    name: &str,
) -> Vec<String> {
    // What: Read the optional environment value and split it on commas.
    // Why:  Empty entries are omitted as the stand-in does.
    let Some(value) = environment.get(name) else {
        return Vec::new();
    };
    return value
        .split(',')
        .filter(|item| return !item.is_empty())
        .map(String::from)
        .collect();
}

/// What:
///  `complete_lines` reads complete newline-terminated lines from a file.
/// Why:
///  A kill can tear the last line and cargo-mutants leaves it out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split('\n').slice(0, -1)
/// ```
fn complete_lines(path: &str) -> Vec<String> {
    // What: Return an empty list for an absent file.
    // Why:  A fresh attempt has no seed file yet.
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    // What: Split on newlines and remove the final piece.
    // Why:  Only newline-terminated lines count as complete.
    let mut lines: Vec<String> = text.split('\n').map(String::from).collect();
    if !lines.is_empty() {
        let _removed: Option<String> = lines.pop();
    }
    return lines;
}

/// What:
///  `sanitized_log_name` replaces every non-ASCII-alphanumeric character with an underscore.
/// Why:
///  cargo-mutants names one log file per mutant this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// name.replace(/[^a-z0-9]/gi, '_')
/// ```
fn sanitized_log_name(name: &str) -> String {
    // What: Walk every character of the mutant name.
    // Why:  ASCII letters and digits survive while punctuation becomes underscores.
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

/// What:
///  `write_outcomes` writes one compact simulated `outcomes.json`.
/// Why:
///  The composed report reader parses this exact record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeFileSync(outcomesPath, JSON.stringify({ outcomes, total_mutants, ...counts, success: 0 }))
/// ```
fn write_outcomes(
    out: &str,
    entries: &[JsObject],
    counts: &[i64; 4],
) {
    // What: Build the ordered outcome record.
    // Why:  JavaScript object key order follows these insertions.
    let mut record: JsObject = JsObject::new();
    let array: Vec<JsValue> = entries
        .iter()
        .map(|entry| return JsValue::object(entry.clone()))
        .collect();
    record.set(String::from("outcomes"), JsValue::array(array));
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
    // What: Render compact JSON into outcomes.json.
    // Why:  The stand-in writes compact JSON with no newline.
    let text: String = stringify_compact(&JsValue::object(record));
    fs::write(join_path(out, "outcomes.json"), text).expect("outcomes written");
}

/// What:
///  `entry_of` builds one outcome entry for a mutant name and summary.
/// Why:
///  The composed report reads the nested mutant name and summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { scenario: { Mutant: { name } }, summary }
/// ```
fn entry_of(
    name: &str,
    outcome: &str,
) -> JsObject {
    // What: Build the inner mutant name object.
    // Why:  The outcome reader expects `scenario.Mutant.name`.
    let mut mutant: JsObject = JsObject::new();
    mutant.set(String::from("name"), JsValue::string(name));
    // What: Wrap it under the Mutant object.
    // Why:  This mirrors the cargo-mutants outcome tree.
    let mut scenario: JsObject = JsObject::new();
    scenario.set(String::from("Mutant"), JsValue::object(mutant));
    // What: Build the entry with its summary.
    // Why:  Composition compares this summary for each mutant.
    let mut entry: JsObject = JsObject::new();
    entry.set(String::from("scenario"), JsValue::object(scenario));
    entry.set(String::from("summary"), JsValue::string(outcome));
    return entry;
}

/// What:
///  `simulate_cargo_mutants` writes the simulated report and returns its exit status.
/// Why:
///  The stand-in start call must produce the same evidence a container would.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// simulateCargoMutants();
/// ```
pub(super) fn simulate_cargo_mutants(
    state: &mut FakePodmanState,
    environment: &BTreeMap<String, String>,
) -> i32 {
    // What: Read the mutants to score from the environment.
    // Why:  No mutants means the start exits zero without writing a report.
    let mutants: Vec<String> = if environment.contains_key("FAKE_MUTANTS") {
        list_of(environment, "FAKE_MUTANTS")
    } else if environment.get("FAKE_OUTCOMES").map(String::as_str) == Some("1") {
        vec![
            String::from("m1"),
            String::from("m2"),
            String::from("m3"),
            String::from("m4"),
            String::from("m5"),
        ]
    } else {
        Vec::new()
    };
    if mutants.is_empty() {
        return 0;
    }
    // What: Read the created container arguments.
    // Why:  The bind mount and command tell the stand-in where and how to write.
    let created: Vec<String> = state
        .created_args
        .clone()
        .expect("created container exists before start");
    let volume_at: usize = created
        .iter()
        .position(|argument| return argument == "--volume")
        .expect("volume argument exists");
    let host: String = created[volume_at + 1]
        .split(':')
        .next()
        .expect("volume host path")
        .to_owned();
    let image_at: usize = created
        .iter()
        .position(|argument| return argument == CAMPAIGN_IMAGE_ID)
        .expect("campaign image id argument exists");
    let command: Vec<String> = created[image_at + 1..].to_vec();
    let filtered: bool = command
        .iter()
        .any(|argument| return argument.starts_with("--cargo-test-arg=--filterset="));
    // What: Count this start like the stand-in's starts file.
    // Why:  Kill start selection uses this number.
    state.starts += 1;
    let start: i64 = state.starts;
    // What: Build the report output directory and read the seeded names.
    // Why:  An iterating start leaves out every previously scored mutant.
    let out: String = join_path(host.as_str(), "mutants.out");
    let previously_caught: String = join_path(out.as_str(), "previously_caught.txt");
    let iterating: bool = command
        .iter()
        .any(|argument| return argument == "--iterate");
    let skipped: Vec<String> = if iterating {
        complete_lines(previously_caught.as_str())
    } else {
        Vec::new()
    };
    // What: Rotate an earlier report directory and create the new layout.
    // Why:  A resumed attempt preserves `mutants.out.old`.
    if std::path::Path::new(out.as_str()).exists() {
        let old: String = join_path(host.as_str(), "mutants.out.old");
        if std::path::Path::new(old.as_str()).exists() {
            fs::remove_dir_all(old.as_str()).expect("old report removed");
        }
        fs::rename(out.as_str(), old.as_str()).expect("report rotated");
    }
    fs::create_dir_all(join_path(out.as_str(), "log")).expect("log directory created");
    fs::create_dir_all(join_path(out.as_str(), "diff")).expect("diff directory created");
    // What: Write the remaining mutant list and seed file.
    // Why:  The campaign report readers read both files.
    let remaining: Vec<String> = mutants
        .iter()
        .filter(|name| return !skipped.contains(name))
        .cloned()
        .collect();
    fs::write(
        join_path(out.as_str(), "mutants.json"),
        stringify_compact(&JsValue::strings(remaining.as_slice())),
    )
    .expect("mutants.json written");
    if iterating {
        let mut seed_text: String = String::new();
        for name in &skipped {
            seed_text.push_str(name);
            seed_text.push('\n');
        }
        fs::write(previously_caught.as_str(), seed_text).expect("seed file written");
    }
    // What: Read the kill switch and outcome lists for this start.
    // Why:  These values decide early stops and each mutant's summary.
    let kill_after: i64 = environment
        .get("FAKE_KILL_AFTER")
        .and_then(|value| return value.parse::<i64>().ok())
        .unwrap_or(-1);
    let kill_start: i64 = environment
        .get("FAKE_KILL_START")
        .and_then(|value| return value.parse::<i64>().ok())
        .unwrap_or(1);
    let missed: Vec<String> = list_of(environment, "FAKE_MISSED");
    let timeout: Vec<String> = list_of(environment, "FAKE_TIMEOUT");
    let unviable: Vec<String> = list_of(environment, "FAKE_UNVIABLE");
    let pass_one_missed: Vec<String> = list_of(environment, "FAKE_PASS_ONE_MISSED");
    let pass_one_timeout: Vec<String> = list_of(environment, "FAKE_PASS_ONE_TIMEOUT");
    let mut counts: [i64; 4] = [0, 0, 0, 0];
    let mut entries: Vec<JsObject> = Vec::new();
    for name in &mutants {
        if skipped.contains(name) {
            continue;
        }
        if kill_after == entries.len() as i64 && kill_start == start {
            return 137;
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
        entries.push(entry_of(name.as_str(), outcome));
        fs::write(
            join_path(
                join_path(out.as_str(), "log").as_str(),
                format!("{}.log", sanitized_log_name(name.as_str())).as_str(),
            ),
            format!("{name}\n"),
        )
        .expect("mutant log written");
        write_outcomes(out.as_str(), entries.as_slice(), &counts);
        let list_path: String = join_path(out.as_str(), format!("{outcome}.txt").as_str());
        let mut list_file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(list_path.as_str())
            .expect("outcome list opened");
        list_file
            .write_all(format!("{name}\n").as_bytes())
            .expect("outcome list appended");
        state.scored_log.push(format!("{start}:{name}"));
    }
    if entries.is_empty() {
        write_outcomes(out.as_str(), entries.as_slice(), &counts);
    }
    if counts[2] > 0 {
        return 3;
    }
    if counts[1] > 0 {
        return 2;
    }
    return 0;
}
