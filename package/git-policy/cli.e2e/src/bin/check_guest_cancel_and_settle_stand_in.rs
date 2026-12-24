//! What:
//!  An inert native stand-in for the `node`,
//!  `mvm` and `tar` programs the guest cancel-and-settle driver starts in its captured fixture tests.
//! Why:
//!  The Rust tests must replay the captured command arrays,
//!  log files,
//!  statuses and shared-folder effects without Node,
//!  shell scripts,
//!  a guest,
//!  a VM or a container service.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const role = path.basename(process.argv[1]);
//! fs.appendFileSync(callsPath, JSON.stringify({ program: role, args }) + '\n');
//! ```
/// The sibling module holding this stand-in's answer rules,
/// call records and counters.
#[path = "check_guest_cancel_and_settle_stand_in/check_guest_cancel_and_settle_stand_in_answers.rs"]
mod check_guest_cancel_and_settle_stand_in_answers;
/// Import the stand-in's rule and call-record readers.
///
/// What:
///     `StandInRule` is one scripted answer rule,
///     `StandInSharedEntry` is one file a rule writes into the shared folder,
///     `choose_rule` picks the first matching rule,
///     `read_answers` reads the scripted rules,
///     `record_call` appends one invocation to the call log,
///     `read_counters` and `write_counters` read and write the call counters,
///     and `write_readable_file` writes a shared-folder file a rule names;
///     their sibling inlining them would bloat this program.
/// Why:
///     the stand-in replays the captured ordered answers and records every call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { chooseRule, readAnswers, recordCall, readCounters, writeCounters, writeReadableFile } from './check-guest-cancel-and-settle-stand-in-answers.ts';
/// ```
use self::check_guest_cancel_and_settle_stand_in_answers::{
    StandInRule,
    StandInSharedEntry,
    choose_rule,
    read_answers,
    read_counters,
    record_call,
    write_counters,
    write_readable_file,
};
/// Import the forward-slash basename of a path.
///
/// What:
///     `basename_posix` answers a path's last segment,
///     splitting on `/` only;
///     its sibling the standard library basename would split on the platform separator.
/// Why:
///     the stand-in decides its role from the program name the caller spells with slashes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { basenamePosix } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::basename_posix;
/// Import the filesystem calls the stand-in makes for its controls and shared folder.
///
/// What:
///     `create_dir_all` makes a folder and its parents,
///     `read_to_string` reads a whole text file,
///     and `remove_file` deletes one file;
///     their sibling `fs::write` would overwrite an existing shared file without notice.
/// Why:
///     the stand-in makes its state folder,
///     reads its scripted answers and clears a marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync, readFileSync, rmSync } from 'node:fs';
/// ```
use std::fs::{
    create_dir_all,
    read_to_string,
    remove_file,
};
/// Import the `Write` trait that gives a file handle its writing methods.
///
/// What:
///     `Write` is the trait with the writing methods of a byte sink;
///     its sibling `BufWriter` would buffer the lines instead of writing each at once.
/// Why:
///     each traced invocation is written to the call log as one whole line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// fs.appendFileSync(callsPath, `${line}\n`);
/// ```
use std::io::Write;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the joined state and shared file paths the stand-in returns.
/// Why:
///     the stand-in joins folders with file names and reads them back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the function that ends the process with a status code.
///
/// What:
///     `exit` ends the whole process at once with the code it is given;
///     its sibling returning an `ExitCode` would only end the main function.
/// Why:
///     the stand-in answers a finished call as a program that exits with its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exit(code);
/// ```
use std::process::exit;

/// Write every shared-folder file a matched rule names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of entries) fs.writeFileSync(join(sharedDir, basename(entry.name)), entry.text);
/// ```
fn write_shared_entries(
    case_dir: &Path,
    entries: &[StandInSharedEntry],
) -> Result<(), String> {
    // Make the shared folder and write each named entry.
    if entries.is_empty() {
        return Ok(());
    }
    let shared_dir: PathBuf = case_dir.join("shared");
    create_dir_all(shared_dir.as_path()).map_err(|error| return error.to_string())?;
    for entry in entries {
        let target: PathBuf = shared_dir.join(basename_posix(entry.name.as_str()));
        write_readable_file(target.as_path(), entry.text.as_str())?;
    }
    return Ok(());
}

/// Answer one tail read from the shared log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = text.split('\n'); if (lines.at(-1) === '') lines.pop(); return lines.at(-1) ?? '';
/// ```
fn last_line_of(text: &str) -> String {
    // Drop one trailing empty piece and answer the last remaining line.
    if text.is_empty() {
        return String::new();
    }
    let mut lines: Vec<&str> = text.split('\n').collect();
    if let Some(last) = lines.last()
        && last.is_empty()
    {
        lines.pop();
    }
    return lines
        .last()
        .map(|line| return (*line).to_owned())
        .unwrap_or_default();
}

/// Replay one `tar` invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status === 0) fs.writeFileSync(file, 'tar archive placeholder\n');
/// ```
fn handle_tar(
    args: &[String],
    status: &mut Option<i32>,
) -> Result<(), String> {
    // Default a tar call to success.
    if status.is_none() {
        *status = Some(0);
    }
    if *status == Some(0)
        && let Some(index) = args.iter().position(|word| return word == "--file")
        && let Some(path_text) = args.get(index + 1)
    {
        // Write the inert archive placeholder the captured tar stand-in wrote.
        return write_readable_file(Path::new(path_text), "tar archive placeholder\n");
    }
    return Ok(());
}

/// The shared log path for one guest file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(sharedDir, path.basename(source));
/// ```
fn shared_entry_path(
    case_dir: &Path,
    source: &str,
) -> PathBuf {
    // Place each pushed or pulled file under its basename in the shared folder.
    return case_dir.join("shared").join(basename_posix(source));
}

/// Replay one `mvm push` invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (status === 0) copyFileSync(from, join(sharedDir, basename(destination)));
/// ```
fn handle_mvm_push(
    args: &[String],
    index: usize,
    case_dir: &Path,
    status: &mut Option<i32>,
) -> Result<(), String> {
    // Default a push call to success.
    if status.is_none() {
        *status = Some(0);
    }
    if *status == Some(0)
        && let Some(from) = args.get(index + 2)
        && let Some(destination) = args.get(index + 3)
    {
        // Make the shared folder and copy the host file under its destination basename.
        let shared_dir: PathBuf = case_dir.join("shared");
        create_dir_all(shared_dir.as_path()).map_err(|error| return error.to_string())?;
        let target: PathBuf = shared_entry_path(case_dir, destination.as_str());
        let _copied: Result<u64, std::io::Error> = std::fs::copy(from, target);
    }
    return Ok(());
}

/// Replay one `mvm pull` invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const exists = fs.existsSync(stored);
/// if (status === undefined) status = exists ? 0 : 1;
/// if (status === 0 && exists) copyFileSync(stored, destination);
/// ```
fn handle_mvm_pull(
    args: &[String],
    index: usize,
    case_dir: &Path,
    status: &mut Option<i32>,
) -> Result<(), String> {
    // Resolve the shared source and host destination paths.
    let Some(source) = args.get(index + 2) else {
        if status.is_none() {
            *status = Some(1);
        }
        return Ok(());
    };
    let Some(destination) = args.get(index + 3) else {
        if status.is_none() {
            *status = Some(1);
        }
        return Ok(());
    };
    let stored: PathBuf = shared_entry_path(case_dir, source.as_str());
    let exists: bool = stored.exists();
    // A missing log answers a pull failure unless a rule already gave a status.
    if status.is_none() {
        *status = Some(if exists { 0 } else { 1 });
    }
    if *status == Some(0) && exists {
        // Copy the shared file onto the host destination.
        std::fs::copy(stored.as_path(), Path::new(destination)).map_err(|error| {
            return error.to_string();
        })?;
    }
    return Ok(());
}

/// Replay one `mvm exec` invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (joined.includes('tail --lines=1 /mnt/shared/')) { ... }
/// else if (joined.includes('test -e /mnt/shared/')) { ... }
/// else if (joined.includes('rm --force /mnt/shared/')) { ... }
/// ```
fn handle_mvm_exec(
    args: &[String],
    index: usize,
    case_dir: &Path,
    status: &mut Option<i32>,
    stdout: &mut Option<String>,
) -> Result<(), String> {
    // Isolate the guest command words after the `--` separator.
    let guest_words: Vec<String> = match args.iter().position(|word| return word == "--") {
        Some(separator) => args.iter().skip(separator + 1).cloned().collect(),
        None => args.iter().skip(index + 1).cloned().collect(),
    };
    let joined: String = guest_words.join(" ");
    if joined.contains("tail --lines=1 /mnt/shared/") {
        // Answer a log tail from the shared file's last line.
        let last_word: &str = guest_words.last().map(String::as_str).unwrap_or("");
        let stored: PathBuf = shared_entry_path(case_dir, last_word);
        let exists: bool = stored.exists();
        if status.is_none() {
            *status = Some(if exists { 0 } else { 1 });
        }
        if stdout.is_none() {
            if exists {
                let text: String =
                    read_to_string(stored.as_path()).map_err(|error| return error.to_string())?;
                let line: String = last_line_of(text.as_str());
                *stdout = Some(if line.is_empty() {
                    String::new()
                } else {
                    format!("{line}\n")
                });
            } else {
                *stdout = Some(String::new());
            }
        }
    } else if joined.contains("test -e /mnt/shared/") {
        // Answer the guest's own file-hold test.
        let last_word: &str = guest_words.last().map(String::as_str).unwrap_or("");
        let stored: PathBuf = shared_entry_path(case_dir, last_word);
        if status.is_none() {
            *status = Some(if stored.exists() { 0 } else { 1 });
        }
    } else if joined.contains("rm --force /mnt/shared/") {
        // Remove the shared log and ignore absence.
        let last_word: &str = guest_words.last().map(String::as_str).unwrap_or("");
        let stored: PathBuf = shared_entry_path(case_dir, last_word);
        let _removed: Result<(), std::io::Error> = remove_file(stored.as_path());
        if status.is_none() {
            *status = Some(0);
        }
    } else if status.is_none() {
        // A launcher or folder command succeeds by default.
        *status = Some(0);
    }
    return Ok(());
}

/// Replay one `mvm` invocation according to its subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (subcommand === 'push') ... else if (subcommand === 'pull') ... else if (subcommand === 'exec') ...
/// ```
fn handle_mvm(
    args: &[String],
    case_dir: &Path,
    status: &mut Option<i32>,
    stdout: &mut Option<String>,
) -> Result<(), String> {
    // Find the subcommand word in the argument array.
    let index: Option<usize> = args
        .iter()
        .position(|word| return word == "push" || word == "pull" || word == "exec");
    let Some(found_index) = index else {
        if status.is_none() {
            *status = Some(0);
        }
        return Ok(());
    };
    return match args[found_index].as_str() {
        "push" => handle_mvm_push(args, found_index, case_dir, status),
        "pull" => handle_mvm_pull(args, found_index, case_dir, status),
        "exec" => handle_mvm_exec(args, found_index, case_dir, status, stdout),
        _ => Ok(()),
    };
}

/// Write text to one standard stream and flush it before exiting.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
fn write_stream(
    standard_output: bool,
    text: &str,
) {
    // Write the exact bytes to stdout or stderr and flush.
    if text.is_empty() {
        return;
    }
    if standard_output {
        let mut stream = std::io::stdout();
        let _ = stream.write_all(text.as_bytes());
        let _ = stream.flush();
    } else {
        let mut stream = std::io::stderr();
        let _ = stream.write_all(text.as_bytes());
        let _ = stream.flush();
    }
}

/// Run the stand-in for the role named by this executable's file name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // the captured inert stand-in program
/// ```
fn main() {
    // Read the invoked program word and its arguments.
    let mut words = std::env::args();
    let program_word: String = words.next().unwrap_or_default();
    let role: String = Path::new(program_word.as_str())
        .file_name()
        .and_then(|name| return name.to_str())
        .unwrap_or("")
        .to_owned();
    let args: Vec<String> = words.collect();
    // Require the case folder environment variable.
    let case_text: String = match std::env::var("GUEST_CANCEL_SETTLE_CASE") {
        Ok(value) => value,
        Err(_missing) => {
            eprintln!("guest-cancel-and-settle stand-in: GUEST_CANCEL_SETTLE_CASE is missing");
            exit(2);
        }
    };
    let case_dir: PathBuf = PathBuf::from(case_text);
    // Record this invocation before answering it.
    if let Err(message) = record_call(case_dir.as_path(), role.as_str(), args.as_slice()) {
        eprintln!("guest-cancel-and-settle stand-in: {message}");
        exit(2);
    }
    // Read and update the scripted answers and counters.
    let answers = read_answers(case_dir.as_path());
    let mut counters = read_counters(case_dir.as_path());
    let rule: StandInRule = choose_rule(&answers, &mut counters, role.as_str(), args.as_slice());
    write_counters(case_dir.as_path(), &counters);
    let mut status: Option<i32> = rule.status;
    let mut stdout: Option<String> = rule.stdout;
    let stderr: Option<String> = rule.stderr;
    // Replay the role's command behavior.
    let handled: Result<(), String> = if role == "tar" {
        handle_tar(args.as_slice(), &mut status)
    } else if role == "mvm" {
        handle_mvm(
            args.as_slice(),
            case_dir.as_path(),
            &mut status,
            &mut stdout,
        )
    } else {
        if status.is_none() {
            status = Some(0);
        }
        Ok(())
    };
    if let Err(message) = handled {
        eprintln!("guest-cancel-and-settle stand-in: {message}");
        exit(2);
    }
    if let Err(message) = write_shared_entries(case_dir.as_path(), rule.write_shared.as_slice()) {
        eprintln!("guest-cancel-and-settle stand-in: {message}");
        exit(2);
    }
    // Emit scripted streams and exit with the final status.
    if let Some(text) = stdout {
        write_stream(true, text.as_str());
    }
    if let Some(text) = stderr {
        write_stream(false, text.as_str());
    }
    exit(status.unwrap_or(0));
}
