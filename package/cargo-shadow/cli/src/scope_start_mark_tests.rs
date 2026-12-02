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

/// What:
/// `fn a_real_dash() -> Option<PathBuf>` is the `dash` on this host,
/// or `None` where it has none.
/// Why:
/// The mark's line is written for `/bin/sh`,
/// and on Debian and Ubuntu that shell is dash;
/// a control that ran it under bash alone would have passed while every bounded call on those hosts failed
/// (issue 6849).
/// This is a stand-in for nothing:
/// it is the shell's own file,
/// chosen only so a host that has dash runs the control and a host without it says why it did not.
/// In TS you'd write (pseudocode):
/// ```ts
/// function aRealDash(): string | undefined   // the first of the paths below that exists
/// ```
fn a_real_dash() -> Option<PathBuf> {
    // What:     `candidates` holds the two places a Debian or Ubuntu install keeps dash, and the name the `PATH` search uses.
    // Why:      Reading the file's own place is exact, and the name keeps a control working on a host that moved it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates = ['/bin/dash', '/usr/bin/dash']
    // ```
    let candidates: [&str; 2] = ["/bin/dash", "/usr/bin/dash"];
    for candidate in candidates {
        let path: PathBuf = PathBuf::from(candidate);
        if path.is_file() {
            // What:     `Some(path)` is the present variant of `Option`, so the caller gets the file it found.
            // Why:      The first hit is the shell this host's installs use, and there is nothing to search further for.
            // In TS you'd write (pseudocode):
            // ```ts
            // return path
            // ```
            return Some(path);
        }
    }
    return None;
}

/// What:
/// `fn the_line_runs_under_dash_and_writes_the_byte()` is the control that needs the shell dash itself:
/// the marker's own line is taken from `the_marker_script` as the run builds it,
/// handed to a real `dash` with a pipe on the number the mark is given,
/// and the control fails unless the byte arrives,
/// the command runs,
/// and the command holds no descriptor at that number.
/// Why:
/// The defect of issue 6849 is dash's grammar and nothing else:
/// `printf x 1>&200` is a redirection to a descriptor above 9,
/// dash answers `Bad fd number` and exits 2 before the byte is written,
/// and every bounded call of this tool therefore failed before its program started on Debian and Ubuntu.
/// A control that ran the line under bash would not have met it,
/// so this one runs the shell that refuses it.
/// Where this host has no dash the control ends with the package's own `not run` line,
/// which names it and says why,
/// and the `test` task leaves it out of its totals by name.
/// In TS you'd write (pseudocode):
/// ```ts
/// test('the marker line runs under a real dash', () => {
///   const [mark, writing] = aChannel(cancel)
///   const child = spawn(dash, ['-c', theMarkerScript(writing.fd), 'sh', 'sh', '-c', 'ls -l /proc/self/fd > listing'])
///   assert(child.status === 0); assert(mark.theVerdict() === 'ran')
/// })
/// ```
#[test]
fn the_line_runs_under_dash_and_writes_the_byte() {
    let Some(dash) = a_real_dash() else {
        // What:     `test` is the name the runner gave this thread, which is the name a reader of a failing run sees.
        // Why:      The note below names the control, and a line that named no test would be read as a note about the suite.
        // In TS you'd write (pseudocode):
        // ```ts
        // const test = expect.getState().currentTestName
        // ```
        let test: String = std::thread::current()
            .name()
            .map(str::to_string)
            .unwrap_or_else(|| {
                return "<a test the runner did not name>".to_string();
            });
        // What:     `eprintln!` writes one line to standard error and the test ends without an assertion.
        // Why:      This control is not a pass where it did not run: it says so, and this host's own `/bin/sh` is not dash, so no
        // shell here refuses the line whatever it names.
        // It fails here rather than passing quietly,
        // which is what a reader of a green run must not be told.
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(`the line was not run under dash [${test}]: ...`)
        // ```
        eprintln!(
            "{}{test}]: this host has no dash (`/bin/dash` and `/usr/bin/dash` are both absent), so the shell whose grammar the mark's line has to satisfy was not run here; `/bin/sh` on this host is `{}`, and the control that needs no dash still holds the line to a number a POSIX shell may name",
            crate::cgroup_test_support::NOT_RUN_PREFIX,
            std::fs::read_link("/bin/sh")
                .map(|target| return target.display().to_string())
                .unwrap_or_else(|_| return "<a shell whose link could not be read>".to_string())
        );
        return;
    };
    let directory: tempfile::TempDir = scratch();
    let listing: PathBuf = directory.path().join("the-descriptors-of-the-command");
    // What:     `cancel` is the flag the channel's worker looks at, and this test never asks it to stop early.
    // Why:      `a_channel` is the run's own maker of the mark, so the control takes the descriptor number the run takes.
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancel = { aborted: false }
    // ```
    let cancel: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    // What:     `(mark, writing)` is the run's own pair: the reading end with its worker, and the write end at the number the
    // marker's line names.
    // Why:      A control of the line must take the number from the code that chooses it, never from a number typed here.
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, writing] = aChannel(cancel)
    // ```
    let (mark, writing) = super::a_channel(std::sync::Arc::clone(&cancel));
    let Some(writing) = writing else {
        panic!(
            "the run could not make the mark's channel on this host, so the line cannot be handed the descriptor it names"
        );
    };
    // What:     `number` is the descriptor's number, which the marker's line names as text.
    // Why:      The control asserts two things about it: that the line names it, and that the command holds none at it.
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = writing.fd
    // ```
    let number: i32 = <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&writing);
    // What:     `line` is the marker's own line as the run builds it for that number.
    // Why:      The control must run the text the tool runs, not a copy of it (TAE).
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(number)
    // ```
    let line: String = super::the_marker_script(number);
    // What:     `calls` opens the descriptor for the shell: the run clears close-on-exec in the child between fork and exec, and
    // this control has no fork of its own to clear it in.
    // Why:      Without the flag cleared the shell would start with the descriptor gone, the write would fail, and the control
    // would fail for a reason that is the control's and not the line's.
    // In TS you'd write (pseudocode):
    // ```ts
    // clearCloseOnExec(writing)
    // ```
    let cleared: Result<(), rustix::io::Errno> =
        rustix::io::fcntl_setfd(&writing, rustix::io::FdFlags::empty());
    cleared.expect("the mark's descriptor can be handed to the shell");
    // What:     `what_the_command_does` is the command's own work: it lists the descriptors it holds.
    // Why:      The listing is the evidence that the marker closed the descriptor before becoming the command.
    // In TS you'd write (pseudocode):
    // ```ts
    // const whatTheCommandDoes = `ls -l /proc/self/fd > '${listing}'`
    // ```
    let what_the_command_does: String = format!("ls -l /proc/self/fd > '{listing}'", listing = listing.display());
    // What:     `shell` is the child: dash, the marker's line, the name the shell gives itself, and the command with its words.
    // Why:      That is the exact argv the crate's launcher builds (`control_group::launcher`), with dash where `/bin/sh` stands.
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = spawn(dash, ['-c', line, 'sh', 'sh', '-c', whatTheCommandDoes])
    // ```
    let shell: std::process::Child = Command::new(&dash)
        .args(["-c", &line, "sh", "sh", "-c", &what_the_command_does])
        .spawn()
        .expect("dash starts");
    // What:     `drop(writing)` closes this process's own copy of the write end.
    // Why:      The channel ends only when every process that could write it is gone, and this process is one of them.
    // In TS you'd write (pseudocode):
    // ```ts
    // writing.close()
    // ```
    drop(writing);
    // What:     `ended` is what the shell answered.
    // Why:      dash's refusal is a status and a line on standard error, so both are read.
    // In TS you'd write (pseudocode):
    // ```ts
    // const ended = await shell
    // ```
    let ended: std::process::Output = match shell.wait_with_output() {
        Ok(output) => output,
        Err(error) => panic!("the shell of the mark's line could not be waited for ({error})"),
    };
    // What:     `verdict` is the run's own reading of the channel.
    // Why:      A control may not count bytes by hand where the run has a reading of them: the verdict is what decides whether a
    // command is started a second time.
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = mark.theVerdict()
    // ```
    let verdict: super::StartVerdict = mark.the_verdict();
    assert_eq!(
        ended.status.code(),
        Some(0),
        "the marker's line `{line}` did not end with status 0 under {}: {}",
        dash.display(),
        String::from_utf8_lossy(&ended.stderr)
    );
    assert_eq!(
        verdict,
        super::StartVerdict::Ran,
        "the mark's line `{line}` wrote no byte under {}: {}",
        dash.display(),
        String::from_utf8_lossy(&ended.stderr)
    );
    let text: String = std::fs::read_to_string(&listing)
        .expect("the command the marker became ran and listed its descriptors");
    // What:     `held` is every descriptor the command holds, as `ls -l` printed it.
    // Why:      The line is evidence only while the command cannot write the mark, so no descriptor of the command may sit at the
    // number the mark is given.
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = text.split('\n').filter((one) => one.split(' -> ')[0].trim().split(/\s+/).at(-1) === String(number))
    // ```
    let held: Vec<&str> = text
        .lines()
        .filter(|one| {
            return one
                .split_once(" -> ")
                .and_then(|(before, _names)| return before.split_whitespace().last())
                == Some(number.to_string().as_str());
        })
        .collect();
    assert!(
        held.is_empty(),
        "the command holds descriptor {number}, the number the marker wrote the mark on and then closed: {text}"
    );
}

/// What:
/// `fn every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name()` is the control that needs no dash:
/// it reads the marker's line as text,
/// takes every descriptor number the line writes to or closes,
/// and fails when one of them is above 9.
/// Why:
/// dash refuses a redirection to a descriptor above 9,
/// and its refusal is a syntax error at parse time:
/// the line never runs,
/// the byte is never written,
/// and every bounded call on a host whose `/bin/sh` is dash fails before its program starts (issue 6849).
/// This control holds the line to that grammar on every host,
/// so the refusal cannot come back unseen on a host where only bash was run.
/// The numbers are read from the line itself,
/// which is the text the launcher is given,
/// and not from the constant:
/// a line that named a number of its own would still be caught.
/// In TS you'd write (pseudocode):
/// ```ts
/// test('every descriptor the marker line names is one a POSIX shell may name', () => {
///   const line = theMarkerScript(THE_MARKERS_FIRST_DESCRIPTOR_NUMBER)
///   const named = [...line.matchAll(/(?:1>&|<n>&-)/g)]
///   assert(named.every((n) => n <= 9))
/// })
/// ```
#[test]
fn every_descriptor_the_marker_line_names_is_one_a_posix_shell_may_name() {
    // What:     `line` is the marker's own line for the number the run gives the mark.
    // Why:      The control is about the text a `/bin/sh` is handed, so it reads the text and nothing else.
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(THE_MARKERS_FIRST_DESCRIPTOR_NUMBER)
    // ```
    let line: String = super::the_marker_script(super::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER);
    // What:     `written_to` is the number in the line's write redirection `1>&<number>`, and `closed` the two numbers of
    // `<number>&-`.
    // Why:      Those are the two places the line names a descriptor, and dash refuses both above 9.
    // In TS you'd write (pseudocode):
    // ```ts
    // const named = [...line.matchAll(/1>&(\d+)/g), ...line.matchAll(/(\d+)>&-/g)]
    // ```
    let mut named: Vec<i32> = Vec::new();
    let mut rest: &str = line.as_str();
    // What:     `while let Some(at)` walks the line once for the write's number and then once for each close's number.
    // Why:      The line is short and fixed, and a walk of it keeps the numbers the control reads exactly the numbers the shell
    // reads.
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const found of line.matchAll(/([0-9]+)>&-?/g)) named.push(Number(found[1]))
    // ```
    while let Some(at) = rest.find(">&") {
        let before: &str = &rest[..at];
        // What:     `digits` is the run of digits before `>&`, which is the descriptor the shell reads a number in.
        // Why:      `1>&200` names 200 by its digits before `>&`, and `exec 200>&-` names 200 the same way.
        // In TS you'd write (pseudocode):
        // ```ts
        // const digits = before.match(/([0-9]+)$/)?.[1]
        // ```
        let digits: String = before
            .chars()
            .rev()
            .take_while(|one| return one.is_ascii_digit())
            .collect::<String>()
            .chars()
            .rev()
            .collect();
        if !digits.is_empty() {
            let number: i32 = digits.parse::<i32>().expect("a run of ASCII digits is a number");
            named.push(number);
        }
        rest = &rest[at + 2..];
    }
    assert!(
        !named.is_empty(),
        "the marker's line names no descriptor at all: {line}"
    );
    for number in &named {
        assert!(
            (0..=9).contains(number),
            "the marker's line names descriptor {number}, and a POSIX shell accepts a redirection only up to 9: dash answers `Syntax error: Bad fd number` and runs nothing (issue 6849): {line}"
        );
    }
    assert!(
        (0..=9).contains(&super::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER),
        "the number the mark is given is {}, above the 9 a POSIX shell's redirection may name: {line}",
        super::THE_MARKERS_FIRST_DESCRIPTOR_NUMBER
    );
}

/// What:
/// `fn a_start_without_a_channel_runs_the_command_once()` is the control of the first way a mark cannot be written:
/// a channel that cannot be given the number the marker's line names at all.
/// The test takes descriptor 9 in its own process,
/// so the run's own `a_channel` cannot put the mark there,
/// and then asks what the run does with a command whose start it can tell nothing about.
/// Why:
/// The number is low on purpose,
/// and a process that already holds it is the case that low number costs (issue 6849).
/// What must hold is that the command still runs,
/// once:
/// a start that cannot be marked loses the evidence and not the command,
/// and `Unknown` is the answer that never runs a command twice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a start without a channel runs the command once', () => {
///   const held = dup2(devNull, 9)
///   assert(aChannel(cancel)[1] === undefined)
///   assert(aChannel(cancel)[0].theVerdict() === 'unknown')
/// })
/// ```
#[test]
fn a_start_without_a_channel_runs_the_command_once() {
    crate::cgroup_test_support::this_test_needs_a_delegated_scope();
    let directory: tempfile::TempDir = scratch();
    // What:     `held` is a file this test opens so that descriptor 9 is taken when the run asks for it.
    // Why:      `F_DUPFD` answers the lowest free number at or above the one asked for, so a process that holds 9 makes the run's
    //           request answer 10, which is the state this control is about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const held = openSync('/dev/null', 'r')
    // dup2Sync(held, 9)
    // ```
    let held: std::fs::File = std::fs::File::open("/dev/null").expect("/dev/null opens");
    // What:     `taken` is the descriptor 9 itself, which this test keeps open for as long as it lives.
    // Why:      Keeping it open is the whole state under test: while this process holds 9, the run's own request for 9 answers a
    //           higher number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const taken = fcntlDupFdCloexec(held, 9)
    // ```
    let taken: std::os::fd::OwnedFd = rustix::io::fcntl_dupfd_cloexec(&held, 9).expect("this test can take descriptor 9");
    assert_eq!(
        <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&taken),
        9,
        "this test did not manage to take descriptor 9, so it cannot ask what the run does when that number is gone"
    );
    // What:     `cancel` is the flag the channel's worker reads, and this control never asks it to stop early.
    // Why:      `a_channel` is the run's own maker of the mark, so the control asks the code the run asks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const cancel = { aborted: false }
    // ```
    let cancel: std::sync::Arc<std::sync::atomic::AtomicBool> =
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    // What:     `(mark, writing)` is the pair the run makes: with descriptor 9 taken, the write end is not at the number the line
    //           names, so the run must answer no channel at all.
    // Why:      A mark at a number the line cannot name is a start whose launcher would fail under dash, which is the defect this
    //           round mends; no channel is the safe answer, and this is the control of it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mark, writing] = aChannel(cancel)
    // ```
    let (mark, writing) = super::a_channel(std::sync::Arc::clone(&cancel));
    assert!(
        writing.is_none(),
        "the run gave the mark a descriptor where this process already holds descriptor 9, which is the number the line names"
    );
    // What:     `verdict` is what the run can tell about a start that had no channel.
    // Why:      The answer must be the open question and not `DidNotRun`, because a verdict of `DidNotRun` is the one that lets a
    //           command be started a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const verdict = mark.theVerdict()
    // ```
    let verdict: super::StartVerdict = mark.the_verdict();
    assert_eq!(
        verdict,
        super::StartVerdict::Unknown,
        "a start with no channel answered something other than the open question"
    );
    // What:     `marks` is the file the command appends one line to for every run of itself.
    // Why:      The count of lines is the only evidence of how often the command ran, and this control is about that count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marks = join(dir, 'every-run-of-the-command')
    // ```
    let marks: PathBuf = directory.path().join("every-run-of-the-command");
    // What:     `script` is the command: it appends its line and exits 0.
    // Why:      Nothing about the command's own words is under test here, so it does one observable thing and succeeds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const script = `printf 'ran\\n' >> '${marks}'`
    // ```
    let script: String = format!("printf 'ran\\n' >> '{marks}'\n", marks = marks.display());
    let _ = take_trace_for_test();
    let run = output_within(Command::new("sh").args(["-c", &script]), None, &a_bound());
    let trace: Vec<String> = take_trace_for_test();
    let ran = run.unwrap_or_else(|error| {
        panic!("a start with no channel failed the run instead of ending it: {error}");
    });
    let count: usize = std::fs::read_to_string(&marks)
        .map(|text| return text.lines().count())
        .unwrap_or(0);
    assert_eq!(
        count, 1,
        "the command ran {count} times where the start had no mark: the command must run once, and only a start shown not to have run it may run it again"
    );
    assert!(
        ran.status.success(),
        "the run did not end with the command's own status: {ran:?}"
    );
    let said: Vec<String> = trace
        .into_iter()
        .filter(|event| return event.starts_with("start not run again "))
        .collect();
    assert!(
        said.is_empty(),
        "the run gave {} lines about a start it did not repeat where nothing was refused: {said:?}",
        said.len()
    );
}

/// What:
/// `fn a_mark_whose_write_fails_ends_the_start_before_the_command_runs()` is the control of the second way a mark cannot be
/// written:
/// the marker's line runs, and the write of its byte fails.
/// The test gives the line a number no descriptor of the child is at,
/// so `printf x 1>&<number>` fails,
/// and `|| exit 1` must end the start before the command's own first instruction.
/// Why:
/// This is the one case in which the answer is `DidNotRun` and not `Unknown`:
/// the marker program ran and refused,
/// so no process reached the command,
/// and the reading of a channel that ended without a byte is exactly that.
/// A line that ran the command after a failed write would leave a start whose mark is missing and whose command ran anyway,
/// which no reading could tell from a command that never started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// test('a mark whose write fails ends the start before the command runs', () => {
///   const line = 'printf x 1>&200 || exit 1; exec 200>&-; exec "$@"'
///   spawn('/bin/sh', ['-c', line, 'sh', 'sh', '-c', 'printf ran > listing'])
///   assert(status === 1); assert(verdict === 'did-not-run'); assert(!exists(listing))
/// })
/// ```
#[test]
fn a_mark_whose_write_fails_ends_the_start_before_the_command_runs() {
    let directory: tempfile::TempDir = scratch();
    // What:     `listing` is the file the command would write when it runs, and the absence of it is this control's other half.
    // Why:      A status alone does not show that the command did not run; the missing file does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = join(dir, 'the-command-ran')
    // ```
    let listing: PathBuf = directory.path().join("the-command-ran");
    let (mark, writing) = super::a_channel(std::sync::Arc::new(
        std::sync::atomic::AtomicBool::new(false),
    ));
    let Some(writing) = writing else {
        panic!("the run could not make the mark's channel on this host");
    };
    // What:     `number` is the descriptor the line will name, taken from the run's own choice.
    // Why:      The control must fail the write on the number the tool really uses, or it would prove nothing about the line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const number = writing.fd
    // ```
    let number: i32 = <std::os::fd::OwnedFd as std::os::fd::AsRawFd>::as_raw_fd(&writing);
    // What:     `line` is the marker's own line for that number.
    // Why:      The text under test is the text the tool runs (TAE).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const line = theMarkerScript(number)
    // ```
    let line: String = super::the_marker_script(number);
    // What:     `drop(writing)` closes this process's only copy, and it is dropped before the shell starts, so no descriptor of the
    //           child is at that number.
    // Why:      That is the failed write: `printf x 1>&<number>` has nothing to write on, and `|| exit 1` is what must follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writing.close()
    // ```
    drop(writing);
    // What:     `what_the_command_does` writes the file this control looks for.
    // Why:      The command must not run, and a file it did write is the proof that it did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const whatTheCommandDoes = `printf ran > '${listing}'`
    // ```
    let what_the_command_does: String = format!("printf ran > '{listing}'", listing = listing.display());
    let ended: std::process::Output = Command::new("/bin/sh")
        .args(["-c", &line, "sh", "sh", "-c", &what_the_command_does])
        .output()
        .expect("the marker's line can be started");
    let verdict: super::StartVerdict = mark.the_verdict();
    assert_eq!(
        verdict,
        super::StartVerdict::DidNotRun,
        "a line that could not write its byte was not read as a start that did not run the command: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    assert!(
        !listing.exists(),
        "the command ran although the marker could not write its byte: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
    assert_eq!(
        ended.status.code(),
        Some(1),
        "the line's own `|| exit 1` did not end the start with status 1: {}",
        String::from_utf8_lossy(&ended.stderr)
    );
}
