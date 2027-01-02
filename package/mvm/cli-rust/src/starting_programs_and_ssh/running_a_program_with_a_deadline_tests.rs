//! Controls for the process group of a started program and for what its deadline ends.

/// Import the program runner these controls start a shell with.
use super::run_program_for;
/// Import who asked for a command.
use monochromatic_who_asked_for_a_command::WhoAsked;

/// Import the span and the clock that bound the wait for an ended process.
use std::time::{
    Duration,
    Instant,
};

/// The shell every control starts,
/// named by its full path because a test's `PATH` is a folder of its own.
const SHELL: &str = "/bin/sh";

/// Milliseconds the shell gets to write down the number of what it started.
const DEADLINE_MS: u64 = 3_000;

/// How long an ended process may take to leave the process table.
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

/// What:
///     A started program stands in this program's own process group.
/// Why:
///     Ctrl-C at a terminal reaches only the foreground group,
///     so a program in a group of its own would run on after `mvm` had ended.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(processGroupOf(child)).toBe(processGroupOf(process));
/// ```
#[test]
fn a_started_program_stays_in_the_process_group_of_its_caller() {
    let answer = run_program_for(
        &WhoAsked::of_this_process(),
        SHELL,
        &[],
        &["-c", r#"read -r line < /proc/$$/stat; printf %s "$line""#],
        &[],
        Option::None,
        Some(DEADLINE_MS),
    )
    .expect("the shell starts");
    // The state, the parent and the process group follow the name.
    let fields: Vec<String> = fields_after_the_name(answer.stdout.as_str());
    let own_group: String = rustix::process::getpgrp().as_raw_nonzero().to_string();
    assert_eq!(fields.get(2), Some(&own_group), "{fields:?}");
}

/// What:
///     The deadline ends what the started program had started itself.
/// Why:
///     Killing only the program would leave its child running with nobody waiting for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runProgram('/bin/sh', ['-c', 'sleep 600 & echo $! > file; wait'], { deadlineMs });
/// expect(isAlive(Number(readFileSync(file)))).toBe(false);
/// ```
#[test]
fn what_a_program_started_ends_with_it_at_the_deadline() {
    let folder: tempfile::TempDir =
        tempfile::tempdir_in(std::env::var_os("HOME").expect("the empty home of this test"))
            .expect("a folder of this control");
    let noted: std::path::PathBuf = folder.path().join("started");
    let script: String = format!("/bin/sleep 600 & echo $! > '{}'; wait", noted.display());
    let answer = run_program_for(
        &WhoAsked::of_this_process(),
        SHELL,
        &[],
        &["-c", script.as_str()],
        &[],
        Option::None,
        Some(DEADLINE_MS),
    )
    .expect("the shell starts");
    assert!(answer.timed_out, "the shell waits past its deadline");
    let number: String = std::fs::read_to_string(noted.as_path()).expect("the noted number");
    let stat: std::path::PathBuf = std::path::PathBuf::from("/proc")
        .join(number.trim())
        .join("stat");
    let began: Instant = Instant::now();
    loop {
        let line: String = std::fs::read_to_string(stat.as_path()).unwrap_or_default();
        // An ended process is gone from the table,
        // or stands there as a zombie until its parent has asked for its status.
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
            "what the shell started still runs: {line}"
        );
        std::thread::sleep(BETWEEN_LOOKS);
    }
}
