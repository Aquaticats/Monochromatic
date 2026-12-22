//! Direct controls for the default sync deadline and stalled-sync cleanup.
//!
//! What:
//!  Runs the real default sync against a stalled stand-in under a short test deadline and checks the diagnostic and cleanup.
//! Why:
//!  The fixture replay injected a preformatted timeout detail,
//!  so it never drove the real `TimedOut` branch or exercised its temporary-file cleanup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // writeFileAtomically({ file: target, text: '{}\n', runSync: (options) => runCommand({ ...options, deadlineMilliseconds: 400 }) });
//! ```

/// Import JSON maps and values for the child result and fixture reading.
use serde_json::{
    Map,
    Value,
};
/// Import filesystem calls for the evidence folder and stand-in script.
use std::fs;
/// Import executable permission bits for the shell stand-in.
use std::os::unix::fs::PermissionsExt;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import the child process builder for the stalled-sync probe.
use std::process::Command;

/// Import the passed-record file name that names the destination.
use crate::planted_evidence_record::PLANTED_CONTROLS_RECORD_NAME;
/// Import the planted evidence error type built by the operation.
use crate::planted_evidence_error::PlantedEvidenceError;

/// Environment variable naming the disposal root for the stalled-sync child probe.
const STALLED_SYNC_HELPER_ROOT: &str = "GIT_MUTATION_STALLED_SYNC_HELPER_ROOT";
/// Environment variable carrying the short test deadline in milliseconds.
const STALLED_SYNC_TEST_DEADLINE: &str = "GIT_MUTATION_STALLED_SYNC_TEST_DEADLINE";
/// Fixture document captured from the current TypeScript implementation.
const SYNC_PATH_FIXTURE: &str = include_str!(
    "../fixtures/assert-control-obligations/planted-controls-record-sync-path.json"
);

/// Create a disposable scratch folder below the package target directory.
///
/// What:
///  Makes the shared scratch parent and one unique folder inside it.
/// Why:
///  The control writes under the package target directory and never under `/tmp`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdtemp(join(packageRoot, 'target/assert-control-obligations-tests/...'))
/// ```
fn scratch(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("assert-control-obligations-tests");
    fs::create_dir_all(base.as_path()).expect("stalled-sync scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("stalled-sync scratch folder is made");
}

/// Replace the disposable root path with `<root>`.
///
/// What:
///  Replaces every root occurrence in a diagnostic.
/// Why:
///  The captured fixture uses `<root>` for the run directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.split(root).join('<root>')
/// ```
fn normalize_root(
    root: &Path,
    text: &str,
) -> String {
    let root_text: String = root.to_string_lossy().into_owned();
    return text.replace(root_text.as_str(), "<root>");
}

/// Replace the temporary record suffix with `<temp>.tmp`.
///
/// What:
///  Finds the record name followed by a temporary suffix ending in `.tmp`.
/// Why:
///  The writer uses process id,
///  time and counter values that vary per run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.replace(/(planted-controls-passed\.json)\.[^ ]+\.tmp/g, '$1.<temp>.tmp')
/// ```
fn normalize_temporary_suffix(text: &str) -> String {
    let needle: &str = "planted-controls-passed.json.";
    let mut output: String = String::new();
    let mut rest: &str = text;
    while let Some(position) = rest.find(needle) {
        let end_of_needle: usize = position + needle.len();
        output.push_str(&rest[..end_of_needle]);
        let after: &str = &rest[end_of_needle..];
        match after.find(".tmp") {
            Some(temporary_end) => {
                output.push_str("<temp>.tmp");
                rest = &after[temporary_end + 4..];
            }
            None => {
                output.push_str(after);
                rest = "";
            }
        }
    }
    output.push_str(rest);
    return output;
}

/// Write one executable shell stand-in under a disposable folder.
///
/// What:
///  Writes `#!/bin/sh` plus the body and sets mode `0700`.
/// Why:
///  A closed PATH search finds this stalled stand-in named `sync`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await writeFile(join(bin, 'sync'), '#!/bin/sh\n' + body, { mode: 0o700 });
/// ```
fn write_shell_stand_in(
    path: &Path,
    body: &str,
) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).expect("stand-in parent exists");
    }
    let text: String = format!("#!/bin/sh\n{body}");
    fs::write(path, text.as_bytes()).expect("stand-in script is written");
    fs::set_permissions(path, fs::Permissions::from_mode(0o700))
        .expect("stand-in script is executable");
}

/// Child branch that drives the real default sync under the short deadline.
///
/// What:
///  Runs only when the parent sets the helper root and test deadline variables.
/// Why:
///  The stalled process and its PATH belong to a child process rather than the threaded test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await writeFileAtomically({ file: target, text: '{}\n', runSync });
/// ```
#[test]
fn stalled_default_sync_child_probe() {
    let root_text: String = match std::env::var(STALLED_SYNC_HELPER_ROOT) {
        Ok(found) => found,
        Err(_missing) => return,
    };
    let deadline_text: String =
        std::env::var(STALLED_SYNC_TEST_DEADLINE).expect("the child deadline variable is set");
    let test_deadline: u64 = deadline_text
        .parse()
        .expect("the child deadline is a whole number");
    let root: PathBuf = PathBuf::from(root_text);
    let target: PathBuf = root
        .join("evidence")
        .join(PLANTED_CONTROLS_RECORD_NAME);
    let mut run_sync = |path: &Path, deadline: u64| -> Result<(), PlantedEvidenceError> {
        assert_eq!(
            deadline,
            super::SYNC_DEADLINE_MILLISECONDS,
            "the writer hands its production deadline to sync"
        );
        return super::run_default_sync(path, test_deadline);
    };
    let result = super::write_file_atomically_with_sync(
        target.as_path(),
        "{}\n",
        &mut run_sync,
    );
    let mut recorded: Map<String, Value> = Map::new();
    match result {
        Ok(()) => {
            recorded.insert("ok".to_string(), Value::Bool(true));
        }
        Err(error) => {
            let mut caught: Map<String, Value> = Map::new();
            caught.insert("name".to_string(), Value::String(error.name().to_string()));
            caught.insert(
                "message".to_string(),
                Value::String(error.message().to_string()),
            );
            recorded.insert("error".to_string(), Value::Object(caught));
        }
    }
    let result_text: String =
        serde_json::to_string(&Value::Object(recorded)).expect("child result serializes");
    fs::write(root.join("result.json"), result_text.as_bytes())
        .expect("child result file is written");
}

/// Check that a stalled default sync reports its short deadline and keeps the prior record.
///
/// What:
///  Runs the child probe with a `sync` that stops itself,
///  then checks the error line and that only the prior record remains.
/// Why:
///  This is the real `TimedOut` path and temporary cleanup the injected fixture never exercised.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rejects(writeFileAtomically({ file: target, text: '{}\n', runSync }), (error) => {
///   expect(String(error)).toContain('still running after 400 ms');
/// });
/// expect(await readdir(evidence)).toEqual([plantedControlsRecordName]);
/// ```
#[test]
fn stalled_default_sync_reports_its_deadline_and_keeps_the_prior_record() {
    let fixture: Value =
        serde_json::from_str(SYNC_PATH_FIXTURE).expect("the sync path fixture is JSON");
    assert_eq!(
        fixture["productionDeadlineMilliseconds"].as_u64(),
        Some(super::SYNC_DEADLINE_MILLISECONDS),
        "the captured production deadline matches the constant"
    );
    let test_deadline: u64 = fixture["testDeadlineMilliseconds"]
        .as_u64()
        .expect("the fixture names a short test deadline");
    let prior_text: String = fixture["priorText"]
        .as_str()
        .expect("the fixture carries prior record text")
        .to_string();
    let expected_entries: Vec<String> = fixture["expectedEntries"]
        .as_array()
        .expect("the fixture carries expected entries")
        .iter()
        .map(|entry| return String::from(entry.as_str().expect("entry is text")))
        .collect();
    let case: &Value = fixture["cases"]
        .as_array()
        .expect("the fixture carries cases")
        .iter()
        .find(|entry| return entry["operation"].as_str() == Some("write-file-atomically-short-deadline"))
        .expect("the stalled case exists");
    let expected: &Value = &case["expected"];
    let root = scratch("stalled-sync-");
    let evidence: PathBuf = root.path().join("evidence");
    fs::create_dir_all(evidence.as_path()).expect("evidence folder is created");
    let target: PathBuf = evidence.join(PLANTED_CONTROLS_RECORD_NAME);
    fs::write(target.as_path(), prior_text.as_bytes()).expect("prior record is written");
    let bin: PathBuf = root.path().join("bin");
    write_shell_stand_in(bin.join("sync").as_path(), "kill -STOP $$\n");
    let runtime: PathBuf = root.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("runtime folder is created");
    let output = Command::new(std::env::current_exe().expect("test executable path reads"))
        .args([
            "--exact",
            "planted_evidence_record_write::sync_deadline_tests::stalled_default_sync_child_probe",
            "--nocapture",
        ])
        .env_clear()
        .env("PATH", bin.as_path())
        .env("HOME", root.path())
        .env("XDG_RUNTIME_DIR", runtime.as_path())
        .env(STALLED_SYNC_HELPER_ROOT, root.path())
        .env(STALLED_SYNC_TEST_DEADLINE, test_deadline.to_string())
        .output()
        .expect("stalled sync child probe runs");
    assert!(
        output.status.success(),
        "the stalled sync child failed: {}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    let result_text: String = fs::read_to_string(root.path().join("result.json"))
        .expect("the child result is readable");
    let result: Value =
        serde_json::from_str(result_text.as_str()).expect("the child result is JSON");
    let caught: &Value = &result["error"];
    let actual_name: String = caught["name"]
        .as_str()
        .expect("the child recorded the error name")
        .to_string();
    let actual_message: String = caught["message"]
        .as_str()
        .expect("the child recorded the error message")
        .to_string();
    let normalized_message: String =
        normalize_temporary_suffix(normalize_root(root.path(), actual_message.as_str()).as_str());
    assert_eq!(
        actual_name,
        expected["name"].as_str().expect("expected name is text"),
        "the stalled sync outer error name differs"
    );
    assert_eq!(
        normalized_message,
        expected["message"].as_str().expect("expected message is text"),
        "the stalled sync message differs"
    );
    assert!(
        normalized_message.contains(format!("still running after {test_deadline} ms").as_str()),
        "the diagnostic names the tested deadline: {normalized_message}"
    );
    let read = fs::read_dir(evidence.as_path()).expect("evidence directory is readable");
    let mut entries: Vec<String> = Vec::new();
    for entry_result in read {
        let entry = entry_result.expect("evidence entry is readable");
        entries.push(entry.file_name().to_string_lossy().into_owned());
    }
    entries.sort();
    assert_eq!(entries, expected_entries, "temporary record was left behind");
    assert_eq!(
        fs::read_to_string(target.as_path()).expect("prior record is readable"),
        prior_text,
        "the prior record changed"
    );
}
