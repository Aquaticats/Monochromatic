//! Controls for the wait at its deadline and on an ending signal.
//! What:
//!     A stand-in shell program writes output,
//! starts a sleeper of its own and waits.
//! Why:
//!     The deadline and the signal cases read that output and look for the sleeper afterwards,
//! as today's runner reads a killed command's streams to their ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // runCommandKeepingItsOutput with a shell that prints, sleeps and is killed.
//! ```

/// Import the wait and its answer under test.
use super::wait_for_a_started_program_to_end;

/// Import the program entry's signal name for the ending line.
use crate::ending_this_process::the_signal_that_ended_this_process::signal_name;

/// Import who asked for a command and its ending request.
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the process builder that starts the stand-in shell.
use tokio::process::Command;

/// Import the output type the wait answers.
use std::process::Output;

/// Import the folder builder for the stand-in's noted sleeper.
use tempfile::TempDir;

/// Import the clock spans that bound the signal case.
use std::time::{
    Duration,
    Instant,
};

/// The shell every control starts,
/// named by its full path because a test's `PATH` is a folder of its own.
const SHELL: &str = "/bin/sh";

/// Output the stand-in writes before it waits.
const WRITTEN: &str = "written before the end";

/// Milliseconds the deadline case gives the stand-in.
const DEADLINE_MS: u64 = 300;

/// How long an ended sleeper may take to leave the process table.
const GONE_WITHIN: Duration = Duration::from_secs(20);

/// How long one look at the process table waits for the next.
const BETWEEN_LOOKS: Duration = Duration::from_millis(20);

/// The fields of one process's `stat` line that follow its name.
fn fields_after_the_name(line: &str) -> Vec<String> {
    let after: &str = line.rsplit(')').next().unwrap_or_default();
    return after
        .split_whitespace()
        .map(|word| return word.to_owned())
        .collect();
}

/// Start the stand-in shell with its words and no input.
fn start_shell(script: &str) -> tokio::process::Child {
    let mut command: Command = Command::new(SHELL);
    command.args(["-c", script]);
    command.stdin(std::process::Stdio::null());
    command.stdout(std::process::Stdio::piped());
    command.stderr(std::process::Stdio::piped());
    command.kill_on_drop(true);
    return command.spawn().expect("the stand-in shell starts");
}

/// Wait until the noted sleeper is gone from the process table
/// or stands there as a zombie of the child that started it.
fn wait_until_the_sleeper_is_gone(stat: &std::path::Path) {
    let began: Instant = Instant::now();
    loop {
        let line: String = std::fs::read_to_string(stat).unwrap_or_default();
        if line.is_empty()
            || fields_after_the_name(line.as_str())
                .first()
                .map(String::as_str)
                == Some("Z")
        {
            return;
        }
        assert!(
            began.elapsed() < GONE_WITHIN,
            "the sleeper still runs: {line}"
        );
        std::thread::sleep(BETWEEN_LOOKS);
    }
}

/// What:
///     The deadline ends the stand-in and what it started,
///     and the output it wrote before the deadline stays in the answer.
/// Why:
///     Today's runner reads a killed command's streams to their ends,
/// and a deadline that left the sleeper running would leak a process nobody waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await runCommandKeepingItsOutput({ executable: 'sh', args: ['-c', script], timeoutMs: 300 });
/// expect(answer.stdout).toContain('written before the end');
/// expect(isAlive(sleeper)).toBe(false);
/// ```
#[test]
fn the_deadline_keeps_what_the_program_wrote_and_ends_what_it_started() {
    let folder: TempDir =
        tempfile::tempdir_in(std::env::var_os("HOME").expect("the empty home of this test"))
            .expect("a folder for the noted sleeper");
    let noted: std::path::PathBuf = folder.path().join("sleeper");
    let script: String = format!(
        "printf '%s' '{WRITTEN}'; /bin/sleep 600 & echo $! > '{}'; wait",
        noted.display()
    );
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime for the wait");
    let answer = runtime.block_on(async {
        let child: tokio::process::Child = start_shell(script.as_str());
        let child_number: Option<u32> = child.id();
        let waited = child.wait_with_output();
        return wait_for_a_started_program_to_end(
            waited,
            child_number,
            Some(DEADLINE_MS),
            Option::None,
        )
        .await;
    });
    assert!(answer.timed_out, "the deadline must end the stand-in");
    assert_eq!(answer.signal, None, "no signal was sent");
    let output: Output = answer.result.expect("the ended stand-in answers");
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        WRITTEN,
        "what the stand-in wrote before the deadline stays"
    );
    let number: String = std::fs::read_to_string(noted.as_path()).expect("the noted sleeper");
    let stat: std::path::PathBuf = std::path::PathBuf::from("/proc")
        .join(number.trim())
        .join("stat");
    wait_until_the_sleeper_is_gone(stat.as_path());
}

/// What:
///     An ending signal ends the stand-in,
///     the wait names that signal,
///     and a later signal does not replace the first.
/// Why:
///     The caller cleans up and ends this process by the first signal,
/// and today's listeners keep the first signal they heard.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.on('SIGTERM', onSignal); // a later SIGINT leaves the recorded signal at SIGTERM.
/// ```
#[test]
fn an_ending_signal_ends_the_wait_and_the_first_signal_stays_the_answer() {
    let who: WhoAsked = WhoAsked::of_this_process();
    who.watch_for_ending()
        .expect("the handler installs in this test process");
    let script: String = format!("printf '%s' '{WRITTEN}'; exec /bin/sleep 600");
    let runtime: tokio::runtime::Runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime for the wait");
    let answer = runtime.block_on(async {
        let child: tokio::process::Child = start_shell(script.as_str());
        let child_number: Option<u32> = child.id();
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_millis(250));
            // SAFETY: raise sends this signal to this test process only, whose handler records it.
            unsafe {
                libc::raise(libc::SIGTERM);
            }
        });
        let waited = child.wait_with_output();
        return wait_for_a_started_program_to_end(waited, child_number, Option::None, Some(&who))
            .await;
    });
    assert!(!answer.timed_out, "no deadline was given");
    assert_eq!(
        answer.signal,
        Some(libc::SIGTERM),
        "the signal that ended the wait is named"
    );
    let output: Output = answer.result.expect("the ended stand-in answers");
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        WRITTEN,
        "what the stand-in wrote before the signal stays"
    );
    // SAFETY: raise sends this signal to this test process only, whose handler records it.
    unsafe {
        libc::raise(libc::SIGINT);
    }
    assert_eq!(
        who.ending_signal(),
        Some(libc::SIGTERM),
        "the first signal stays the answer"
    );
    assert_eq!(signal_name(libc::SIGTERM), "SIGTERM");
    assert_eq!(signal_name(libc::SIGINT), "SIGINT");
    assert_eq!(signal_name(libc::SIGHUP), "SIGHUP");
}
