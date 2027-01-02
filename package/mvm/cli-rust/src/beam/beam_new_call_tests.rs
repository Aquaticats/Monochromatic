//! Controls for one Beam create call that never answers and the sentence its deadline prints.

/// Import the call under test.
use super::run_beam_new;

/// Import the failure sentence builder the create uses.
use crate::beam::beam_create_text::beam_failure_text;

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller this control hands the create call,
///     `WhoAskedParts` builds one from a test's environment and streams,
///     and `AskedToEnd` is the create's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     The call reads its world folder from this caller's environment rather than the test process's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/who-asked-for-a-command/core-rust/src/lib.rs
/// ```
use monochromatic_who_asked_for_a_command::{
    AskedToEnd,
    WhoAsked,
    WhoAskedParts,
};

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the owned operating-system string type of one environment entry.
use std::ffi::OsString;

/// Import the filesystem calls that write the stand-in's world.
use std::fs;

/// Import the helper that finds Node on this test process's `PATH`.
use monochromatic_empty_home::node_on_path;

/// Import the path types naming the stand-in and the TypeScript module.
use std::path::{
    Path,
    PathBuf,
};

/// Import the process builder that runs today's TypeScript sentence function.
use std::process::Command;

/// Import the spans that bound the deadline case.
use std::time::{
    Duration,
    Instant,
};

/// Milliseconds one hanging `beam vm new` gets before its deadline ends it.
const DEADLINE_MS: u64 = 250;

/// Longest the deadline case may take before it is red.
const MOST_ELAPSED: Duration = Duration::from_secs(4);

/// Ask today's TypeScript `beamFailureText` for the sentence of one answer.
fn today_sentence(
    node: &Path,
    answer_json: &str,
) -> String {
    let module: PathBuf =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/src/backend/beam-failure.ts");
    let script: &str = "const { pathToFileURL } = await import('node:url'); const mod = await import(pathToFileURL(process.argv[1]).href); process.stdout.write(mod.beamFailureText(JSON.parse(process.argv[2])))";
    let output = Command::new(node)
        .args(["--input-type=module", "--eval", script])
        .arg(module.as_os_str())
        .arg(answer_json)
        .output()
        .expect("today's sentence function must run");
    assert_eq!(
        output.status.code(),
        Some(0),
        "today's sentence function must answer zero: {:?}",
        String::from_utf8_lossy(output.stderr.as_slice())
    );
    return String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
}

/// Make who asked for the hanging create call with its world folder in its own environment.
/// What:
///     `who_for_state` builds the caller whose environment names the stand-in's world folder.
///     Its sibling is the create call under test.
/// Why:
///     The call reads the world folder from its caller instead of a process-wide variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForState(state) { return WhoAsked.fromParts({ words: [], environment: new Map([['MVM_FAKE_BEAM_DIR', state]]), workingFolder: state, ... }); }
/// ```
fn who_for_state(state: &Path) -> WhoAsked {
    // What: this caller's environment naming the stand-in's world folder.
    // Why:  the stand-in reads the world from the caller's environment.
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    environment.insert(
        OsString::from("MVM_FAKE_BEAM_DIR"),
        state.as_os_str().to_owned(),
    );
    // What: the caller with the world folder in its environment and working folder.
    // Why:  the call reads every part from this value.
    return WhoAsked::from_parts(WhoAskedParts {
        words: Vec::new(),
        environment,
        working_folder: Some(state.to_path_buf()),
        home: Option::None,
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// A hanging `beam vm new` ends at its deadline and words the failure as today's program does.
#[test]
fn a_beam_that_answers_nothing_ends_at_its_deadline_and_says_todays_words() {
    let root = tempfile::Builder::new()
        .prefix("mvm-beam-create-deadline-")
        .tempdir()
        .expect("the deadline folder must be creatable");
    let state: PathBuf = root.path().to_path_buf();
    fs::write(
        state.join("world.json").as_path(),
        "{\"machines\":{},\"newHangs\":true}",
    )
    .expect("the stand-in world must be writable");
    let who: WhoAsked = who_for_state(state.as_path());
    let node = node_on_path();
    let stand_in = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/beam/fixture.beam-cli-stand-in.ts");
    let leading: Vec<String> = vec![
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let args: Vec<String> = [
        "vm",
        "new",
        "--cpu",
        "4",
        "--memory",
        "8192",
        "--cpu-tier",
        "spot",
        "--no-desktop",
        "--no-ssh",
        "--ttl",
        "900",
        "--idle-action",
        "pause",
        "--auto-resume",
        "mvm-dev-deadline",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let started = Instant::now();
    let outcome = run_beam_new(
        &who,
        node.to_str().expect("the Node path must be UTF-8"),
        leading.as_slice(),
        args.as_slice(),
        DEADLINE_MS,
    )
    .expect("the hanging call must start");
    let elapsed = started.elapsed();
    let Some(answer) = outcome else {
        panic!("no signal was sent");
    };
    assert!(answer.timed_out, "the deadline must end the hanging call");
    assert_eq!(
        answer.status, None,
        "the killed call must carry no exit status"
    );
    assert!(
        elapsed < MOST_ELAPSED,
        "the deadline must end the call before the stand-in's own timer, took {elapsed:?}"
    );
    let mut answer_fields = serde_json::Map::new();
    answer_fields.insert(
        "status".to_owned(),
        answer
            .status
            .map_or(serde_json::Value::Null, serde_json::Value::from),
    );
    answer_fields.insert(
        "stdout".to_owned(),
        serde_json::Value::from(answer.stdout.as_str()),
    );
    answer_fields.insert(
        "stderr".to_owned(),
        serde_json::Value::from(answer.stderr.as_str()),
    );
    answer_fields.insert(
        "timedOut".to_owned(),
        serde_json::Value::from(answer.timed_out),
    );
    let answer_json: String = serde_json::Value::Object(answer_fields).to_string();
    assert_eq!(
        beam_failure_text(&answer),
        today_sentence(node.as_path(), answer_json.as_str()),
        "the deadline failure must word itself as today's program does"
    );
}
