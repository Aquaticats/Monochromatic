//! What:
//!  Runs two commands at once in this one process,
//!  each with its own environment,
//!  working folder and provider record,
//!  and checks that each command answers from its own caller.
//! Why:
//!  A server answers many commands in one process,
//!  and each command's environment,
//!  folder and files must reach only that command.

// What: `#![cfg(unix)]` builds these controls only on Unix systems.
// Why:  the stand-in scripts and executable permissions are Unix calls.
#![cfg(unix)]

/// Import who asked for a command and its parts.
/// What:
///     `WhoAsked` is the caller handed to the dispatcher,
///     and `WhoAskedParts` and `AskedToEnd` build one from a test's pieces.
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
///     and `Answer` says whether a command was answered,
///     refused for its backend word,
///     or handed over.
///     Their siblings are the provider folders that answer each backend.
/// Why:
///     The dispatcher is the one place the command line reaches these commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // package/mvm/cli-rust/src/answering_commands/command_line_answer.rs
/// ```
use crate::answering_commands::command_line_answer::{
    Answer,
    answer as answer_command_line,
};

/// Import the write trait the test output writer implements.
/// What:
///     `Write` is the standard library's trait for writing bytes.
///     Its sibling `Read` reads bytes instead.
/// Why:
///     A test output destination keeps the bytes a command streamed to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Node's Writable stream.
/// ```
use std::io::Write;

/// Import the mutex that guards the shared byte buffer.
use std::sync::Mutex;

/// Import the reference-counted pointer shared with the test output writer.
use std::sync::Arc;

/// Import the operating-system strings a caller's words and environment use.
use std::ffi::OsString;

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
use std::sync::Barrier;

/// Import the JSON encoder that builds the Podman command variable.
use serde_json::Value;

/// Import the disposable folder builder.
use tempfile::{
    Builder,
    TempDir,
};

/// A clock half an hour after the stand-in line's moment,
/// inside the naughty window;
/// a boundary input.
const HALF_HOUR_LATER_MS: i64 = 1_798_750_800_000;

/// A clock three hours after the stand-in line's moment,
/// outside the naughty window;
/// a boundary input.
const THREE_HOURS_LATER_MS: i64 = 1_798_758_900_000;

/// One spot-machine log line a test writes for one provider.
/// What:
///     This JSON text is a stand-in input,
///     not a capture of any program's output,
/// built as `tests/spot_providers.rs` builds the same shape.
/// Why:
///     `spot-providers` answers one provider's verdict from this line.
fn spot_log_line(provider: &str) -> String {
    return format!(
        "{{\"provider\":\"{provider}\",\"readyAt\":\"2026-12-31T20:15:00.000Z\",\"endedAt\":\"2026-12-31T20:15:00.000Z\",\"end\":\"taken-away\",\"reason\":\"spot-taken-back\"}}"
    );
}

/// One shared byte buffer written through a `Write` implementation.
/// What:
///     `SharedBytes` holds one reference to the bytes the command writer and the test read.
///     Its sibling is a plain `Vec`,
/// which one side would own alone.
/// Why:
///     The test reads the bytes streamed to a caller's output after the command returned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes: Buffer = Buffer.alloc(0);
/// ```
struct SharedBytes {
    /// The bytes written so far,
    /// guarded for the test's read after the write.
    bytes: Arc<Mutex<Vec<u8>>>,
}

impl Write for SharedBytes {
    /// Append every byte of one write to the shared buffer.
    fn write(
        &mut self,
        chunk: &[u8],
    ) -> std::io::Result<usize> {
        // What: the shared buffer, taking the lock if another thread holds it.
        // Why:  the test reads the bytes only after the command returned.
        let mut buffer = match self.bytes.lock() {
            // No other thread holds the buffer.
            Ok(guard) => guard,
            // A panicking reader poisoned the lock; the bytes still append.
            Err(poisoned) => poisoned.into_inner(),
        };
        buffer.extend_from_slice(chunk);
        // What: the count of bytes accepted.
        // Why:  the writer reports a full write of every chunk.
        return Ok(chunk.len());
    }

    /// Flush nothing because every write already appended to memory.
    fn flush(&mut self) -> std::io::Result<()> {
        return Ok(());
    }
}

/// Make one shared byte buffer and a writer that appends to it.
/// What:
///     `shared_bytes` answers the reader handle and the boxed writer for one stream.
///     Its sibling is the test that reads the bytes through `text_of`.
/// Why:
///     A streamed command's output must be read without this process's standard output.
fn shared_bytes() -> (Arc<Mutex<Vec<u8>>>, Box<dyn Write + Send>) {
    // What: the one shared buffer, starting empty.
    // Why:  the writer appends and the test reads the same bytes later.
    let bytes: Arc<Mutex<Vec<u8>>> = Arc::new(Mutex::new(Vec::new()));
    // What: the writer holding a second reference to the same buffer.
    // Why:  the command takes the writer and the test keeps the buffer.
    let writer: Box<dyn Write + Send> = Box::new(SharedBytes {
        bytes: Arc::clone(&bytes),
    });
    return (bytes, writer);
}

/// Read every byte both sides wrote into a shared buffer.
fn text_of(bytes: &Arc<Mutex<Vec<u8>>>) -> String {
    // What: the shared buffer's bytes while the lock is held.
    // Why:  the test compares the text a command wrote.
    let guard = match bytes.lock() {
        // No other thread holds the buffer.
        Ok(lock) => lock,
        // A panicking writer poisoned the lock; the bytes still read.
        Err(poisoned) => poisoned.into_inner(),
    };
    return String::from_utf8_lossy(guard.as_slice()).into_owned();
}

/// Build one command's environment from its name and value pairs.
/// What:
///     `environment_of` pairs every name with its value as operating-system strings.
///     Its sibling is the caller that reads these entries.
/// Why:
///     Each caller differs only in the entries listed here.
fn environment_of(entries: &[(&str, &str)]) -> HashMap<OsString, OsString> {
    // What: the map that holds this command's variables.
    // Why:  the command reads each variable by its name.
    let mut environment: HashMap<OsString, OsString> = HashMap::new();
    for (name, value) in entries {
        environment.insert(OsString::from(*name), OsString::from(*value));
    }
    return environment;
}

/// Make who asked for one command with the test's words,
/// environment and folder.
/// What:
///     `who_for` builds the parts both command threads differ in,
///     giving the caller its own output writer and an error stream that discards.
///     Its sibling is the second caller built from the other environment and folder.
/// Why:
///     Two callers in one process differ only in these parts,
/// and each answer must follow its own.
fn who_for(
    words: &[&str],
    environment: HashMap<OsString, OsString>,
    folder: &Path,
    output: Box<dyn Write + Send>,
) -> WhoAsked {
    // What: one caller's words as operating-system strings.
    // Why:  the dispatcher reads the command line from them.
    let mut owned_words: Vec<OsString> = Vec::new();
    for word in words {
        owned_words.push(OsString::from(word));
    }
    // What: the caller with its own environment, folder, home and output.
    // Why:  the dispatcher reads every fact from this value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return WhoAsked.fromParts({ words, environment, workingFolder: folder, home: folder, output, error: sink, ... });
    // ```
    return WhoAsked::from_parts(WhoAskedParts {
        words: owned_words,
        environment,
        working_folder: Some(folder.to_path_buf()),
        home: Some(folder.to_path_buf()),
        output,
        error: Box::new(std::io::sink()),
        output_columns: Option::None,
        ending: AskedToEnd::new(),
    });
}

/// Write one executable stand-in script.
/// What:
///     `write_stand_in` writes a shell script and marks it executable.
///     Its sibling is the command whose environment names it.
/// Why:
///     Only the stand-in a command's environment names can produce that command's answer.
fn write_stand_in(
    path: &Path,
    script: &str,
) {
    fs::write(path, script).expect("the stand-in script must be writable");
    // What: the script's full executable permission bits.
    // Why:  the operating system starts a program only when it is executable.
    let mut permissions = fs::metadata(path)
        .expect("the stand-in script must exist")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(path, permissions).expect("the stand-in must be executable");
}

/// Run one command line in this process and answer its answered streams and status.
/// What:
///     `answered` calls the dispatcher and answers its answered streams and status,
///     or an error word when the call refused for its backend or handed over.
///     Its sibling is the dispatcher answer `Answer`.
/// Why:
///     Each control wants an answered command rather than a hand-over.
fn answered(who: &WhoAsked) -> Result<(String, String, i32), String> {
    // What: the dispatcher's answer to this command line.
    // Why:  only the answered variant proves the command read its own caller.
    let found: Answer = answer_command_line(who);
    return match found {
        // Both streams and the status are the answer this command produced.
        Answer::Answered {
            stdout,
            stderr,
            status,
        } => Ok((stdout, stderr, status)),
        // A refusal naming a backend word is not the answer these controls await.
        Answer::Backend {
            sentence,
        } => Err(format!("the call was refused for its backend: {sentence}")),
        // A help, refusal or hand-over answer is not what these controls await.
        _ => Err(String::from("the command was not answered")),
    };
}

/// Make one disposable folder under this package's target folder.
fn scratch_folder(prefix: &str) -> TempDir {
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/tmp");
    fs::create_dir_all(parent.as_path()).expect("the test temp folder must be creatable");
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("the case folder must be creatable");
}

/// Run two commands at once and answer both results.
/// What:
///     `both` starts both threads behind one barrier and joins them,
///     turning a panicked thread into an error word.
///     Its sibling is each control's own assertion on the two answers.
/// Why:
///     Both controls need the two commands in flight at the same moment.
fn both(
    first_who: WhoAsked,
    second_who: WhoAsked,
) -> (
    Result<(String, String, i32), String>,
    Result<(String, String, i32), String>,
) {
    // What: the gate that releases both command threads together.
    // Why:  both commands must be in flight while the other answers.
    let start: Arc<Barrier> = Arc::new(Barrier::new(2));
    let first_start: Arc<Barrier> = Arc::clone(&start);
    let first_thread = std::thread::spawn(move || {
        first_start.wait();
        return answered(&first_who);
    });
    let second_start: Arc<Barrier> = Arc::clone(&start);
    let second_thread = std::thread::spawn(move || {
        second_start.wait();
        return answered(&second_who);
    });
    let first_result = match first_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the first command thread panicked")),
    };
    let second_result = match second_thread.join() {
        // The thread returned the dispatcher's answer.
        Ok(result) => result,
        // The thread panicked before answering.
        Err(_) => Err(String::from("the second command thread panicked")),
    };
    return (first_result, second_result);
}

/// Two spot-providers commands at once each answer from their own log and clock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two spot-providers commands at once keep their environments apart', () => { ... });
/// ```
#[test]
fn two_spot_providers_commands_at_once_each_answer_from_their_own_environment() {
    let root: TempDir = scratch_folder("mvm-answering-spot-who-");
    // What: the first command's log folder, holding a line for Beam.
    // Why:  only the folder its environment names holds Beam's line.
    let beam_folder: PathBuf = root.path().join("beam-log");
    fs::create_dir_all(beam_folder.as_path()).expect("the log folder must be creatable");
    fs::write(
        beam_folder.join("spot-machine-log.jsonl"),
        format!("{}\n", spot_log_line("beam")),
    )
    .expect("the log file must be writable");
    // What: the second command's log folder, holding a line for Amazon.
    // Why:  only the folder its environment names holds Amazon's line.
    let aws_folder: PathBuf = root.path().join("aws-log");
    fs::create_dir_all(aws_folder.as_path()).expect("the log folder must be creatable");
    fs::write(
        aws_folder.join("spot-machine-log.jsonl"),
        format!("{}\n", spot_log_line("aws")),
    )
    .expect("the log file must be writable");
    let half_hour: String = HALF_HOUR_LATER_MS.to_string();
    let three_hours: String = THREE_HOURS_LATER_MS.to_string();
    let beam_path: &str = beam_folder.to_str().expect("the path is UTF-8");
    let aws_path: &str = aws_folder.to_str().expect("the path is UTF-8");
    let words: [&str; 1] = ["spot-providers"];
    // What: the first caller's environment, naming its log and a clock half an hour on.
    let first_who: WhoAsked = who_for(
        &words,
        environment_of(&[
            ("MVM_SPOT_MACHINE_LOG_DIR", beam_path),
            ("MVM_TEST_CLOCK_MS", half_hour.as_str()),
        ]),
        root.path(),
        Box::new(std::io::sink()),
    );
    // What: the second caller's environment, naming its log and a clock three hours on.
    let second_who: WhoAsked = who_for(
        &words,
        environment_of(&[
            ("MVM_SPOT_MACHINE_LOG_DIR", aws_path),
            ("MVM_TEST_CLOCK_MS", three_hours.as_str()),
        ]),
        root.path(),
        Box::new(std::io::sink()),
    );
    let (first_result, second_result) = both(first_who, second_who);
    let first_answer = match first_result {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    let second_answer = match second_result {
        // The second command answered with its own streams and status.
        Ok(answer) => answer,
        // The second command did not answer itself.
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 0);
    assert_eq!(second_answer.2, 0);
    assert!(
        first_answer.0.contains("beam: naughty"),
        "got: {}",
        first_answer.0
    );
    assert!(
        second_answer.0.contains("aws: good"),
        "got: {}",
        second_answer.0
    );
    assert!(!first_answer.0.contains("aws"));
    assert!(!second_answer.0.contains("beam"));
}

/// Two commands at once each refuse with the backend word from their own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two commands at once each name their own backend word', () => { ... });
/// ```
#[test]
fn two_commands_at_once_each_refuse_with_their_own_backend_word() {
    let root: TempDir = scratch_folder("mvm-answering-backend-who-");
    let words: [&str; 1] = ["list"];
    let first_who: WhoAsked = who_for(
        &words,
        environment_of(&[("MVM_BACKEND", "unknown-one")]),
        root.path(),
        Box::new(std::io::sink()),
    );
    let second_who: WhoAsked = who_for(
        &words,
        environment_of(&[("MVM_BACKEND", "unknown-two")]),
        root.path(),
        Box::new(std::io::sink()),
    );
    let first_sentence: String = match answer_command_line(&first_who) {
        // The refusal for an unknown backend word names the candidate.
        Answer::Backend {
            sentence,
        } => sentence,
        // Any other answer is not the refusal this control awaits.
        _ => panic!("the first call must be refused for its backend word"),
    };
    let second_sentence: String = match answer_command_line(&second_who) {
        // The refusal for an unknown backend word names the candidate.
        Answer::Backend {
            sentence,
        } => sentence,
        // Any other answer is not the refusal this control awaits.
        _ => panic!("the second call must be refused for its backend word"),
    };
    assert!(
        first_sentence.contains("unknown-one"),
        "got: {first_sentence}"
    );
    assert!(
        second_sentence.contains("unknown-two"),
        "got: {second_sentence}"
    );
    assert!(!first_sentence.contains("unknown-two"));
    assert!(!second_sentence.contains("unknown-one"));
}

/// Two scan-a-branch commands at once each read the listing of their own folder
/// and start Git with their own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two scans at once each read their own folder', () => { ... });
/// ```
#[test]
fn two_scans_at_once_each_read_their_own_folder_and_git_environment() {
    let root: TempDir = scratch_folder("mvm-answering-scan-who-");
    // What: the folder holding the only Git a caller's PATH names.
    // Why:  it answers an empty branch so a scan that reached it ends clean.
    let bin: PathBuf = root.path().join("bin");
    fs::create_dir_all(bin.as_path()).expect("the bin folder must be creatable");
    write_stand_in(bin.join("git").as_path(), "#!/bin/sh\nexit 0\n");
    // What: the first caller's folder, holding the listing the scan reads.
    // Why:  the relative listing path resolves against this caller's folder.
    let with_listing: PathBuf = root.path().join("with-listing");
    fs::create_dir_all(with_listing.as_path()).expect("the folder must be creatable");
    fs::write(with_listing.join("listing.txt"), "# nothing here\n")
        .expect("the listing must be writable");
    // What: the second caller's folder, holding no listing.
    // Why:  the same relative path must fail against this caller's own folder.
    let without_listing: PathBuf = root.path().join("without-listing");
    fs::create_dir_all(without_listing.as_path()).expect("the folder must be creatable");
    let path_text: &str = bin.to_str().expect("the path is UTF-8");
    let words: [&str; 5] = [
        "scan-a-branch",
        "--base",
        "HEAD~1",
        "--live-listing",
        "listing.txt",
    ];
    let first_who: WhoAsked = who_for(
        &words,
        environment_of(&[("PATH", path_text)]),
        with_listing.as_path(),
        Box::new(std::io::sink()),
    );
    let second_who: WhoAsked = who_for(
        &words,
        environment_of(&[("PATH", path_text)]),
        without_listing.as_path(),
        Box::new(std::io::sink()),
    );
    let (first_result, second_result) = both(first_who, second_who);
    let first_answer = match first_result {
        // The first scan answered with its own streams and status.
        Ok(answer) => answer,
        // The first scan did not answer itself.
        Err(message) => panic!("the first scan failed: {message}"),
    };
    let second_answer = match second_result {
        // The second scan answered with its own streams and status.
        Ok(answer) => answer,
        // The second scan did not answer itself.
        Err(message) => panic!("the second scan failed: {message}"),
    };
    assert_eq!(
        first_answer.2, 0,
        "the scan of the folder holding the listing must end clean; stderr: {}",
        first_answer.1
    );
    assert!(
        first_answer.1.contains("nothing of a refusing class"),
        "got: {}",
        first_answer.1
    );
    assert_eq!(second_answer.2, 2);
    assert!(
        second_answer
            .1
            .contains("no listing could be read at listing.txt"),
        "got: {}",
        second_answer.1
    );
}

/// Two auto exec commands at once each read the provider record of their own environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('two auto exec commands at once read their own records', () => { ... });
/// ```
#[test]
fn two_auto_exec_commands_at_once_each_answer_from_their_own_record() {
    let root: TempDir = scratch_folder("mvm-answering-auto-who-");
    // What: the first command's Podman stand-in, answering status 3 with its own word.
    // Why:  only the stand-in its record's environment names can give this status.
    let first_script: PathBuf = root.path().join("first-podman.sh");
    write_stand_in(
        first_script.as_path(),
        "#!/bin/sh\nprintf 'stand-in-a\\n'\nexit 3\n",
    );
    // What: the second command's Podman stand-in, answering status 4 with its own word.
    // Why:  only the stand-in its record's environment names can give this status.
    let second_script: PathBuf = root.path().join("second-podman.sh");
    write_stand_in(
        second_script.as_path(),
        "#!/bin/sh\nprintf 'stand-in-b\\n'\nexit 4\n",
    );
    // What: the text of one ready Podman record a test writes,
    // a stand-in input built as `tests/auto_exec.rs` builds the same record.
    // Why:  auto exec routes the call through the record its caller's folder holds.
    let ready_record: &str = "{\"version\":1,\"name\":\"dev\",\"provider\":\"podman\",\"state\":\"ready\",\"attempt\":\"attempt-1\",\"createdAt\":\"2027-01-01T00:00:00.000Z\",\"pid\":1,\"processStart\":\"\"}";
    // What: the first command's provider-record folder.
    // Why:  its environment names this folder.
    let first_records: PathBuf = root.path().join("first-records");
    fs::create_dir_all(first_records.as_path()).expect("the records folder must be creatable");
    fs::write(first_records.join("dev.json"), ready_record).expect("the record must be writable");
    // What: the second command's provider-record folder.
    // Why:  its environment names this folder instead.
    let second_records: PathBuf = root.path().join("second-records");
    fs::create_dir_all(second_records.as_path()).expect("the records folder must be creatable");
    fs::write(second_records.join("dev.json"), ready_record).expect("the record must be writable");
    // What: the JSON array naming each command's Podman stand-in.
    // Why:  `parse_podman_command` reads it as the executable and its leading words.
    let first_command: String =
        serde_json::to_string(&[Value::from(first_script.to_string_lossy().into_owned())])
            .expect("the stand-in path must encode as JSON");
    let second_command: String =
        serde_json::to_string(&[Value::from(second_script.to_string_lossy().into_owned())])
            .expect("the stand-in path must encode as JSON");
    let first_records_text: &str = first_records.to_str().expect("the path is UTF-8");
    let second_records_text: &str = second_records.to_str().expect("the path is UTF-8");
    let words: [&str; 6] = ["--backend", "auto", "exec", "dev", "--", "true"];
    let (first_bytes, first_output) = shared_bytes();
    let (second_bytes, second_output) = shared_bytes();
    let first_who: WhoAsked = who_for(
        &words,
        environment_of(&[
            ("MVM_PROVIDER_RECORDS_DIR", first_records_text),
            ("MVM_PODMAN_COMMAND", first_command.as_str()),
        ]),
        root.path(),
        first_output,
    );
    let second_who: WhoAsked = who_for(
        &words,
        environment_of(&[
            ("MVM_PROVIDER_RECORDS_DIR", second_records_text),
            ("MVM_PODMAN_COMMAND", second_command.as_str()),
        ]),
        root.path(),
        second_output,
    );
    let (first_result, second_result) = both(first_who, second_who);
    let first_answer = match first_result {
        // The first command answered with its own streams and status.
        Ok(answer) => answer,
        // The first command did not answer itself.
        Err(message) => panic!("the first command failed: {message}"),
    };
    let second_answer = match second_result {
        // The second command answered with its own streams and status.
        Ok(answer) => answer,
        // The second command did not answer itself.
        Err(message) => panic!("the second command failed: {message}"),
    };
    assert_eq!(first_answer.2, 3);
    assert_eq!(second_answer.2, 4);
    assert_eq!(text_of(&first_bytes), "stand-in-a\n");
    assert_eq!(text_of(&second_bytes), "stand-in-b\n");
}
