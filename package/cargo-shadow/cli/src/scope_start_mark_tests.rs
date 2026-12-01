//! What:
//! Controls of the mark a scope start leaves:
//! a command that prints the launcher's own words runs once,
//! a real refusal still takes the weaker path and runs once,
//! and a start whose mark cannot be read runs once and says so.
//! Why:
//! Each of the three is a case in which the text of a start is not evidence about the command,
//! and each was wrong before the mark existed:
//! the first ran the command twice,
//! and a start that cannot be told was read as one that did not run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // describe('the mark a scope start leaves', () => { it('a command that prints the launcher's words runs once', ...) })
//! ```

/// What:
/// `use std::path::PathBuf;` imports the owned path type.
/// Why:
/// Each control names the file its command appends to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // a path is a string
/// ```
use std::path::PathBuf;
/// What:
/// `use std::process::Command;` imports the builder of a child process.
/// Why:
/// Every control runs a shell as the command a run contains.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args) from node:child_process
/// ```
use std::process::Command;
/// What:
/// `use crate::bounded_run::{Bound, output_within, take_trace_for_test};` imports the bound of a call,
/// the one entry point every external process of this tool runs through,
/// and this thread's trace.
/// Why:
/// The controls are about what a whole run does,
/// which is `output_within`,
/// and the trace is where a build for tests reads the notice the run printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, outputWithin, takeTraceForTest } from 'crate/bounded_run'
/// ```
use crate::bounded_run::{
    Bound,
    output_within,
    take_trace_for_test,
};
/// What:
/// `use crate::bounded_run_deadline_refusal::{forget_the_deadline_refusal,
/// the_words_of_a_launcher_that_knows_no_assignment};` imports the memory of a refused deadline and the words a launcher that
/// knows no assignment prints.
/// Why:
/// The command of the first control prints exactly those words,
/// built by the same function the launcher's refusal is built by,
/// so the control stages the sentence the reading takes and not a copy of it
/// (TAE).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { forgetTheRefusal, theWordsOfALauncherThatKnowsNoAssignment } from 'crate/bounded_run_deadline_refusal'
/// ```
use crate::bounded_run_deadline_refusal::{
    forget_the_deadline_refusal,
    the_words_of_a_launcher_that_knows_no_assignment,
};
/// What:
/// `use crate::control_group::runtime_max_property;` imports the one place a launcher's deadline argument is built.
/// Why:
/// The command of the first control prints the launcher's sentence over the deadline this call really derived,
/// so the words it prints are the words this call's launcher would have said.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runtimeMaxProperty } from 'crate/control_group'
/// ```
use crate::control_group::runtime_max_property;
/// What:
/// `use crate::test_scratch::scratch;` imports a disposable directory beside this crate's build output.
/// Why:
/// The marks of the controls are thrown away when they end,
/// and nothing of them is left in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdtempSync } from 'node:fs'
/// ```
use crate::test_scratch::scratch;

/// What:
/// `fn a_bound() -> Bound` is the bound of the runs of this file:
/// twenty seconds,
/// and the words the errors would use.
/// Why:
/// A run needs a bound,
/// and nothing here is about how long the work takes,
/// so one bound serves every control;
/// it is also the span the first control's deadline is derived from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aBound = (): Bound => ({ limit: 20_000, what: 'the contained command', rerun: 'contained-command' })
/// ```
fn a_bound() -> Bound {
    return Bound {
        limit: std::time::Duration::from_secs(20),
        what: "the contained command".to_string(),
        rerun: "contained-command".to_string(),
    };
}

/// What:
/// `fn a_command_that_prints_the_launchers_words_runs_once()` is the control of the mark itself:
/// a command started in a scope that prints this call's own launcher refusal as a whole line,
/// appends a mark for every run of itself,
/// and exits 1
/// runs exactly once,
/// its own exit status and words are the run's answer,
/// and one line says the words came from the command.
/// Why:
/// This is the defect:
/// the launcher and the command share one standard error,
/// so a command that prints the launcher's words is,
/// in the text alone,
/// a launcher that was refused,
/// and the run then starts the command a second time in a process group.
/// The double would run a build,
/// a test or a release twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a command that prints the launcher's words runs once', () => { ... })
/// ```
#[test]
fn a_command_that_prints_the_launchers_words_runs_once() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let bound: Bound = a_bound();
    let directory = scratch();
    let marks: PathBuf = directory.path().join("every-run-of-the-command");
    // What:     `sentence` is the launcher's own refusal over the assignment this call's launcher is given: the words the
    //           reading in `bounded_run_deadline_refusal` takes for this call's refusal, built by the function that builds them
    //           for the launcher.
    // Why:      A control stages what the producer writes, and this is that producer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const sentence = theWordsOfALauncherThatKnowsNoAssignment(runtimeMaxProperty(bound.scopeRuntimeMax()))
    // ```
    let sentence: String = the_words_of_a_launcher_that_knows_no_assignment(&runtime_max_property(
        bound.scope_runtime_max(),
    ));
    // What:     `script` prints that sentence on standard error, appends one line to the marks file, and exits 1, so every run
    //           of the command leaves one mark and the run's status is the command's own.
    // Why:      The marks are the only count of how often the command ran, and the failure is what makes the run's answer a
    //           failure today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf '%s\n' '${sentence}' >&2; printf 'ran\n' >> '${marks}'; exit 1`
    // ```
    let script: String = format!(
        "printf '%s\\n' '{sentence}' >&2\nprintf 'ran\\n' >> '{marks}'\nexit 1\n",
        marks = marks.display()
    );
    let _ = take_trace_for_test();
    let run = output_within(
        Command::new("sh").args(["-c", &script]),
        None,
        &bound,
    );
    let trace: Vec<String> = take_trace_for_test();
    forget_the_deadline_refusal();
    let ran = run.unwrap_or_else(|error| {
        panic!("a command that printed the launcher's words failed the run: {error}");
    });
    let count: usize = std::fs::read_to_string(&marks)
        .map(|text| {
            return text.lines().count();
        })
        .unwrap_or(0);
    assert_eq!(
        count, 1,
        "the command ran {count} times where its own words were taken for the launcher's: {trace:?}"
    );
    assert_eq!(
        ran.status.code(),
        Some(1),
        "the run did not end with the command's own exit status: {ran:?}"
    );
    assert!(
        String::from_utf8_lossy(&ran.stderr).contains(&sentence),
        "the run's answer is not the output the command wrote: {ran:?}"
    );
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| {
            return event.starts_with("start not run again ");
        })
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the run gave {} lines about a start it did not repeat where it should give one: {said:?}",
        said.len()
    );
    assert!(
        said[0].contains("ran") && said[0].contains("once"),
        "the line does not say that the command ran once: {}",
        said[0]
    );
}

/// What:
/// `fn a_launcher_that_leaves_the_channel_open(directory, log, holder) -> PathBuf` writes the stand-in for `systemd-run` this file's
/// third control runs with:
/// it notes that it was started,
/// starts a process that inherits the mark's channel and outlives it,
/// with the launcher's own streams closed in it so the run's output still ends,
/// writes that process's number to `holder`,
/// answers the manager's own refusal of the deadline's property,
/// and exits 1 without becoming the program.
/// Why:
/// That is a start whose mark cannot be told:
/// the launcher ended,
/// the command never ran,
/// and the channel is still open,
/// so the reading waits its grace and answers that it cannot tell.
/// The background process is the only way to hold a descriptor this process does not hold itself,
/// and it is what a real launcher's own helper could do.
/// It is a stand-in:
/// no claim about a real manager rests on it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aLauncherThatLeavesTheChannelOpen(dir: string, log: string, holder: string): string
/// ```
fn a_launcher_that_leaves_the_channel_open(
    directory: &std::path::Path,
    log: &std::path::Path,
    holder: &std::path::Path,
) -> PathBuf {
    let program: PathBuf = directory.join("systemd-run-that-keeps-the-channel");
    let text: String = format!(
        "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\n( exec 0<&- 1>/dev/null 2>&-; sleep 30 ) &\nprintf '%s\\n' \"$!\" > '{holder}'\nprintf '%s\\n' 'Failed to start transient scope unit: {refusal}' >&2\nexit 1\n",
        log = log.display(),
        holder = holder.display(),
        refusal = crate::bounded_run_deadline_refusal::REFUSED_BY_THE_MANAGER
    );
    std::fs::write(&program, text).expect("write the stand-in launcher");
    std::fs::set_permissions(&program, std::os::unix::fs::PermissionsExt::from_mode(0o755))
        .expect("make the stand-in launcher executable");
    return program;
}

/// What:
/// `fn end_the_process_that_kept_the_channel(holder: &Path)` kills the background process whose number the stand-in wrote.
/// Why:
/// A control may not leave a process behind,
/// and the process it left is the one the answer of this control depends on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function endTheProcessThatKeptTheChannel(holder: string): void
/// ```
fn end_the_process_that_kept_the_channel(holder: &std::path::Path) {
    let Ok(text) = std::fs::read_to_string(holder) else {
        return;
    };
    let Ok(number) = text.trim().parse::<i32>() else {
        return;
    };
    let Some(process) = rustix::process::Pid::from_raw(number) else {
        return;
    };
    let _ = rustix::process::kill_process(process, rustix::process::Signal::KILL);
}

/// What:
/// `fn a_start_whose_mark_cannot_be_read_runs_once_and_says_so()` is the control of the third answer:
/// a start that answers the manager's refusal while its channel stays open
/// leaves the command unrun,
/// gives back the launcher's own failure,
/// and prints one line saying that whether the command ran cannot be told.
/// Why:
/// The command may have run in that start,
/// so a second run could run it twice;
/// the first start's status is what a person sees,
/// and the line is what tells them the words were not this tool's decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start whose mark cannot be read runs once and says so', () => { ... })
/// ```
#[test]
fn a_start_whose_mark_cannot_be_read_runs_once_and_says_so() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    forget_the_deadline_refusal();
    let bound: Bound = a_bound();
    let directory = scratch();
    let log: PathBuf = directory.path().join("launcher-calls");
    let holder: PathBuf = directory.path().join("the-process-that-kept-the-channel");
    let program: PathBuf = a_launcher_that_leaves_the_channel_open(directory.path(), &log, &holder);
    let settings: crate::control_group::RouteSettings = crate::control_group::RouteSettings {
        systemd_run: program.display().to_string(),
        ..crate::control_group::RouteSettings::default()
    };
    crate::bounded_run::use_route_settings_for_test(Some(settings));
    let _ = take_trace_for_test();
    let run = output_within(Command::new("sh").args(["-c", "printf 'ran\\n'"]), None, &bound);
    let trace: Vec<String> = take_trace_for_test();
    crate::bounded_run::use_route_settings_for_test(None);
    forget_the_deadline_refusal();
    end_the_process_that_kept_the_channel(&holder);
    let answered = run.unwrap_or_else(|error| {
        panic!("a start that cannot be told failed the run instead of ending it: {error}");
    });
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| {
            return event.starts_with("start not run again ");
        })
        .collect();
    assert_eq!(
        said.len(),
        1,
        "the run gave {} lines about a start it did not repeat where it should give one: {said:?}",
        said.len()
    );
    assert!(
        said[0].contains("cannot be told"),
        "the line does not say that the start cannot be told: {}",
        said[0]
    );
    assert!(
        said[0].contains("contained-command"),
        "the line does not name the command to run again: {}",
        said[0]
    );
    assert!(
        answered.stdout.is_empty(),
        "the command ran in a start that could not be told: {answered:?}"
    );
    assert_eq!(
        answered.status.code(),
        Some(1),
        "the run did not end with the first start's own status: {answered:?}"
    );
    assert!(
        String::from_utf8_lossy(&answered.stderr)
            .contains(crate::bounded_run_deadline_refusal::REFUSED_BY_THE_MANAGER),
        "the run's answer is not what the launcher said: {answered:?}"
    );
    let calls: String = std::fs::read_to_string(&log).expect("the launcher's log");
    assert_eq!(
        calls.lines().count(),
        1,
        "a start that cannot be told was started again: {calls:?}"
    );
}

/// What:
/// `fn the_command_does_not_hold_the_mark_channel()` is the control of what makes the mark unimitable:
/// the command of a scope start lists the descriptors it holds,
/// and the only pipes among them are the two streams a run gives every command.
/// Why:
/// A mark is evidence only while the command cannot write it,
/// so the marker closes the descriptor before it becomes the command;
/// a descriptor left open would hand the command the channel the tool reads its evidence from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the command does not hold the mark channel', () => { ... })
/// ```
#[test]
fn the_command_does_not_hold_the_mark_channel() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let directory = scratch();
    let listing: PathBuf = directory.path().join("the-descriptors-of-the-command");
    let script: String = format!("ls -l /proc/self/fd > '{listing}'\n", listing = listing.display());
    let ran = output_within(Command::new("sh").args(["-c", &script]), None, &a_bound())
        .expect("the command of a scope start runs");
    assert!(
        ran.status.success(),
        "the command of a scope start failed: {ran:?}"
    );
    let text: String = std::fs::read_to_string(&listing).expect("the descriptors of the command");
    // What:     `pipes` holds the command's descriptors that are pipes: its standard output and its standard error, since its
    //           standard input is the null device.
    // Why:      The mark's channel is a pipe too, so one more pipe is one more channel the command could write the mark on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pipes = text.split('\n').filter((line) => line.includes('pipe:'))
    // ```
    let pipes: Vec<&str> = text
        .lines()
        .filter(|line| {
            return line.contains("pipe:");
        })
        .collect();
    assert_eq!(
        pipes.len(),
        // The two stream pipes the run gives every command.
        2,
        "the command holds a pipe that is not one of its streams: {text}"
    );
}

/// What:
/// `fn the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number()` is the measurement beside
/// `THE_MARKERS_FIRST_DESCRIPTOR_NUMBER`:
/// it lists the descriptors a command holds in the moment the marker has closed its own and become that command,
/// prints the listing,
/// and fails when any of the numbers sits at or above the number the mark is given.
/// Why:
/// That number is a pick,
/// and the reason written beside it is that the mark is moved above every number a program reaches on its own.
/// A reason nothing checks is a sentence beside a constant,
/// so this control makes it a fact of the suite:
/// if the number were ever lowered under a number a command holds,
/// the marker's own line would write on a descriptor the command already had,
/// and the byte that is the evidence of a start would go somewhere else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the numbers a command holds at its first moment are below the markers number', () => {
///   const listing = runInAScope("ls -l /proc/self/fd > '" + path + "'")
///   const numbers = listing.split('\n').filter((line) => line.includes(' -> ')).map((line) => Number(line.split(' -> ')[0].trim().split(/\s+/).pop()))
///   assert(Math.max(...numbers) < THE_MARKERS_FIRST_DESCRIPTOR_NUMBER)
/// })
/// ```
#[test]
fn the_numbers_a_command_holds_at_its_first_moment_are_below_the_markers_number() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let directory: tempfile::TempDir = scratch();
    let listing: PathBuf = directory.path().join("the-descriptors-of-the-command");
    let script: String = format!("ls -l /proc/self/fd > '{listing}'\n", listing = listing.display());
    let ran = output_within(Command::new("sh").args(["-c", &script]), None, &a_bound())
        .expect("the command of a scope start runs");
    assert!(
        ran.status.success(),
        "the command of a scope start failed: {ran:?}"
    );
    let text: String = std::fs::read_to_string(&listing).expect("the descriptors of the command");
    // What:     `numbers` is the number of every descriptor the command holds.
    // Why:      `ls -l` writes a link's name before the arrow and what it names after it,
    //           and `" -> "` is that separator in `ls`'s own output,
    //           so the last word before it is the descriptor's number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const numbers = text.split('\n').flatMap((line) => { const [before] = line.split(' -> '); return before === undefined ? [] : [Number(before.trim().split(/\s+/).pop())].filter(Number.isFinite) })
    // ```
    let numbers: Vec<i32> = text
        .lines()
        .filter_map(|line| {
            return line.split_once(" -> ").map(|(before, _names)| {
                return before;
            });
        })
        .filter_map(|before| return before.split_whitespace().last())
        .filter_map(|number| return number.parse::<i32>().ok())
        .collect();
    assert!(
        !numbers.is_empty(),
        "the listing of the command's descriptors named no number: {text}"
    );
    // What:     `highest` is the largest number the command holds.
    // Why:      one number at or above the mark's own is what the reason beside the constant denies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const highest = Math.max(...numbers)
    // ```
    let highest: i32 = numbers.iter().copied().max().expect("a listing with a number has a largest");
    eprintln!(
        "the descriptors a command holds at its first moment, as `ls -l /proc/self/fd` printed them:\n{text}"
    );
    assert!(
        highest < super::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER,
        "a command holds descriptor {highest}, at or above the number the mark is given ({}), so the marker's line would write on a descriptor the command already had: {text}",
        super::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER
    );
}
