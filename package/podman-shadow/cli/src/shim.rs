//! What:
//! The shadow mode:
//! when this binary is started as `podman`,
//! it applies the quirks to one call,
//! finds the real podman behind itself
//! and replaces itself with it.
//! Why:
//! The shadow adds no wrapper process,
//! keeps standard output and the exit status podman's own,
//! and writes one line on standard error only when a person has to know about it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runShim(args: Buffer[]): number {
//!   // find the real podman and replace this process with it
//! }
//! ```

/// Import the process-environment module.
use std::env;
/// Import the owned operating-system text type,
/// which lets arguments and paths keep their exact bytes.
use std::ffi::OsString;
/// Import the file-system module for this program's own resolved path.
use std::fs;
/// Import the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Import the build stand-in decision.
use crate::build_stand_in::runtime_insertion_index;
/// Import the fixed values.
use crate::constants::{
    BUILD_STEP_RUNTIME_PATH,
    EXEC_FAILED_EXIT_CODE,
    HTTP_PROXY_FALSE_OPTION,
    NOT_FOUND_EXIT_CODE,
    OWN_NAME,
    PODMAN_GENERIC_ERROR_EXIT_CODE,
    REFUSED_EXIT_CODE,
    RUNTIME_OPTION,
    SECRET_SHELL_VARIABLE,
    SHADOWED_NAME,
};
/// Import the process replacement.
use crate::execute::replace_process;
/// Import the loop guard.
use crate::guard::{
    GUARD_VARIABLE,
    Guard,
    GuardKind,
    MAX_HOPS,
    format_guard,
    is_meant_for,
    parse_guard,
};
/// Import the folder visibility check.
use crate::invisible_folder::{
    InvisibleFolderCheck,
    is_invisible,
};
/// Import the proxy decision and its reader.
use crate::local_proxy::{
    proxy_insertion_index,
    read_settings,
};
/// Import the real podman lookup.
use crate::lookup::find_in_path;
/// Import the conmon pid repair.
use crate::lost_conmon_pid::{
    LostConmonCheck,
    repair,
};
/// Import the pause note guard that refuses a call from a user namespace that cannot reach the pause process.
use crate::pause_process_out_of_reach::{
    PauseNoteCheck,
    PauseNoteDecision,
    decision_for_call,
};
/// Import the command classification for remembering a checkout.
use crate::podman_calls_that_leave_things::leaves_something_behind;
/// Import command reading.
use crate::podman_words::{
    CommandKind,
    ScannedCommand,
    read_command,
};
/// Import the checkout remembering step of a call on the person's own storage.
use crate::remembered_call_on_the_persons_storage::remember_call_and_say_storage_in_this_process;
/// Import the agent refusal of account-wide system commands.
use crate::system_commands::refusal_for_system_command;
/// Import the runtime layout and account facts.
use crate::this_account::{
    agent_is_running,
    containers_run_dir,
    own_uid,
    runtime_dir,
    state_dir,
};

/// What:
/// `fn own_real_path() -> PathBuf` is this program's resolved executable path,
/// or an empty path when it cannot be read.
/// Why:
/// The PATH search skips every candidate that resolves to this path,
/// which is how the link named `podman`
/// finds the real podman behind it.
fn own_real_path() -> PathBuf {
    if let Ok(executable) = env::current_exe() {
        if let Ok(resolved) = fs::canonicalize(&executable) {
            return resolved;
        }
        return executable;
    }
    return PathBuf::new();
}

/// Writes the collected notices as one line on standard error,
/// and nothing when there are none.
fn print_notices(notices: &[String]) {
    if notices.is_empty() {
        return;
    }
    eprintln!("{OWN_NAME}: {}", notices.join("; "));
}

/// Prints one refusal line with any earlier notice,
/// and answers the refusal exit status.
fn refuse(
    notices: &[String],
    message: &str,
) -> i32 {
    print_notices(notices);
    eprintln!("{OWN_NAME}: {message}");
    return REFUSED_EXIT_CODE;
}

/// Whether the words after a command ask for help before a literal `--`.
fn asks_for_help(
    words: &[&str],
    start: usize,
) -> bool {
    for word in words.iter().skip(start) {
        if *word == "--" {
            break;
        }
        if *word == "--help" || *word == "-h" {
            return true;
        }
    }
    return false;
}

/// What:
/// `pub fn run_shim(arguments: Vec<OsString>) -> i32` is one shadow run.
/// Why:
/// It returns a status only when podman was not started;
/// a successful start replaces this process and returns nothing.
pub fn run_shim(arguments: Vec<OsString>) -> i32 {
    let mut skipped: Vec<PathBuf> = Vec::new();
    let mut hops: u32 = 0;
    if let Ok(text) = env::var(GUARD_VARIABLE)
        && let Some(guard) = parse_guard(&text)
        && is_meant_for(
            &guard,
            std::process::id(),
            std::os::unix::process::parent_id(),
        )
    {
        skipped = guard.skipped;
        hops = guard.hops;
    }
    if hops >= MAX_HOPS {
        eprintln!(
            "{SHADOWED_NAME}-shadow: stopped after {hops} hops: the {SHADOWED_NAME} found on PATH keeps leading back to this shadow; exit status {EXEC_FAILED_EXIT_CODE} means nothing of {SHADOWED_NAME} ran"
        );
        return EXEC_FAILED_EXIT_CODE;
    }
    let own: PathBuf = own_real_path();
    let path_variable: Option<OsString> = env::var_os("PATH");
    let Some(path_value) = &path_variable else {
        eprintln!(
            "{SHADOWED_NAME}-shadow: PATH is not set, so there is no list of folders to look for the real `{SHADOWED_NAME}` on; set PATH and run the command again"
        );
        return NOT_FOUND_EXIT_CODE;
    };
    let Some(real) = find_in_path(SHADOWED_NAME, path_value, &own, &skipped) else {
        eprintln!("{SHADOWED_NAME}-shadow: no real {SHADOWED_NAME} found on PATH");
        return NOT_FOUND_EXIT_CODE;
    };
    let text_strings: Option<Vec<String>> = arguments
        .iter()
        .map(|argument| return argument.to_str().map(str::to_string))
        .collect();
    let text_refs: Option<Vec<&str>> = text_strings
        .as_ref()
        .map(|words| return words.iter().map(String::as_str).collect());
    let scanned: Option<ScannedCommand> = text_refs
        .as_ref()
        .and_then(|words| return read_command(words));
    let runtime: PathBuf = runtime_dir();
    let pause_note_decision: PauseNoteDecision = match &text_refs {
        Some(words) => decision_for_call(
            &PauseNoteCheck {
                proc_root: PathBuf::from("/proc"),
                state_dir: state_dir(&runtime),
                own_uid: own_uid(),
            },
            words,
        ),
        None => PauseNoteDecision::Start,
    };
    if let PauseNoteDecision::Refuse(message) = &pause_note_decision {
        eprintln!("{OWN_NAME}: {message}");
        return PODMAN_GENERIC_ERROR_EXIT_CODE;
    }
    let mut notices: Vec<String> = Vec::new();
    let lost_check: LostConmonCheck = LostConmonCheck {
        proc_root: PathBuf::from("/proc"),
        run_root: containers_run_dir(&runtime),
        state_dir: state_dir(&runtime),
        own_uid: own_uid(),
    };
    match repair(&lost_check) {
        Ok(repairs) if !repairs.is_empty() => {
            let mut parts: Vec<String> = Vec::new();
            for one in repairs {
                parts.push(format!("{} (pid {})", one.container_id, one.pid));
            }
            notices.push(format!(
                "put the missing conmon pid back for {}",
                parts.join(", ")
            ));
        }
        Ok(_) => {}
        Err(why) => notices.push(format!("could not check the conmon pid files: {why}")),
    }
    if let Some(found) = &scanned
        && matches!(
            found.kind,
            CommandKind::Build | CommandKind::Run | CommandKind::Create
        )
        && !text_refs
            .as_ref()
            .is_some_and(|words| return asks_for_help(words, found.options_start))
    {
        let current: PathBuf = match env::current_dir() {
            Ok(folder) => folder,
            Err(_) => PathBuf::from("/"),
        };
        let invisible_check: InvisibleFolderCheck = InvisibleFolderCheck {
            proc_root: PathBuf::from("/proc"),
            runtime_dir: runtime.clone(),
        };
        match is_invisible(&invisible_check, &current) {
            Ok(true) => {
                notices.push(format!(
                    "Podman cannot see the files in {}, because it was mounted after Podman's pause process started; what needs them has to run in the main checkout or on a rented machine, or after `podman system migrate`, which stops every container of this account",
                    current.display()
                ));
            }
            Ok(false) => {}
            Err(why) => notices.push(format!(
                "could not check whether Podman sees the current folder: {why}"
            )),
        }
    }
    if let (Some(found), Some(words)) = (&scanned, &text_refs)
        && !asks_for_help(words, found.options_start)
    {
        match refusal_for_system_command(words, found, &real, agent_is_running()) {
            Ok(Some(message)) => return refuse(&notices, &message),
            Ok(None) => {}
            Err(why) => {
                let message: String = format!(
                    "refused podman system command because podman could not say whether containers run: {why}"
                );
                return refuse(&notices, &message);
            }
        }
    }
    let mut final_arguments: Vec<OsString> = arguments;
    if let (Some(found), Some(words)) = (&scanned, &text_refs) {
        let mut insertions: Vec<(usize, Vec<OsString>)> = Vec::new();
        let secret_shell: bool = env::var_os(SECRET_SHELL_VARIABLE).is_some();
        if let Some(at) = runtime_insertion_index(
            words,
            found,
            secret_shell,
            Path::new(BUILD_STEP_RUNTIME_PATH),
        ) {
            insertions.push((
                at,
                vec![
                    OsString::from(RUNTIME_OPTION),
                    OsString::from(BUILD_STEP_RUNTIME_PATH),
                ],
            ));
        }
        let settings = read_settings();
        if let Some(at) = proxy_insertion_index(words, found, settings) {
            insertions.push((at, vec![OsString::from(HTTP_PROXY_FALSE_OPTION)]));
            notices.push(format!(
                "added {HTTP_PROXY_FALSE_OPTION} because a proxy variable names an address on this computer"
            ));
        }
        insertions.sort_by(|left, right| return right.0.cmp(&left.0));
        for (at, words_to_add) in insertions {
            for (offset, word) in words_to_add.into_iter().enumerate() {
                final_arguments.insert(at + offset, word);
            }
        }
    }
    if let Some(words) = &text_refs
        && leaves_something_behind(words)
        && let Some(state) = crate::lean::pass::state_directory()
        && let Ok(current) = env::current_dir()
    {
        let outcome = remember_call_and_say_storage_in_this_process(&state, &current, words);
        if outcome.own_storage
            && let Ok(program) = env::current_exe()
        {
            let _unit = crate::lean::automatic_cleaning::start_of_the_service::after_a_call_that_leaves_things(
                &state,
                outcome.own_storage,
                program.as_path(),
                std::time::SystemTime::now(),
            );
        }
    }
    print_notices(&notices);
    let resolved_real: PathBuf = match fs::canonicalize(&real) {
        Ok(found) => found,
        Err(_) => real.clone(),
    };
    let mut guard_skipped: Vec<PathBuf> = skipped;
    guard_skipped.push(resolved_real);
    guard_skipped.push(own);
    let guard_value: String = format_guard(&Guard {
        kind: GuardKind::Exec,
        pid: std::process::id(),
        hops: hops + 1,
        skipped: guard_skipped,
    });
    return replace_process(
        &real,
        &final_arguments,
        &guard_value,
        matches!(
            pause_note_decision,
            PauseNoteDecision::StartWithoutRuntimeDir
        ),
    );
}
