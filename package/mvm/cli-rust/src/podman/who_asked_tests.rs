//! What:
//!  Runs two Podman listing commands at once in this one process,
//!  each with its own environment and its own Podman stand-in,
//!  and checks that each command answers from its own stand-in.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment must reach only that command.

// What: `#![cfg(unix)]` builds these controls only on Unix systems.
// Why:  the stand-in scripts and executable permissions are Unix calls.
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
///     The dispatcher is the one place the command line reaches the Podman folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the Podman command reader and the call that an ending signal may stop.
/// What:
///     `parse_podman_command` reads one caller's configured Podman command,
///     and `run_with_stop` runs a call that who asked's ending request can stop.
///     Their sibling is `run_with`,
/// which knows no ending request.
/// Why:
///     This control proves a stopping Podman call watches the caller's own ending request.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parsePodmanCommand, runWithStop } from './podman-command.ts';
/// ```
use super::podman_command::{
    parse_podman_command,
    run_with_stop,
};

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the filesystem calls that write the stand-in scripts and make them executable.
use std::fs;

/// Import the permission bits that mark a stand-in script executable.
/// What:
///     `PermissionsExt::set_mode` sets a file's Unix permission bits.
///     Its sibling `set_readonly` can only remove write permission.
/// Why:
///     The kernel runs a stand-in script only when it is executable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: chmodSync(path, 0o755).
/// ```
use std::os::unix::fs::PermissionsExt as _;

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

/// Import the JSON encoder that builds the `MVM_PODMAN_COMMAND` value.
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

/// Write one Podman stand-in that answers a listing naming one machine.
/// What:
///     `write_stand_in` writes an executable shell script that prints one JSON row.
///     Its sibling is the second stand-in the other command starts.
/// Why:
///     Only the stand-in a command's environment names can produce that command's rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStandIn(path: Path, machine: string) { writeFileSync(path, `#!/bin/sh\necho '[{"Names":["${machine}"],"State":"running"}]'\n`, { mode: 0o755 }); }
/// ```
fn write_stand_in(
    path: &Path,
    machine: &str,
) {
    // What: the script's one line printing a valid Podman listing with this machine.
    // Why:  the listing reader keeps only names that begin with mvm-.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\necho '[{"Names":["${machine}"],"State":"running"}]'\n`;
    // ```
    let script: String =
        format!("#!/bin/sh\necho '[{{\"Names\":[\"{machine}\"],\"State\":\"running\"}}]'\n");
    fs::write(path, script).expect("the stand-in script must be writable");
    // What: the script's full executable permission bits.
    // Why:  the operating system starts a program only when it is executable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // chmodSync(path, 0o755);
    // ```
    let mut permissions = fs::metadata(path)
        .expect("the stand-in script must exist")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("the stand-in must be executable");
}

/// Make who asked for one Podman listing over one stand-in.
/// What:
///     `who_for_listing` builds the words,
/// environment,
/// folder,
/// home and streams for one command.
///     Its sibling is the second command built from the other stand-in.
/// Why:
///     Two commands in one process differ only in the environment that names their stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForListing(root: Path, script: Path, records: Path): WhoAsked { ... }
/// ```
fn who_for_listing(
    root: &Path,
    script: &Path,
    records: &Path,
) -> WhoAsked {
    // What: the environment of this one command.
    // Why:  its Podman command variable names its own stand-in and its records folder is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map([...]);
    // ```
    let mut environment: HashMap<std::ffi::OsString, std::ffi::OsString> = HashMap::new();
    // What: the JSON array naming this command's stand-in executable.
    // Why:  `parse_json_command` reads it as the executable and its leading words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const podmanCommand = JSON.stringify([script.toString()]);
    // ```
    let podman_command: String =
        serde_json::to_string(&[Value::from(script.to_string_lossy().into_owned())])
            .expect("the stand-in path must encode as JSON");
    environment.insert(
        std::ffi::OsString::from("MVM_PODMAN_COMMAND"),
        std::ffi::OsString::from(podman_command),
    );
    environment.insert(
        std::ffi::OsString::from("MVM_PROVIDER_RECORDS_DIR"),
        records.as_os_str().to_os_string(),
    );
    environment.insert(
        std::ffi::OsString::from("HOME"),
        root.as_os_str().to_os_string(),
    );
    // What: the command's caller with the Podman listing words and its own environment.
    // Why:  the dispatcher reads every part from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'podman', 'list'], environment, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            std::ffi::OsString::from("--backend"),
            std::ffi::OsString::from("podman"),
            std::ffi::OsString::from("list"),
        ],
        environment,
        working_folder: Some(root.to_path_buf()),
        home: Some(root.to_path_buf()),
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
    // What: the dispatcher's answer to this command line.
    // Why:  only the answered variant proves the Podman folder used this caller's environment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = answerCommandLine(who);
    // ```
    let found: Answer = answer_command_line(who);
    return match found {
        // Both streams and the status are the answer this command produced.
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => Ok((stdout, stderr, status)),
        // Any other answer means the call did not reach this caller's stand-in.
        _ => Err(String::from("the command was not answered")),
    };
}

/// Two commands at once in one process each answer from their own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two podman commands at once keep their environments apart', () => { ... });
/// ```
#[test]
fn two_commands_at_once_each_answer_from_their_own_environment() {
    // What: the disposable folder holding both stand-ins, the records folder and the homes.
    // Why:  nothing outlives the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const root = mkdtempSync(join(tmpdir(), 'mvm-podman-who-asked-'));
    // ```
    let scratch_parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(scratch_parent.as_path()).expect("the test temp folder must be creatable");
    let root: TempDir = Builder::new()
        .prefix("mvm-podman-who-asked-")
        .tempdir_in(scratch_parent.as_path())
        .expect("the case folder must be creatable");
    // What: the empty folder holding no provider records for either command.
    // Why:  a record read must not hand the listing over before Podman runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = mkdirSync(join(root.path(), 'records'));
    // ```
    let records: PathBuf = root.path().join("records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    // What: the first command's stand-in script.
    // Why:  it answers a listing naming `wa-a` and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstScript = join(root.path(), 'first.sh');
    // ```
    let first_script: PathBuf = root.path().join("first.sh");
    write_stand_in(first_script.as_path(), "mvm-wa-a");
    // What: the second command's stand-in script.
    // Why:  it answers a listing naming `wa-b` and nothing else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondScript = join(root.path(), 'second.sh');
    // ```
    let second_script: PathBuf = root.path().join("second.sh");
    write_stand_in(second_script.as_path(), "mvm-wa-b");
    // What: the first command's caller.
    // Why:  its environment names the first stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstWho = whoForListing(root.path(), firstScript, records);
    // ```
    let first_who: WhoAsked =
        who_for_listing(root.path(), first_script.as_path(), records.as_path());
    // What: the second command's caller.
    // Why:  its environment names the second stand-in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondWho = whoForListing(root.path(), secondScript, records);
    // ```
    let second_who: WhoAsked =
        who_for_listing(root.path(), second_script.as_path(), records.as_path());
    // What: the gate that releases both command threads together.
    // Why:  both commands must be in flight while the other answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const start = new Barrier(2);
    // ```
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    // What: the first command thread's gate handle.
    // Why:  each thread waits on the same barrier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstStart = start;
    // ```
    let first_start: Arc<Barrier> = Arc::clone(&start);
    // What: the second command thread's gate handle.
    // Why:  each thread waits on the same barrier.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondStart = start;
    // ```
    let second_start: Arc<Barrier> = Arc::clone(&start);
    // What: the first command's thread.
    // Why:  both commands must run at the same time in this one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstResult = Promise.resolve().then(() => { start.wait(); return answered(firstWho); });
    // ```
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    // What: the second command's thread.
    // Why:  both commands must run at the same time in this one process.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondResult = Promise.resolve().then(() => { start.wait(); return answered(secondWho); });
    // ```
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    // What: what each command answered, or why its thread ended without an answer.
    // Why:  both results are compared with their own stand-in's row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstResult = await firstThread;
    // ```
    let first_result: Result<Answered, String> = match first_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the first command thread panicked")),
    };
    // What: what the second command answered, or why its thread ended without an answer.
    // Why:  both results are compared with their own stand-in's row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondResult = await secondThread;
    // ```
    let second_result: Result<Answered, String> = match second_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the second command thread panicked")),
    };
    // What: the first command's answer.
    // Why:  the first thread must have answered rather than handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(firstResult).toEqual(...);
    // ```
    let first_answer: Answered = match first_result {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    // What: the second command's answer.
    // Why:  the second thread must have answered rather than handed over.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(secondResult).toEqual(...);
    // ```
    let second_answer: Answered = match second_result {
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
    assert!(second_answer.0.contains("wa-b") && second_answer.0.contains("running"));
    assert!(!first_answer.0.contains("wa-b"));
    assert!(!second_answer.0.contains("wa-a"));
}

/// A Podman call stops when its own caller asked to end,
/// and not only when this process's signal arrived.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a podman call watches its own caller ending request', () => { ... });
/// ```
#[test]
fn a_stopping_call_watches_its_own_callers_ending_request() {
    let scratch_parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(scratch_parent.as_path()).expect("the test temp folder must be creatable");
    let root: TempDir = Builder::new()
        .prefix("mvm-podman-who-ending-")
        .tempdir_in(scratch_parent.as_path())
        .expect("the case folder must be creatable");
    let records: PathBuf = root.path().join("records");
    fs::create_dir_all(records.as_path()).expect("the records folder must be creatable");
    let script: PathBuf = root.path().join("holding.sh");
    fs::write(script.as_path(), "#!/bin/sh\nsleep 5\n")
        .expect("the stand-in script must be writable");
    let mut permissions = fs::metadata(script.as_path())
        .expect("the stand-in script must exist")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(script.as_path(), permissions).expect("the stand-in must be executable");
    let who: WhoAsked = who_for_listing(root.path(), script.as_path(), records.as_path());
    who.ask_to_end(libc::SIGTERM);
    let command = parse_podman_command(&who).expect("the configured Podman command must parse");
    match run_with_stop(&who, &command, &["ps"], 10_000) {
        Ok(Option::None) => {}
        Ok(Some(_)) => panic!("the call must stop when its own caller asked to end"),
        Err(message) => panic!("the call must stop, not fail: {message}"),
    }
}
