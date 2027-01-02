//! What:
//!  Runs two libvirt listing commands at once in this one process,
//!  each with its own environment and its own virsh stand-in,
//!  and checks that each command answers from its own stand-in.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment and folder must reach only that command.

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
///     Their sibling is each provider folder's own answer function.
/// Why:
///     The dispatcher is the one place the command line reaches the libvirt folder.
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

/// Import the owned operating-system string type of the environment entries.
use std::ffi::OsString;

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

/// Write one virsh stand-in that prints one machine row when its environment and folder match.
/// What:
///     `write_stand_in` writes an executable shell script that prints a table naming the
///     domain its own environment gives,
/// and a different row when its folder is wrong.
///     Its sibling is the second command's stand-in.
/// Why:
///     Only a command whose caller's environment and working folder reached the program can print that row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeStandIn(path: Path): void { writeFileSync(path, script, { mode: 0o755 }); }
/// ```
fn write_stand_in(path: &Path) {
    // What: the shell script that reads the caller's environment and folder.
    // Why:  a wrong environment or folder names another domain the assertion rejects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `#!/bin/sh\nif [ "$(pwd)" = "$MVM_WA_EXPECT_CWD" ]; then name="$MVM_WA_DOMAIN"; else name="wrong-cwd"; fi\nprintf ' Id Name State\\n 1 mvm-%s running\\n' "$name"\n`;
    // ```
    let script: String = String::from(
        "#!/bin/sh\nif [ \"$(pwd)\" = \"$MVM_WA_EXPECT_CWD\" ]; then name=\"$MVM_WA_DOMAIN\"; else name=\"wrong-cwd\"; fi\nprintf ' Id Name State\\n 1 mvm-%s running\\n' \"$name\"\n",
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

/// Make who asked for one libvirt listing over one stand-in and one folder.
/// What:
///     `who_for_listing` builds the words,
/// environment,
/// folder,
/// home and streams for one command.
///     Its sibling is the second command built from the other stand-in.
/// Why:
///     Two commands in one process differ only in the environment and folder that name their stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function whoForListing(root: Path, name: string, script: Path, work: Path, home: Path): WhoAsked { ... }
/// ```
fn who_for_listing(
    root: &Path,
    name: &str,
    script: &Path,
    work: &Path,
    home: &Path,
) -> WhoAsked {
    // What: the environment of this one command.
    // Why:  its variables name its stand-in, its folder and its records folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = new Map<string, string>();
    // ```
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    // What: the JSON array naming this command's stand-in executable.
    // Why:  `parse_json_command` reads it as the executable and its leading words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // environment.set('MVM_VIRSH_COMMAND', JSON.stringify([script.toString()]));
    // ```
    let virsh_command: String = serde_json::to_string(&[Value::from(
        script.to_string_lossy().into_owned(),
    )])
    .expect("the stand-in path must encode as JSON");
    environment.insert(
        OsString::from("MVM_VIRSH_COMMAND"),
        OsString::from(virsh_command),
    );
    // What: the JSON array naming a qemu-img command so no host lookup runs.
    // Why:  both tool variables must be set before `tool_command` skips the PATH and Flatpak probes.
    let qemu_img_command: String = serde_json::to_string(&[Value::from(
        script.to_string_lossy().into_owned(),
    )])
    .expect("the stand-in path must encode as JSON");
    environment.insert(
        OsString::from("MVM_QEMU_IMG_COMMAND"),
        OsString::from(qemu_img_command),
    );
    // What: the domain name this caller's stand-in prints.
    // Why:  the assertion tells the two callers apart by this name.
    environment.insert(OsString::from("MVM_WA_DOMAIN"), OsString::from(name));
    // What: the folder this caller's stand-in must stand in.
    // Why:  a child program started in the process's own folder prints `wrong-cwd` instead.
    environment.insert(
        OsString::from("MVM_WA_EXPECT_CWD"),
        work.as_os_str().to_os_string(),
    );
    // What: the provider-record folder holding no records.
    // Why:  a record read must not hand the listing over before virsh runs.
    let records: PathBuf = root.join(format!("records-{name}"));
    environment.insert(
        OsString::from("MVM_PROVIDER_RECORDS_DIR"),
        records.as_os_str().to_os_string(),
    );
    environment.insert(
        OsString::from("HOME"),
        home.as_os_str().to_os_string(),
    );
    // What: the command's caller with the libvirt listing words and its own environment.
    // Why:  the dispatcher reads every part from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words: ['--backend', 'libvirt', 'list'], environment, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: vec![
            OsString::from("--backend"),
            OsString::from("libvirt"),
            OsString::from("list"),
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
    // Why:  only the answered variant proves the libvirt folder used this caller's environment.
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

/// Two commands at once in one process each answer from their own environment and folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two libvirt commands at once keep their environments and folders apart', () => { ... });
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
        .prefix("mvm-libvirt-who-asked-")
        .tempdir_in(scratch_parent.as_path())
        .expect("the case folder must be creatable");
    // What: the first command's stand-in script.
    // Why:  it answers a listing naming `wa-a` only in its own environment and folder.
    let first_script: PathBuf = root.path().join("first.sh");
    write_stand_in(first_script.as_path());
    // What: the second command's stand-in script.
    // Why:  it answers a listing naming `wa-b` only in its own environment and folder.
    let second_script: PathBuf = root.path().join("second.sh");
    write_stand_in(second_script.as_path());
    // What: the first command's working and home folders.
    // Why:  its stand-in checks this folder and its records stand under this home.
    let first_work: PathBuf = root.path().join("work-first");
    let first_home: PathBuf = root.path().join("home-first");
    fs::create_dir_all(first_work.as_path()).expect("the first work folder must be creatable");
    fs::create_dir_all(first_home.as_path()).expect("the first home folder must be creatable");
    // What: the second command's working and home folders.
    // Why:  its stand-in checks this folder and its records stand under this home.
    let second_work: PathBuf = root.path().join("work-second");
    let second_home: PathBuf = root.path().join("home-second");
    fs::create_dir_all(second_work.as_path()).expect("the second work folder must be creatable");
    fs::create_dir_all(second_home.as_path()).expect("the second home folder must be creatable");
    // What: the first command's caller.
    // Why:  its environment names the first stand-in and its first folder.
    let first_who: WhoAsked = who_for_listing(
        root.path(),
        "wa-a",
        first_script.as_path(),
        first_work.as_path(),
        first_home.as_path(),
    );
    // What: the second command's caller.
    // Why:  its environment names the second stand-in and its second folder.
    let second_who: WhoAsked = who_for_listing(
        root.path(),
        "wa-b",
        second_script.as_path(),
        second_work.as_path(),
        second_home.as_path(),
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
    assert_eq!(first_answer.2, 0);
    assert_eq!(second_answer.2, 0);
    assert_eq!(first_answer.1, "");
    assert_eq!(second_answer.1, "");
    assert!(first_answer.0.contains("wa-a") && first_answer.0.contains("running"));
    assert!(second_answer.0.contains("wa-b") && second_answer.0.contains("running"));
    assert!(!first_answer.0.contains("wa-b"));
    assert!(!second_answer.0.contains("wa-a"));
}
