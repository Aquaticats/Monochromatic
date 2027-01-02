//! Controls for one Beam create call that never answers and the sentence its deadline prints.

/// Import the call under test and its outcome type.
use super::{
    CreateRunOutcome,
    run_beam_new,
};

/// Import the failure sentence builder the create uses.
use crate::beam::beam_create_text::beam_failure_text;

/// Import the environment calls that place the stand-in's world.
use std::env;

/// Import the filesystem calls that write the stand-in's world.
use std::fs;

/// Import the permission bits that make a program executable.
use std::os::unix::fs::PermissionsExt as _;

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

/// Find Node on this test process's `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const nodeOnPath = () => process.env.PATH.split(':').map(f => join(f, 'node')).find(isExecutable);
/// ```
fn node_on_path() -> PathBuf {
    let path = env::var_os("PATH").expect("this test needs PATH to find Node");
    for folder in env::split_paths(path.as_os_str()) {
        let candidate: PathBuf = folder.join("node");
        if let Ok(metadata) = fs::metadata(candidate.as_path())
            && metadata.is_file()
            && ((metadata.permissions().mode() & 0o111) != 0)
        {
            return candidate;
        }
    }
    panic!("no executable node on PATH");
}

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
    // SAFETY: this test binary has no other test that reads this variable.
    unsafe {
        env::set_var("MVM_FAKE_BEAM_DIR", state.as_os_str());
    }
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
        node.to_str().expect("the Node path must be UTF-8"),
        leading.as_slice(),
        args.as_slice(),
        DEADLINE_MS,
    )
    .expect("the hanging call must start");
    let elapsed = started.elapsed();
    let CreateRunOutcome::Answer {
        answer,
    } = outcome
    else {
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
    // SAFETY: this test set this variable itself and no other test reads it.
    unsafe {
        env::remove_var("MVM_FAKE_BEAM_DIR");
    }
}
