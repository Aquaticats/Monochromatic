//! What:
//!  Runs two host-backend commands at once in this one process,
//!  each with its own environment,
//!  hosts file,
//!  host folder and runtime folder,
//!  and checks that each command answers from its own caller.
//! Why:
//!  A server answers many commands in one process,
//!  and no host command may read this process's environment,
//!  folder or streams when its caller differs.

// What: `#![cfg(unix)]` builds these controls only on Unix systems.
// Why:  the stand-in SSH program and the SSH layer are Unix calls.
#![cfg(unix)]

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller handed to the dispatcher,
///     `WhoAskedParts` builds one from a test's words and environment,
///     and `AskedToEnd` is the command's own ending request.
///     Their siblings are the process-wide value `main` builds.
/// Why:
///     Both commands run in this process with different parts,
/// so they must not share process state.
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

/// Import the dispatcher's answer type and answer function.
/// What:
///     `answer` reads one command line from who asked and answers it,
///     and `Answer` says whether a command was answered or handed over.
///     Their siblings are the provider folders that answer each backend.
/// Why:
///     The dispatcher is the one place the command line reaches the host commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the real home path helper for a short runtime folder.
/// What:
///     `real_home_path` resolves one relative path under this account's home folder.
///     Its sibling is the test harness's empty home override for the test process.
/// Why:
///     A Unix socket path is short,
/// and the manifest folder of a worktree can be too long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// import { homedir } from 'node:os';
/// ```
use monochromatic_empty_home::real_home_path;

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the owned operating-system string type of words and environment values.
use std::ffi::OsString;

/// Import the filesystem calls that build each caller's sandbox world.
use std::fs;

/// Import the program starter that asks Node for its own path.
/// What:
///     `Command` starts another program with its words.
///     Its sibling is the command builder `program_command` the integration tests use.
/// Why:
///     The stand-in command needs Node's absolute path without reading this process's environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { execFileSync } from 'node:child_process';
/// ```
use std::process::Command;

/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the barrier that releases both command threads together.
/// What:
///     `Barrier` holds threads until the stated count reaches it.
///     Its sibling `Mutex` guards data,
/// not a shared start moment.
/// Why:
///     Both commands must run while the other is in flight.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Promise.all([runA(), runB()])
/// ```
use std::sync::{
    Arc,
    Barrier,
};

/// Import the JSON encoder that writes each caller's hosts file.
use serde_json::Value;

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// One answered command's streams and status.
/// What:
///     `Answered` holds what the dispatcher printed on both streams and the exit status.
///     Its sibling is the hand-over answer,
/// which this control refuses.
/// Why:
///     Each concurrent command must answer itself instead of handing over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answered = { stdout: string; stderr: string; status: number };
/// ```
type Answered = (String, String, i32);

/// One caller's disposable host world and its own folders.
/// What:
///     `Caller` holds one home,
///     runtime folder,
///     host root,
///     stand-in state,
///     hosts file,
///     records folder,
///     alias and SSH stand-in command.
///     Its sibling is the second caller built beside it.
/// Why:
///     Two commands in one process differ only in these caller facts.
struct Caller {
    /// The disposable root kept alive while the command runs.
    _root: TempDir,
    /// The short runtime folder kept alive while the command runs.
    _runtime_dir: TempDir,
    /// The made-up SSH alias this caller's hosts file names.
    alias: String,
    /// This caller's home folder.
    home: PathBuf,
    /// This caller's runtime folder.
    runtime: PathBuf,
    /// This caller's host root folder.
    host_root: PathBuf,
    /// This caller's stand-in state folder.
    state: PathBuf,
    /// This caller's hosts file.
    hosts: PathBuf,
    /// This caller's provider-record folder.
    records: PathBuf,
    /// The `MVM_HOST_SSH_COMMAND` JSON array naming the stand-in.
    ssh_command: String,
}

/// Find Node on this test process's `PATH`.
/// What:
///     `node_on_path` answers one executable `node` folder entry.
///     Its sibling is the test's own stand-in command builder.
/// Why:
///     The stand-in SSH program is a TypeScript file Node runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nodeOnPath(): Path { ... }
/// ```
fn node_on_path() -> PathBuf {
    let output = Command::new("node")
        .arg("-e")
        .arg("process.stdout.write(process.execPath)")
        .output()
        .expect("Node must start to answer its own path");
    assert!(output.status.success(), "Node must report its own path");
    let text: String = String::from_utf8(output.stdout).expect("Node prints UTF-8 path text");
    return PathBuf::from(text);
}

/// Build one caller with its own folders and hosts file.
/// What:
///     `make_caller` creates the home,
///     runtime,
///     host root,
///     state,
///     records folder and hosts file of one caller.
///     Its sibling is `who_for`,
/// which turns the caller into `WhoAsked`.
/// Why:
///     The two concurrent commands must not share any folder or file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeCaller(prefix: string, alias: string): Caller { ... }
/// ```
fn make_caller(
    prefix: &str,
    alias: &str,
    node: &Path,
    stand_in: &Path,
) -> Caller {
    let scratch_parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(scratch_parent.as_path()).expect("the test temp folder must be creatable");
    let root: TempDir = Builder::new()
        .prefix(prefix)
        .tempdir_in(scratch_parent.as_path())
        .expect("the caller folder must be creatable");
    let home: PathBuf = root.path().join("home");
    fs::create_dir_all(home.as_path()).expect("the home folder must be creatable");
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let runtime_dir: TempDir = Builder::new()
        .prefix("hw-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the runtime folder must be creatable");
    let runtime: PathBuf = runtime_dir.path().to_path_buf();
    let host_root: PathBuf = root.path().join("host-root");
    fs::create_dir_all(host_root.as_path()).expect("the host root must be creatable");
    let state: PathBuf = root.path().join("ssh-state");
    fs::create_dir_all(state.as_path()).expect("the state folder must be creatable");
    let records: PathBuf = root.path().join("provider-records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    let hosts: PathBuf = root.path().join("hosts.jsonc");
    let hosts_text: String =
        format!("{{\n  \"hosts\":{{\"{alias}\":{{\"backends\":[\"windows-sandbox\"]}}}}\n}}\n");
    fs::write(hosts.as_path(), hosts_text).expect("the hosts file must be writable");
    let words: Vec<String> = vec![
        node.to_str()
            .expect("the Node path must be UTF-8")
            .to_owned(),
        stand_in
            .to_str()
            .expect("the stand-in path must be UTF-8")
            .to_owned(),
    ];
    let ssh_command: String =
        serde_json::to_string(&words).expect("the stand-in command must encode as JSON");
    return Caller {
        _root: root,
        _runtime_dir: runtime_dir,
        alias: alias.to_owned(),
        home,
        runtime,
        host_root,
        state,
        hosts,
        records,
        ssh_command,
    };
}

/// Write one ready Windows Sandbox note into a caller's host root.
/// What:
///     `write_note` writes one note JSON file under the caller's host root.
///     Its sibling is `write_open_sandboxes`.
/// Why:
///     The listing reads its rows from these notes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeNote(caller: Caller, attempt: string, name: string, machineId: string) { ... }
/// ```
fn write_note(
    caller: &Caller,
    attempt: &str,
    name: &str,
    machine_id: &str,
) {
    let folder: String = format!("{}/{}", caller.host_root.display(), attempt);
    let notes_folder: PathBuf = caller.host_root.join("notes");
    fs::create_dir_all(notes_folder.as_path()).expect("the notes folder must be creatable");
    let mut object = serde_json::Map::new();
    object.insert("attempt".to_owned(), Value::from(attempt));
    object.insert("backend".to_owned(), Value::from("windows-sandbox"));
    object.insert("computer".to_owned(), Value::from("computer-one"));
    object.insert("createdAt".to_owned(), Value::from("2027-01-01T00:00:00Z"));
    object.insert("folder".to_owned(), Value::from(folder.as_str()));
    object.insert("name".to_owned(), Value::from(name));
    object.insert("pid".to_owned(), Value::from(1));
    object.insert("state".to_owned(), Value::from("ready"));
    object.insert("machineId".to_owned(), Value::from(machine_id));
    let path: PathBuf = notes_folder.join(format!("{attempt}.json"));
    let text: String = Value::Object(object).to_string();
    fs::write(path.as_path(), format!("{text}\n")).expect("the note file must be writable");
}

/// Write the open sandbox identifiers a caller's stand-in host answers with.
/// What:
///     `write_open_sandboxes` writes the stand-in's `sandboxes.json` for its alias.
///     Its sibling is `write_note`.
/// Why:
///     A ready note's state is running only when its identifier is in this list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeOpenSandboxes(caller: Caller, ids: string[]) { ... }
/// ```
fn write_open_sandboxes(
    caller: &Caller,
    ids: &[&str],
) {
    let alias_folder: PathBuf = caller.state.join(caller.alias.as_str());
    fs::create_dir_all(alias_folder.as_path()).expect("the alias folder must be creatable");
    let value = Value::Array(
        ids.iter()
            .map(|id| return Value::from(*id))
            .collect::<Vec<Value>>(),
    );
    fs::write(
        alias_folder.join("sandboxes.json").as_path(),
        value.to_string(),
    )
    .expect("the sandbox list must be writable");
}

/// Build one caller's `WhoAsked` with its own environment and home.
/// What:
///     `who_for` fills the caller's environment,
///     folder,
///     streams and ending request for one command.
///     Its sibling is the second caller built from the other folders.
/// Why:
///     Both commands run in this process and differ only in this value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoFor(caller: Caller, args: string[], extraEnv: [string, string][]): WhoAsked { ... }
/// ```
fn who_for(
    caller: &Caller,
    args: &[&str],
    extra_env: &[(&str, &str)],
) -> WhoAsked {
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    let entries: Vec<(&str, String)> = vec![
        ("HOME", caller.home.to_string_lossy().into_owned()),
        (
            "XDG_RUNTIME_DIR",
            caller.runtime.to_string_lossy().into_owned(),
        ),
        ("MVM_FAKE_HOST_ALIAS", caller.alias.clone()),
        (
            "MVM_FAKE_SSH_DIR",
            caller.state.to_string_lossy().into_owned(),
        ),
        (
            "MVM_HOST_ROOT_FOLDER",
            caller.host_root.to_string_lossy().into_owned(),
        ),
        (
            "MVM_HOSTS_FILE",
            caller.hosts.to_string_lossy().into_owned(),
        ),
        ("MVM_HOST_SSH_COMMAND", caller.ssh_command.clone()),
        ("MVM_HOST_COMMAND_TIMEOUT_MS", String::from("30000")),
        ("MVM_HOST_CONNECTION_IDLE_SECONDS", String::from("30")),
        ("MVM_HOST_CONNECTION_PROBE_MS", String::from("500")),
        (
            "MVM_PROVIDER_RECORDS_DIR",
            caller.records.to_string_lossy().into_owned(),
        ),
        ("MONOCHROMATIC_WARN", String::from("false")),
    ];
    for (name, value) in entries {
        environment.insert(OsString::from(name), OsString::from(value));
    }
    for (name, value) in extra_env {
        environment.insert(OsString::from(*name), OsString::from(*value));
    }
    let mut words: Vec<OsString> = vec![
        OsString::from("--backend"),
        OsString::from("windows-sandbox"),
    ];
    for argument in args {
        words.push(OsString::from(*argument));
    }
    return WhoAsked::from_parts(WhoAskedParts {
        words,
        environment,
        working_folder: Some(caller.home.clone()),
        home: Some(caller.home.clone()),
        output: Box::new(std::io::sink()),
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Run one command line in this process and answer its streams and status.
/// What:
///     `answered` calls the dispatcher and answers its answered streams and status,
///     or an error word when the call handed over.
///     Its sibling is the dispatcher answer `Answer`.
/// Why:
///     The control wants one answered command,
/// never a hand-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answered(who: WhoAsked): Answered | Error { ... }
/// ```
fn answered(who: &WhoAsked) -> Result<Answered, String> {
    let found: Answer = answer_command_line(who);
    return match found {
        // Both streams and the status are the answer this command produced.
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => Ok((stdout, stderr, status)),
        // A hand-over means the call did not reach this caller's host.
        Answer::HandOver => Err(String::from("the command was handed over")),
        // A backend refusal names the backend word.
        Answer::Backend {
            sentence,
        } => Err(format!("the backend was refused: {sentence}")),
        // A refused call was not parsed as this test expected.
        Answer::Refusal {
            error: _error,
        } => Err(String::from("the call was refused")),
        // A help page was not the answer this test expected.
        Answer::Help {
            error: _error,
        } => Err(String::from("help was printed")),
    };
}

/// Join one command thread and answer what it returned.
/// What:
///     `joined` turns a thread result into the thread's answer or a panic word.
///     Its sibling is `answered`.
/// Why:
///     Both command threads are joined before either result is compared.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function joined(result: unknown, name: string): Answered | Error { ... }
/// ```
fn joined(
    result: std::thread::Result<Result<Answered, String>>,
    name: &str,
) -> Result<Answered, String> {
    return match result {
        // The thread returned its command's answer.
        Ok(answer) => answer,
        // The thread panicked before answering.
        Err(_) => Err(format!("the {name} command thread panicked")),
    };
}

/// Two Windows Sandbox listings at once in one process each answer from their own caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two host commands at once keep their callers apart', () => { ... });
/// ```
#[test]
fn two_host_commands_at_once_each_answer_from_their_own_caller() {
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let first: Caller = make_caller("mvm-host-who-a-", "made-up-host-a", &node, &stand_in);
    write_note(&first, "attempt-a", "wa-a", "sb-a");
    write_open_sandboxes(&first, &["sb-a"]);
    let second: Caller = make_caller("mvm-host-who-b-", "made-up-host-b", &node, &stand_in);
    write_note(&second, "attempt-b", "wb-b", "sb-b");
    write_open_sandboxes(&second, &["sb-b"]);
    let first_who: WhoAsked = who_for(&first, &["list"], &[]);
    let second_who: WhoAsked = who_for(&second, &["list"], &[]);
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    let first_start: Arc<Barrier> = Arc::clone(&start);
    let second_start: Arc<Barrier> = Arc::clone(&start);
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    let first_answer: Answered = match joined(first_thread.join(), "first") {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    let second_answer: Answered = match joined(second_thread.join(), "second") {
        // The second command answered with its own streams and status.
        Ok(answer) => answer,
        // The second command did not answer itself.
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 0);
    assert_eq!(second_answer.2, 0);
    assert_eq!(first_answer.1, "");
    assert_eq!(second_answer.1, "");
    assert!(first_answer.0.contains("wa-a") && first_answer.0.contains("running"));
    assert!(second_answer.0.contains("wb-b") && second_answer.0.contains("running"));
    assert!(first_answer.0.contains("made-up-host-a"));
    assert!(second_answer.0.contains("made-up-host-b"));
    assert!(!first_answer.0.contains("wb-b"));
    assert!(!second_answer.0.contains("wa-a"));
}

/// Two destroys at once read each caller's logger settings and hosts file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two host destroy preflights keep their callers apart', () => { ... });
/// ```
#[test]
fn two_host_destroy_preflights_read_their_own_caller() {
    let node: PathBuf = node_on_path();
    let stand_in: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../cli/src/backend/hosts/fixture.ssh-stand-in.ts");
    let plain: Caller = make_caller(
        "mvm-host-who-plain-",
        "made-up-host-plain",
        &node,
        &stand_in,
    );
    let ignored: Caller = make_caller(
        "mvm-host-who-ignored-",
        "made-up-host-ignored",
        &node,
        &stand_in,
    );
    let plain_who: WhoAsked = who_for(&plain, &["destroy", "missing"], &[]);
    let ignored_who: WhoAsked = who_for(
        &ignored,
        &["destroy", "missing"],
        &[("MONOCHROMATIC_LOG_CONSOLE", "stderr")],
    );
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    let plain_start: Arc<Barrier> = Arc::clone(&start);
    let ignored_start: Arc<Barrier> = Arc::clone(&start);
    let plain_thread = std::thread::spawn(move || {
        plain_start.wait();
        return answered(&plain_who);
    });
    let ignored_thread = std::thread::spawn(move || {
        ignored_start.wait();
        return answer_command_line(&ignored_who);
    });
    let plain_answer: Answered = match joined(plain_thread.join(), "plain") {
        // The plain destroy answered with its own refusal.
        Ok(answer) => answer,
        // The plain destroy did not answer itself.
        Err(message) => panic!("the plain destroy failed: {message}"),
    };
    let ignored_answer: Answer = match ignored_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(answer) => answer,
        // The thread panicked before answering.
        Err(_) => panic!("the ignored destroy thread panicked"),
    };
    assert_eq!(plain_answer.2, 1);
    let refusal: &str = plain_answer.1.as_str();
    assert!(
        refusal.contains("mvm: no Windows Sandbox named missing stands on host made-up-host-plain")
    );
    assert!(matches!(ignored_answer, Answer::HandOver));
}
