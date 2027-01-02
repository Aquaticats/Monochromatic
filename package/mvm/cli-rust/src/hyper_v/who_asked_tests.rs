//! What:
//!  Runs two Hyper-V destroy commands at once in this one process,
//!  each with its own environment,
//!  home,
//!  runtime folder and SSH stand-in,
//!  and checks that each command answers from its own caller.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment,
//!  folder and home must reach only that command.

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
///     `Answer` says whether a command was answered or handed over,
///     and `answer` reads one command line from who asked.
///     Their siblings are each provider folder's own answer function.
/// Why:
///     The dispatcher is the one place the command line reaches the Hyper-V folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the map that holds one command's environment.
use std::collections::HashMap;

/// Import the filesystem calls that write the stand-in script and hosts file.
use std::fs;

/// Import the owned operating-system string type of the environment entries.
use std::ffi::OsString;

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
/// // await Promise.all([runA(), runB()])
/// ```
use std::sync::{
    Arc,
    Barrier,
};

/// Import the JSON encoder that builds the command variables.
use serde_json::Value;

/// Import the real home helper for a short runtime folder.
use monochromatic_empty_home::real_home_path;

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// One answered command's streams and status.
/// What:
///     `Answered` holds what the dispatcher answered as standard output,
/// standard error and exit status.
///     Its sibling is the hand-over answer,
/// which this control refuses.
/// Why:
///     Each concurrent command must answer itself instead of handing over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answered = [string, string, number];
/// ```
type Answered = (String, String, i32);

/// Write one SSH stand-in that logs the child's marker and working folder and succeeds.
/// What:
///     `write_stand_in` writes an executable shell script that appends one line naming
///     its environment's marker and its current folder to the log path in its environment.
///     Its sibling is the second command's stand-in.
/// Why:
///     Only a command whose caller's environment and working folder reached ssh can log that line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStandIn(path: Path): void { writeFileSync(path, script, { mode: 0o755 }); }
/// ```
fn write_stand_in(path: &Path) {
    // What: the shell script that logs the caller's marker and folder.
    // Why:  a wrong environment or folder writes nothing or another value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\nprintf '%s %s\\n' "$MVM_WA_MARKER" "$(pwd)" >> "$MVM_WA_LOG"\nexit 0\n`;
    // ```
    let script: String = String::from(
        "#!/bin/sh\nprintf '%s %s\\n' \"$MVM_WA_MARKER\" \"$(pwd)\" >> \"$MVM_WA_LOG\"\nexit 0\n",
    );
    fs::write(path, script).expect("the stand-in script must be writable");
    // What: the script's executable permission bits.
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

/// Make who asked for one Hyper-V destroy over one stand-in,
/// folder and home.
/// What:
///     `who_for_destroy` builds the words,
/// environment,
/// folder,
/// home and streams for one command.
///     Its sibling is the second command built from the other stand-in.
/// Why:
///     Two commands in one process differ only in the environment,
/// folder and home that decide their answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForDestroy(root: Path, name: string, script: Path, work: Path, home: Path): WhoAsked { ... }
/// ```
fn who_for_destroy(
    root: &Path,
    name: &str,
    script: &Path,
    work: &Path,
    home: &Path,
    runtime: &Path,
) -> WhoAsked {
    // What: the environment of this one command.
    // Why:  its variables name its hosts file, SSH stand-in, runtime folder and root folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map<string, string>();
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    let hosts_file: PathBuf = root.join(format!("hosts-{name}.jsonc"));
    fs::write(
        hosts_file.as_path(),
        format!("{{\"hosts\":{{\"win-{name}\":{{\"backends\":[\"hyper-v\"]}}}}}}\n"),
    )
    .expect("the hosts file must be writable");
    environment.insert(
        OsString::from("MVM_HOSTS_FILE"),
        hosts_file.as_os_str().to_os_string(),
    );
    let script_words: String =
        serde_json::to_string(&[Value::from(script.to_string_lossy().into_owned())])
            .expect("the stand-in path must encode as JSON");
    environment.insert(
        OsString::from("MVM_HOST_SSH_COMMAND"),
        OsString::from(script_words.as_str()),
    );
    environment.insert(
        OsString::from("XDG_RUNTIME_DIR"),
        runtime.as_os_str().to_os_string(),
    );
    let root_folder: PathBuf = root.join(format!("host-root-{name}"));
    fs::create_dir_all(root_folder.as_path()).expect("the host root must be creatable");
    environment.insert(
        OsString::from("MVM_HOST_ROOT_FOLDER"),
        root_folder.as_os_str().to_os_string(),
    );
    let records: PathBuf = root.join(format!("records-{name}"));
    environment.insert(
        OsString::from("MVM_PROVIDER_RECORDS_DIR"),
        records.as_os_str().to_os_string(),
    );
    let log: PathBuf = root.join(format!("log-{name}.txt"));
    environment.insert(OsString::from("MVM_WA_LOG"), log.as_os_str().to_os_string());
    environment.insert(OsString::from("MVM_WA_MARKER"), OsString::from(name));
    environment.insert(OsString::from("HOME"), home.as_os_str().to_os_string());
    // What: the command's caller with the Hyper-V destroy words and its own environment.
    // Why:  the dispatcher reads every part from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'hyper-v', 'destroy', name], environment, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            OsString::from("--backend"),
            OsString::from("hyper-v"),
            OsString::from("destroy"),
            OsString::from(name),
        ],
        environment,
        working_folder: Some(work.to_path_buf()),
        home: Some(home.to_path_buf()),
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
    // Why:  only the answered variant proves the Hyper-V folder used this caller's environment.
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
        // A help call names its own kind so the control reports which one happened.
        Answer::Help {
            ..
        } => Err(String::from("the command asked for help")),
        // A wrong command line names the parser's refusal text.
        Answer::Refusal {
            error,
        } => Err(format!("the command line was refused: {error}")),
        // A refused backend word names the sentence the dispatcher printed.
        Answer::Backend {
            sentence,
        } => Err(format!("the backend was refused: {sentence}")),
        // Any other answer means the call did not reach this caller's stand-in.
        Answer::HandOver => Err(String::from("the command was not answered")),
    };
}

/// Two commands at once in one process each answer from their own environment,
/// folder and home.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two hyper-v commands at once keep their environments, folders and homes apart', () => { ... });
/// ```
#[test]
fn two_commands_at_once_each_answer_from_their_own_environment() {
    // What: the parent folder of the disposable folder holding both stand-ins and folders.
    // Why:  scratch stays under the crate's target folder and nothing outlives the control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scratchParent = join(process.cwd(), 'target/tmp');
    // ```
    let scratch_parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(scratch_parent.as_path()).expect("the test temp folder must be creatable");
    // What: the disposable folder for this control.
    // Why:  its files are removed when the control ends.
    let root: TempDir = Builder::new()
        .prefix("mvm-hyper-v-who-asked-")
        .tempdir_in(scratch_parent.as_path())
        .expect("the case folder must be creatable");
    // What: the script both commands start as their host SSH stand-in.
    // Why:  it logs the caller's marker and folder, which proves both came from who asked.
    let script: PathBuf = root.path().join("stand-in.sh");
    write_stand_in(script.as_path());
    // What: the first and second command's working and home folders.
    // Why:  each command's stand-in checks its own folder and each data folder stands under its own home.
    let first_work: PathBuf = root.path().join("work-first");
    let first_home: PathBuf = root.path().join("home-first");
    fs::create_dir_all(first_work.as_path()).expect("the first work folder must be creatable");
    fs::create_dir_all(first_home.as_path()).expect("the first home folder must be creatable");
    let second_work: PathBuf = root.path().join("work-second");
    let second_home: PathBuf = root.path().join("home-second");
    fs::create_dir_all(second_work.as_path()).expect("the second work folder must be creatable");
    fs::create_dir_all(second_home.as_path()).expect("the second home folder must be creatable");
    // What: the short parent folder holding both runtime folders.
    // Why:  the socket path must stay under the Unix socket path limit.
    let runtime_parent: PathBuf = real_home_path("temp/agent");
    fs::create_dir_all(runtime_parent.as_path()).expect("the runtime parent must be creatable");
    let first_runtime: TempDir = Builder::new()
        .prefix("wa-h1-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the first runtime folder must be creatable");
    let second_runtime: TempDir = Builder::new()
        .prefix("wa-h2-")
        .tempdir_in(runtime_parent.as_path())
        .expect("the second runtime folder must be creatable");
    // What: the first command's caller.
    // Why:  its environment names the first hosts file, stand-in, runtime folder and name.
    let first_who: WhoAsked = who_for_destroy(
        root.path(),
        "alpha",
        script.as_path(),
        first_work.as_path(),
        first_home.as_path(),
        first_runtime.path(),
    );
    // What: the second command's caller.
    // Why:  its environment names the second hosts file, stand-in, runtime folder and name.
    let second_who: WhoAsked = who_for_destroy(
        root.path(),
        "beta",
        script.as_path(),
        second_work.as_path(),
        second_home.as_path(),
        second_runtime.path(),
    );
    // What: the gate that releases both command threads together.
    // Why:  both commands must be in flight while the other answers.
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    let first_start: Arc<Barrier> = Arc::clone(&start);
    let second_start: Arc<Barrier> = Arc::clone(&start);
    // What: the first command's thread.
    // Why:  both commands must run at the same time in this one process.
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    // What: the second command's thread.
    // Why:  both commands must run at the same time in this one process.
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    // What: what the first command answered, or why its thread ended without an answer.
    let first_result: Result<Answered, String> = match first_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the first command thread panicked")),
    };
    // What: what the second command answered, or why its thread ended without an answer.
    let second_result: Result<Answered, String> = match second_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the second command thread panicked")),
    };
    // What: the first command's answer.
    let first_answer: Answered = match first_result {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    // What: the second command's answer.
    let second_answer: Answered = match second_result {
        // The second command answered with its own streams and status.
        Ok(answer) => answer,
        // The second command did not answer itself.
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 1);
    assert_eq!(second_answer.2, 1);
    assert!(first_answer.1.contains("named alpha"));
    assert!(second_answer.1.contains("named beta"));
    assert!(!first_answer.1.contains("named beta"));
    assert!(!second_answer.1.contains("named alpha"));
    // What: the first command's stand-in log.
    // Why:  its lines prove ssh ran with the first caller's environment and folder.
    let first_log: String = fs::read_to_string(root.path().join("log-alpha.txt"))
        .expect("the first log must be readable");
    assert!(!first_log.is_empty());
    for line in first_log.lines() {
        assert!(line.starts_with(&format!("alpha {}", first_work.display())));
    }
    // What: the second command's stand-in log.
    // Why:  its lines prove ssh ran with the second caller's environment and folder.
    let second_log: String = fs::read_to_string(root.path().join("log-beta.txt"))
        .expect("the second log must be readable");
    assert!(!second_log.is_empty());
    for line in second_log.lines() {
        assert!(line.starts_with(&format!("beta {}", second_work.display())));
    }
    assert!(first_runtime.path().join("mvm-host-ssh").is_dir());
    assert!(second_runtime.path().join("mvm-host-ssh").is_dir());
}
