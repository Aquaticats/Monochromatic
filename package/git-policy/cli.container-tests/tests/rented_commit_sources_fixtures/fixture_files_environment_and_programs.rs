//! Fixture file reading,
//! JSON value builders and isolated fixture Git programming.

use git_policy_cli_container_tests::rented_commit_git_query::GitQueries;
use git_policy_cli_container_tests::rented_commit_git_query::PlainGit;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Map;
use serde_json::Value;
use std::fs;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::process::Output;
use std::time::Duration;
use tempfile::TempDir;

/// Search path of a disposable fixture's Git,
/// matching the TypeScript fixture environment.
pub const FIXTURE_GIT_PATH: &str = "/usr/bin:/bin";

/// One disposable bare remote and checkout pair.
pub struct RepositoryFixture {
    pub folder: PathBuf,
    pub bare: PathBuf,
    pub checkout: PathBuf,
    pub commit: String,
}

/// Root folder of the committed rented commit source fixtures.
pub fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/rented-commit-sources");
}

/// Read one committed fixture JSON file.
pub fn read_fixture(name: &str) -> Value {
    let path: PathBuf = fixture_root().join(name);
    let text: String = fs::read_to_string(&path).expect("fixture file is readable");
    return serde_json::from_str(text.as_str()).expect("fixture file is JSON");
}

/// Make a disposable scratch directory under the package target folder.
pub fn scratch_dir(prefix: &str) -> TempDir {
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("rented-commit-fixture-tests");
    fs::create_dir_all(&base).expect("fixture scratch base exists");
    let safe_prefix: String = prefix.replace('/', "-");
    return tempfile::Builder::new()
        .prefix(safe_prefix.as_str())
        .tempdir_in(base)
        .expect("fixture scratch directory is made under the package target");
}

/// Build one JSON object from named values.
pub fn object_value(entries: Vec<(&str, Value)>) -> Value {
    let mut map: Map<String, Value> = Map::new();
    for (key, value) in entries {
        map.insert(String::from(key), value);
    }
    return Value::Object(map);
}

/// Build one JSON array of strings.
pub fn string_array(value: &[String]) -> Value {
    let mut entries: Vec<Value> = Vec::new();
    for entry in value {
        entries.push(Value::String(entry.clone()));
    }
    return Value::Array(entries);
}

/// Read one JSON array of strings.
pub fn strings(value: &Value) -> Vec<String> {
    let entries: &Vec<Value> = value.as_array().expect("expected array");
    let mut result: Vec<String> = Vec::new();
    for entry in entries {
        result.push(entry.as_str().expect("expected string").to_string());
    }
    return result;
}

/// The isolated child environment for one fixture's Git and shell commands.
pub fn fixture_git_environment(scratch: &Path) -> Vec<(String, String)> {
    let home: PathBuf = scratch.join("home");
    let runtime: PathBuf = scratch.join("runtime");
    let temporary: PathBuf = scratch.join("tmp");
    let cache: PathBuf = scratch.join("cache");
    let config: PathBuf = scratch.join("config");
    let data: PathBuf = scratch.join("data");
    let state: PathBuf = scratch.join("state");
    for directory in [&home, &runtime, &temporary, &cache, &config, &data, &state] {
        fs::create_dir_all(directory).expect("fixture directory is made");
    }
    let separated: Vec<(&str, PathBuf)> = vec![
        ("HOME", home),
        ("XDG_RUNTIME_DIR", runtime),
        ("TMPDIR", temporary.clone()),
        ("TMP", temporary),
        ("XDG_CACHE_HOME", cache),
        ("XDG_CONFIG_HOME", config),
        ("XDG_DATA_HOME", data),
        ("XDG_STATE_HOME", state),
    ];
    let mut variables: Vec<(String, String)> = vec![
        (String::from("GIT_CONFIG_GLOBAL"), String::from(git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG)),
        (String::from("GIT_CONFIG_NOSYSTEM"), String::from("1")),
        (String::from("PATH"), String::from(FIXTURE_GIT_PATH)),
    ];
    for (name, value) in separated {
        variables.push((String::from(name), value.to_string_lossy().into_owned()));
    }
    return variables;
}

/// Build the fixture's plain Git query runner with isolated child environment.
pub fn fixture_git(scratch: &Path) -> PlainGit {
    return PlainGit::with_environment(
        "git",
        fixture_git_environment(scratch),
        vec![String::from("DBUS_SESSION_BUS_ADDRESS")],
    );
}

/// Run one fixture Git command and return its trimmed standard output.
pub fn git_stdout(
    git: &PlainGit,
    directory: &Path,
    args: &[&str],
) -> String {
    let root: String = directory.to_string_lossy().into_owned();
    let outcome = git.query(root.as_str(), args);
    assert_eq!(
        outcome.status, 0,
        "git {args:?} exited {} with stdout {:?}",
        outcome.status, outcome.stdout
    );
    return outcome.stdout.trim().to_string();
}

/// Run one fixture Git command whose standard output is not read.
pub fn git_run(
    git: &PlainGit,
    directory: &Path,
    args: &[&str],
) {
    let root: String = directory.to_string_lossy().into_owned();
    let outcome = git.query(root.as_str(), args);
    assert_eq!(
        outcome.status, 0,
        "git {args:?} exited {} with stdout {:?}",
        outcome.status, outcome.stdout
    );
}

/// Run a fixed fixture program with the isolated environment and a deadline.
pub fn run_fixture_program(
    scratch: &Path,
    program: &str,
    args: &[&str],
) -> Output {
    let mut command: Command = Command::new(program);
    for argument in args {
        command.arg(argument);
    }
    for (name, value) in fixture_git_environment(scratch) {
        command.env(name.as_str(), value.as_str());
    }
    command.env_remove("DBUS_SESSION_BUS_ADDRESS");
    let bound: Duration = Duration::from_secs(60);
    return output_of_within_bound(&mut command, bound)
        .expect("fixture program finishes within its bound");
}

/// Make a bare remote and a checkout with one commit and an optional origin remote.
pub fn make_repository(
    scratch: &Path,
    origin_url: Option<&str>,
    pushed: bool,
    rewrite_to_bare: bool,
    branch: &str,
) -> RepositoryFixture {
    let git: PlainGit = fixture_git(scratch);
    fs::create_dir_all(scratch).expect("fixture folder is made");
    let bare: PathBuf = scratch.join("bare.git");
    let checkout: PathBuf = scratch.join("checkout");
    let bare_text: String = bare.to_string_lossy().into_owned();
    let checkout_text: String = checkout.to_string_lossy().into_owned();
    let initial_branch: String = format!("--initial-branch={branch}");
    git_run(
        &git,
        scratch,
        &["init", "--quiet", "--bare", bare_text.as_str()],
    );
    git_run(
        &git,
        scratch,
        &[
            "init",
            "--quiet",
            initial_branch.as_str(),
            checkout_text.as_str(),
        ],
    );
    git_run(
        &git,
        checkout.as_path(),
        &["config", "user.email", "test@example.invalid"],
    );
    git_run(&git, checkout.as_path(), &["config", "user.name", "Test"]);
    fs::write(checkout.join("tracked.txt"), "one\n").expect("tracked file is written");
    git_run(&git, checkout.as_path(), &["add", "--", "tracked.txt"]);
    git_run(
        &git,
        checkout.as_path(),
        &[
            "commit",
            "--quiet",
            "--message",
            "initial",
            "--",
            "tracked.txt",
        ],
    );
    let commit: String = git_stdout(&git, checkout.as_path(), &["rev-parse", "HEAD"]);
    if let Some(url) = origin_url {
        git_run(&git, checkout.as_path(), &["remote", "add", "origin", url]);
        if rewrite_to_bare {
            let key: String = format!("url.file://{bare_text}.insteadOf");
            git_run(&git, checkout.as_path(), &["config", key.as_str(), url]);
        }
        if pushed {
            git_run(
                &git,
                checkout.as_path(),
                &["push", "--quiet", "origin", branch],
            );
        }
    }
    return RepositoryFixture {
        folder: PathBuf::from(scratch),
        bare,
        checkout,
        commit,
    };
}
