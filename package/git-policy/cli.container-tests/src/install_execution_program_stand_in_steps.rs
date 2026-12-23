//! What:
//!  The pants,
//!  chromapm,
//!  journalctl and step-program stand-ins of `install_execution_program_stand_in`.
//! Why:
//!  The install tests exercise the fake registry,
//!  machine-global lock,
//!  journal and step runner with inert native programs and no Node or shell.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stand-in pants, chromapm, journalctl and step scripts
//! ```

/// Import the stand-in helpers:
/// the lock record text,
/// the argument-list recorder and the call recorder shared with the sibling stand-ins.
use super::{
    lock_record_text,
    record_argument_list,
    record_call,
};
/// Import the process calls from `rustix` that end a step by signal,
/// as the deadline and interrupted-step cases need.
use rustix::process::{
    Signal,
    getpid,
    kill_process,
};
/// Import the two file calls:
/// `read_to_string` reads the lock record back,
/// and `write` creates the files the tests judge.
use std::fs::{
    read_to_string,
    write,
};
/// Import the exit-code type the stand-in step programs return.
use std::process::ExitCode;

/// What:
///  `apply_step_interruption` ends the pants stand-in by signal or sleeps past the deadline.
/// Why:
///  The install tests need timeout and signal-interrupted steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // setTimeout(...) or process.kill(process.pid, 'SIGKILL')
/// ```
fn apply_step_interruption() {
    // `mode` is the fixture's requested interruption.
    let mode = std::env::var("INSTALL_EXECUTION_STAND_IN_INTERRUPT").unwrap_or_default();
    if mode == "timeout" {
        std::thread::sleep(std::time::Duration::from_secs(10));
        return;
    }
    if mode == "signal" {
        eprintln!("the step was interrupted");
        kill_process(getpid(), Signal::KILL).expect("the stand-in kills only itself");
    }
}

/// What:
///  `run_pants_stand_in` resolves or installs the fake tool registry release.
/// Why:
///  The install's update and install steps stay inert and only touch the disposable lockfile.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInPants = `...`;
/// ```
pub(super) fn run_pants_stand_in(args: &[String]) -> ExitCode {
    // `call` records the pants invocation in the fixture.
    record_call("pants.jsonl", args);
    apply_step_interruption();
    // `version` is the release the fixture installs.
    let version = std::env::var("INSTALL_EXECUTION_STAND_IN_VERSION").unwrap_or_default();
    // `failing` names the step that fails, if any.
    let failing = std::env::var("INSTALL_EXECUTION_STAND_IN_FAIL_STEP").unwrap_or_default();
    // `lock_path` is the checkout's lockfile.
    let lock_path = std::env::current_dir()
        .expect("the stand-in pants has a working directory")
        .join("chromapm.lock.json");
    if args
        .iter()
        .any(|argument| return argument.as_str() == "//:chromapm.update")
    {
        if failing == "update" {
            eprintln!("error: the registry refused the resolution");
            return ExitCode::FAILURE;
        }
        if std::env::var("INSTALL_EXECUTION_STAND_IN_LOCK_UNCHANGED").as_deref() != Ok("1") {
            write(lock_path, lock_record_text(version.as_str()))
                .expect("the fake registry writes the lockfile");
            println!("moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> {version}");
        }
        return ExitCode::SUCCESS;
    }
    if args
        .iter()
        .any(|argument| return argument.as_str() == "//:chromapm.install")
    {
        if failing == "install" {
            eprintln!("error: the archive could not be fetched");
            return ExitCode::FAILURE;
        }
        println!("installed cargo:monochromatic-git-policy-cli {version}, 3 tools converged");
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "the stand-in pants was asked something it does not answer: {}",
        args.join(" ")
    );
    return ExitCode::from(2);
}

/// What:
///  `run_chromapm_stand_in` moves the wrapper row in the fixture machine-global lock.
/// Why:
///  The install's global lock repair is tested without touching the account's lock.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // standInChromapmProgram from stand-in-install-global-lock-for-tests.ts
/// ```
pub(super) fn run_chromapm_stand_in(args: &[String]) -> ExitCode {
    // `call` records the chromapm argument list in the fixture.
    record_argument_list("chromapm.jsonl", args);
    let expected = ["update", "--global", "cargo:monochromatic-git-policy-cli"];
    let is_expected = args.len() == expected.len()
        && args
            .iter()
            .zip(expected.iter())
            .all(|(argument, word)| return argument.as_str() == *word);
    if is_expected {
        // `version` is the release being installed.
        let version = std::env::var("INSTALL_EXECUTION_STAND_IN_VERSION").unwrap_or_default();
        // `config_home` chooses the fixture config folder.
        let config_home = match std::env::var("XDG_CONFIG_HOME") {
            Ok(value) if !value.is_empty() => std::path::PathBuf::from(value),
            _ => {
                std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
            }
        };
        let lock_path = config_home
            .join("monochromatic-dev")
            .join("toolchain")
            .join("chromapm.lock.json");
        let text = read_to_string(lock_path.as_path())
            .expect("the fixture machine-global lock is readable");
        // `lock` is the parsed lock JSON value.
        let mut lock: serde_json::Value =
            serde_json::from_str(text.as_str()).expect("the fixture lock is JSON");
        let before = lock
            .get("tools")
            .and_then(|tools| return tools.get("cargo:monochromatic-git-policy-cli"))
            .and_then(|row| return row.get("version"))
            .and_then(serde_json::Value::as_str)
            .expect("the fixture lock holds the wrapper row")
            .to_owned();
        let Some(row) = lock
            .get_mut("tools")
            .and_then(|tools| return tools.get_mut("cargo:monochromatic-git-policy-cli"))
        else {
            eprintln!("the stand-in chromapm found no cargo:monochromatic-git-policy-cli row");
            return ExitCode::from(2);
        };
        let Some(object) = row.as_object_mut() else {
            eprintln!("the stand-in chromapm found no row object");
            return ExitCode::from(2);
        };
        object.insert(
            String::from("version"),
            serde_json::Value::String(version.clone()),
        );
        write(
            lock_path.as_path(),
            format!(
                "{}\n",
                serde_json::to_string_pretty(&lock).expect("the lock serializes")
            ),
        )
        .expect("the fixture machine-global lock is written");
        println!("moved cargo:monochromatic-git-policy-cli {before} -> {version}");
        return ExitCode::SUCCESS;
    }
    eprintln!(
        "the stand-in chromapm was asked something it does not answer: {}",
        args.join(" ")
    );
    return ExitCode::from(2);
}

/// What:
///  `run_journalctl_stand_in` records the journal arguments and prints one fixed entry.
/// Why:
///  The install tests read the names and identifiers without reading the host journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standInJournalctl = `...`;
/// ```
pub(super) fn run_journalctl_stand_in(args: &[String]) -> ExitCode {
    record_argument_list("journalctl.jsonl", args);
    println!(
        "2026-11-11T18:37:02.100000-05:00 host monochromatic-git-policy-cli[1]: the sample commit was answered"
    );
    return ExitCode::SUCCESS;
}

/// What:
///  `run_step_program` answers the captured step-runner script cases.
/// Why:
///  The Rust step-runner tests run a native stand-in named `node` instead of a Node script.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // step scripts written by captureStepCase
/// ```
pub(super) fn run_step_program() -> ExitCode {
    // `case` names the captured script behavior.
    let case = std::env::var("INSTALL_EXECUTION_STAND_IN_STEP_CASE").unwrap_or_default();
    match case.as_str() {
        "ok" => {
            println!("resolving cargo:monochromatic-git-policy-cli");
            println!("moved cargo:monochromatic-git-policy-cli 0.6.1-alpha.9 -> 0.6.1-alpha.46");
            eprintln!("warning: a note the report drops");
            eprintln!("wrote chromapm.lock.json");
            return ExitCode::SUCCESS;
        }
        "quiet" => {
            println!("noise line one");
            eprintln!("noise line two");
            return ExitCode::SUCCESS;
        }
        "failing" => {
            eprintln!("error: the registry refused the resolution");
            println!("partial standard output");
            return ExitCode::FAILURE;
        }
        "hanging" => {
            std::thread::sleep(std::time::Duration::from_secs(10));
            return ExitCode::SUCCESS;
        }
        "signal" => {
            eprintln!("the step was interrupted");
            kill_process(getpid(), Signal::KILL).expect("the stand-in kills only itself");
            return ExitCode::FAILURE;
        }
        _other => {
            eprintln!("the stand-in step program was asked a case it does not answer: {case}");
            return ExitCode::from(2);
        }
    }
}
